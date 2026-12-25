"""Educational AHMCOIN single-node test-chain prototype.

This is not production cryptocurrency software. It intentionally omits P2P,
wallet signatures, fork choice, validator consensus, and production networking.
"""
from __future__ import annotations

import hashlib
import json
import time
from dataclasses import dataclass, asdict
from pathlib import Path
from typing import Any

CHAIN_ID = "ahmcoin-local-testnet-v0"
DEFAULT_REWARD_AHM = 10
DEFAULT_DIFFICULTY = 3
MAX_TRANSACTIONS_PER_BLOCK = 1000


def canonical_json(value: Any) -> str:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha256_hex(value: str) -> str:
    return hashlib.sha256(value.encode("utf-8")).hexdigest()


@dataclass(frozen=True)
class Transaction:
    sender: str
    recipient: str
    amount: int
    nonce: int = 0

    def validate(self) -> None:
        if not self.sender or not self.recipient:
            raise ValueError("sender and recipient are required")
        if self.amount <= 0:
            raise ValueError("transaction amount must be positive")
        if self.nonce < 0:
            raise ValueError("nonce cannot be negative")


@dataclass
class Block:
    index: int
    timestamp: int
    previous_hash: str
    transactions: list[dict[str, Any]]
    miner: str
    reward: int
    difficulty: int
    nonce: int = 0
    hash: str = ""

    def header(self) -> dict[str, Any]:
        return {
            "index": self.index,
            "timestamp": self.timestamp,
            "previous_hash": self.previous_hash,
            "transactions": self.transactions,
            "miner": self.miner,
            "reward": self.reward,
            "difficulty": self.difficulty,
            "nonce": self.nonce,
        }

    def calculate_hash(self) -> str:
        return sha256_hex(canonical_json(self.header()))

    def mine(self) -> None:
        if not 1 <= self.difficulty <= 6:
            raise ValueError("prototype difficulty must be between 1 and 6")
        target = "0" * self.difficulty
        while True:
            candidate = self.calculate_hash()
            if candidate.startswith(target):
                self.hash = candidate
                return
            self.nonce += 1


class Blockchain:
    def __init__(
        self,
        reward_ahm: int = DEFAULT_REWARD_AHM,
        difficulty: int = DEFAULT_DIFFICULTY,
    ) -> None:
        if reward_ahm <= 0:
            raise ValueError("block reward must be positive")
        if not 1 <= difficulty <= 6:
            raise ValueError("prototype difficulty must be between 1 and 6")
        self.reward_ahm = reward_ahm
        self.difficulty = difficulty
        self.chain: list[Block] = [self._genesis_block()]

    def _genesis_block(self) -> Block:
        block = Block(
            index=0,
            timestamp=0,
            previous_hash="0" * 64,
            transactions=[],
            miner="AHMCOIN",
            reward=0,
            difficulty=self.difficulty,
        )
        block.hash = block.calculate_hash()
        return block

    @property
    def latest_block(self) -> Block:
        return self.chain[-1]

    def mine_block(
        self,
        miner: str,
        transactions: list[Transaction] | None = None,
    ) -> Block:
        if not miner.strip():
            raise ValueError("miner identifier is required")
        txs = transactions or []
        if len(txs) > MAX_TRANSACTIONS_PER_BLOCK:
            raise ValueError("too many transactions in one block")
        for tx in txs:
            tx.validate()
        block = Block(
            index=len(self.chain),
            timestamp=max(int(time.time()), self.latest_block.timestamp + 1),
            previous_hash=self.latest_block.hash,
            transactions=[asdict(tx) for tx in txs],
            miner=miner,
            reward=self.reward_ahm,
            difficulty=self.difficulty,
        )
        block.mine()
        self.chain.append(block)
        return block

    def validate(self) -> bool:
        if not self.chain:
            return False
        genesis = self._genesis_block()
        if self.chain[0].header() != genesis.header() or self.chain[0].hash != genesis.hash:
            return False
        for position, block in enumerate(self.chain[1:], start=1):
            previous = self.chain[position - 1]
            if block.index != position or block.previous_hash != previous.hash:
                return False
            if block.timestamp <= previous.timestamp:
                return False
            if block.reward != self.reward_ahm or block.difficulty != self.difficulty:
                return False
            if not block.hash.startswith("0" * block.difficulty):
                return False
            if block.calculate_hash() != block.hash:
                return False
            if len(block.transactions) > MAX_TRANSACTIONS_PER_BLOCK:
                return False
            try:
                for raw in block.transactions:
                    Transaction(**raw).validate()
            except (TypeError, ValueError):
                return False
        return True

    def to_dict(self) -> dict[str, Any]:
        return {
            "chain_id": CHAIN_ID,
            "reward_ahm": self.reward_ahm,
            "difficulty": self.difficulty,
            "blocks": [asdict(block) for block in self.chain],
        }

    def save(self, path: str | Path) -> None:
        destination = Path(path)
        destination.parent.mkdir(parents=True, exist_ok=True)
        temporary = destination.with_suffix(destination.suffix + ".tmp")
        temporary.write_text(json.dumps(self.to_dict(), indent=2), encoding="utf-8")
        temporary.replace(destination)

    @classmethod
    def load(cls, path: str | Path) -> "Blockchain":
        raw = json.loads(Path(path).read_text(encoding="utf-8"))
        if raw.get("chain_id") != CHAIN_ID:
            raise ValueError("file is not an AHMCOIN local testnet chain")
        instance = cls(
            reward_ahm=int(raw["reward_ahm"]),
            difficulty=int(raw["difficulty"]),
        )
        instance.chain = [Block(**item) for item in raw["blocks"]]
        if not instance.validate():
            raise ValueError("blockchain data failed validation")
        return instance
