"""Tests for the AHMCOIN local test-chain prototype."""
import tempfile
import unittest
from pathlib import Path

from blockchain.core import Blockchain, Transaction


class BlockchainCoreTests(unittest.TestCase):
    def test_genesis_and_mining(self):
        chain = Blockchain(difficulty=2)
        block = chain.mine_block("test-miner")
        self.assertEqual(block.index, 1)
        self.assertEqual(block.reward, 10)
        self.assertTrue(block.hash.startswith("00"))
        self.assertTrue(chain.validate())

    def test_transaction_validation(self):
        chain = Blockchain(difficulty=1)
        tx = Transaction("alice", "bob", 5, 0)
        block = chain.mine_block("miner", [tx])
        self.assertEqual(block.transactions[0]["amount"], 5)
        self.assertTrue(chain.validate())

    def test_rejects_invalid_transaction(self):
        chain = Blockchain(difficulty=1)
        with self.assertRaises(ValueError):
            chain.mine_block("miner", [Transaction("alice", "bob", 0)])

    def test_save_and_load(self):
        chain = Blockchain(difficulty=1)
        chain.mine_block("miner")
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "chain.json"
            chain.save(path)
            restored = Blockchain.load(path)
            self.assertTrue(restored.validate())
            self.assertEqual(len(restored.chain), 2)

    def test_detects_tampering(self):
        chain = Blockchain(difficulty=1)
        block = chain.mine_block("miner")
        block.miner = "attacker"
        self.assertFalse(chain.validate())


if __name__ == "__main__":
    unittest.main()
