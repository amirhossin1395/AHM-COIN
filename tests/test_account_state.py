"""Tests for AHMCOIN account-state transition prototype."""
import unittest

from blockchain.state import AccountState
from wallet.crypto import Wallet
from wallet.transactions import create_signed_transaction


class AccountStateTests(unittest.TestCase):
    def setUp(self):
        self.sender = Wallet.generate()
        self.recipient = Wallet.generate()
        self.producer = Wallet.generate()
        self.state = AccountState.from_genesis({self.sender.address: 1000})

    def signed(self, nonce=0, amount=100, fee=10):
        return create_signed_transaction(self.sender, self.recipient.address, amount, nonce, fee)

    def test_transfer_and_fee_split(self):
        split = self.state.apply_signed_transaction(self.signed(), self.producer.address)
        self.assertEqual(self.state.balance_of(self.sender.address), 890)
        self.assertEqual(self.state.balance_of(self.recipient.address), 100)
        self.assertEqual(self.state.balance_of(self.producer.address), 7)
        self.assertEqual(self.state.treasury_balance, 3)
        self.assertEqual(split, {"producer": 7, "treasury": 3})
        self.assertEqual(self.state.nonce_of(self.sender.address), 1)

    def test_replay_is_rejected(self):
        tx = self.signed()
        self.state.apply_signed_transaction(tx, self.producer.address)
        with self.assertRaisesRegex(ValueError, "invalid nonce"):
            self.state.apply_signed_transaction(tx, self.producer.address)

    def test_insufficient_funds_does_not_mutate_state(self):
        tx = create_signed_transaction(self.sender, self.recipient.address, 995, 0, 10)
        before = dict(self.state.balances)
        with self.assertRaisesRegex(ValueError, "insufficient funds"):
            self.state.apply_signed_transaction(tx, self.producer.address)
        self.assertEqual(self.state.balances, before)
        self.assertEqual(self.state.nonce_of(self.sender.address), 0)

    def test_wrong_chain_is_rejected(self):
        tx = create_signed_transaction(self.sender, self.recipient.address, 10, 0, 0)
        tx["payload"]["chain_id"] = "another-chain"
        with self.assertRaisesRegex(ValueError, "invalid signed transaction"):
            self.state.apply_signed_transaction(tx, self.producer.address)

    def test_invalid_signature_is_rejected(self):
        tx = self.signed()
        tx["payload"]["amount"] = 101
        with self.assertRaisesRegex(ValueError, "invalid signed transaction"):
            self.state.apply_signed_transaction(tx, self.producer.address)

    def test_genesis_allocations_are_validated(self):
        with self.assertRaises(ValueError):
            AccountState.from_genesis({"not-an-address": 10})
        with self.assertRaises(ValueError):
            AccountState.from_genesis({self.sender.address: -1})


if __name__ == "__main__":
    unittest.main()
