"""Tests for encrypted wallet and signed transaction primitives."""
import json
import tempfile
import unittest
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

from wallet.crypto import Wallet, verify_signature
from wallet.transactions import create_signed_transaction, verify_signed_transaction


class WalletTests(unittest.TestCase):
    def test_python_wallet_matches_shared_golden_vector(self):
        vector_path = Path(__file__).parent / "vectors" / "signed_transaction_v1.json"
        expected = json.loads(vector_path.read_text(encoding="utf-8"))
        wallet = Wallet(Ed25519PrivateKey.from_private_bytes(bytes([7]) * 32))
        actual = create_signed_transaction(wallet, "ahm1recipient", 25, nonce=0, fee=1)
        self.assertEqual(actual, expected)
        self.assertTrue(verify_signed_transaction(actual))

    def test_encrypted_keystore_round_trip(self):
        wallet = Wallet.generate()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "wallet.json"
            wallet.save_encrypted(path, "correct horse battery")
            restored = Wallet.load_encrypted(path, "correct horse battery")
            self.assertEqual(restored.address, wallet.address)
            self.assertEqual(restored.public_key, wallet.public_key)

    def test_wrong_passphrase_fails(self):
        wallet = Wallet.generate()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "wallet.json"
            wallet.save_encrypted(path, "correct horse battery")
            with self.assertRaises(Exception):
                Wallet.load_encrypted(path, "incorrect passphrase")

    def test_signed_transaction_verifies(self):
        sender, recipient = Wallet.generate(), Wallet.generate()
        tx = create_signed_transaction(sender, recipient.address, 25, nonce=0, fee=1)
        self.assertTrue(verify_signed_transaction(tx))

    def test_transaction_tampering_fails(self):
        sender, recipient = Wallet.generate(), Wallet.generate()
        tx = create_signed_transaction(sender, recipient.address, 25, nonce=0)
        tx["payload"]["amount"] = 250
        self.assertFalse(verify_signed_transaction(tx))

    def test_wrong_sender_key_fails(self):
        sender, recipient = Wallet.generate(), Wallet.generate()
        tx = create_signed_transaction(sender, recipient.address, 25, nonce=0)
        tx["public_key"] = recipient.public_key.hex()
        self.assertFalse(verify_signed_transaction(tx))

    def test_short_passphrase_rejected(self):
        wallet = Wallet.generate()
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(ValueError):
                wallet.save_encrypted(Path(folder) / "wallet.json", "short")


if __name__ == "__main__":
    unittest.main()
