"""Tests for deterministic AHMCOIN account-state transitions."""
import unittest

from blockchain.state import AccountState
from wallet.crypto import Wallet
from wallet.transactions import create_signed_transaction


class AccountStateTests(unittest.TestCase):
    def setUp(self):
        self.alice = Wallet.generate()
        self.bob = Wallet.generate()
        self.producer = Wallet.generate()
        self.state = AccountState.from_genesis({self.alice.address: 1000})

    def tx(self, nonce=0, amount=100, fee=10):
        return create_signed_transaction(self.alice, self.bob.address, amount, nonce, fee)

    def test_signed_transfer_and_fee_split(self):
        split = self.state.apply_signed_transaction(self.tx(), self.producer.address)
        self.assertEqual(self.state.balance_of(self.alice.address), 890)
        self.assertEqual(self.state.balance_of(self.bob.address), 100)
        self.assertEqual(self.state.balance_of(self.producer.address), 7)
        self.assertEqual(self.state.treasury_balance, 3)
        self.assertEqual(self.state.nonce_of(self.alice.address), 1)
        self.assertEqual(split, {"producer": 7, "treasury": 3})

    def test_replay_rejected_by_nonce(self):
        tx = self.tx()
        self.state.apply_signed_transaction(tx, self.producer.address)
        with self.assertRaisesRegex(ValueError, "nonce"):
            self.state.apply_signed_transaction(tx, self.producer.address)

    def test_future_nonce_rejected(self):
        with self.assertRaisesRegex(ValueError, "nonce"):
            self.state.apply_signed_transaction(self.tx(nonce=1), self.producer.address)

    def test_insufficient_funds_is_atomic(self):
        before = (dict(self.state.balances), dict(self.state.nonces), self.state.treasury_balance)
        with self.assertRaisesRegex(ValueError, "insufficient"):
            self.state.apply_signed_transaction(
                self.tx(amount=999, fee=2), self.producer.address
            )
        self.assertEqual(
            (self.state.balances, self.state.nonces, self.state.treasury_balance), before
        )

    def test_tampering_is_rejected(self):
        tx = self.tx()
        tx["payload"]["amount"] = 101
        with self.assertRaisesRegex(ValueError, "invalid signed"):
            self.state.apply_signed_transaction(tx, self.producer.address)

    def test_wrong_chain_is_rejected(self):
        tx = self.tx()
        tx["payload"]["chain_id"] = "another-chain"
        with self.assertRaisesRegex(ValueError, "invalid signed"):
            self.state.apply_signed_transaction(tx, self.producer.address)

    def test_genesis_allocations_are_explicit_and_validated(self):
        with self.assertRaises(ValueError):
            AccountState.from_genesis({"not-an-address": 10})
        with self.assertRaises(ValueError):
            AccountState.from_genesis({self.alice.address: -1})


if __name__ == "__main__":
    unittest.main()
