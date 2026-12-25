"""Deterministic account-state transitions for the AHMCOIN local testnet.

Prototype only: this module is not a consensus implementation or audited software.
Genesis balances must be explicitly supplied by the test harness; there is no hidden
premine or production faucet.
"""
from __future__ import annotations

import re
from dataclasses import dataclass, field
from typing import Mapping

from wallet.crypto import CHAIN_ID
from wallet.transactions import verify_signed_transaction

ADDRESS_RE = re.compile(r"^ahm1[0-9a-f]{40}$")
PRODUCER_FEE_NUMERATOR = 70
PRODUCER_FEE_DENOMINATOR = 100


@dataclass
class AccountState:
    """In-memory balances, account nonces, and treasury accounting."""

    chain_id: str = CHAIN_ID
    balances: dict[str, int] = field(default_factory=dict)
    nonces: dict[str, int] = field(default_factory=dict)
    treasury_balance: int = 0

    @classmethod
    def from_genesis(cls, allocations: Mapping[str, int], chain_id: str = CHAIN_ID) -> "AccountState":
        balances: dict[str, int] = {}
        for address, amount in allocations.items():
            if not isinstance(address, str) or not ADDRESS_RE.fullmatch(address):
                raise ValueError("invalid genesis address")
            if isinstance(amount, bool) or not isinstance(amount, int) or amount < 0:
                raise ValueError("genesis allocations must be non-negative integers")
            balances[address] = amount
        return cls(chain_id=chain_id, balances=balances)

    def balance_of(self, address: str) -> int:
        return self.balances.get(address, 0)

    def nonce_of(self, address: str) -> int:
        return self.nonces.get(address, 0)

    def apply_signed_transaction(self, transaction: dict, producer: str) -> dict[str, int]:
        """Validate and apply one signed transfer atomically; returns fee split."""
        if not isinstance(producer, str) or not ADDRESS_RE.fullmatch(producer):
            raise ValueError("invalid block producer address")
        if not verify_signed_transaction(transaction):
            raise ValueError("invalid signed transaction")
        payload = transaction["payload"]
        if payload["chain_id"] != self.chain_id:
            raise ValueError("transaction belongs to a different chain")
        sender, recipient = payload["sender"], payload["recipient"]
        if not ADDRESS_RE.fullmatch(recipient):
            raise ValueError("invalid recipient address")
        amount, fee, nonce = payload["amount"], payload["fee"], payload["nonce"]
        if any(isinstance(v, bool) or not isinstance(v, int) for v in (amount, fee, nonce)):
            raise ValueError("amount, fee, and nonce must be integers")
        if amount <= 0 or fee < 0:
            raise ValueError("amount must be positive and fee cannot be negative")
        expected_nonce = self.nonce_of(sender)
        if nonce != expected_nonce:
            raise ValueError(f"invalid nonce: expected {expected_nonce}")
        total = amount + fee
        if self.balance_of(sender) < total:
            raise ValueError("insufficient funds")

        producer_fee = fee * PRODUCER_FEE_NUMERATOR // PRODUCER_FEE_DENOMINATOR
        treasury_fee = fee - producer_fee

        # All checks are complete before mutating state.
        self.balances[sender] = self.balance_of(sender) - total
        self.balances[recipient] = self.balance_of(recipient) + amount
        self.balances[producer] = self.balance_of(producer) + producer_fee
        self.treasury_balance += treasury_fee
        self.nonces[sender] = expected_nonce + 1
        return {"producer": producer_fee, "treasury": treasury_fee}
