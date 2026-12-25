"""Signed AHMCOIN transaction envelope for the local testnet."""
from __future__ import annotations

import hashlib
from typing import Any

from wallet.crypto import CHAIN_ID, Wallet, canonical_json, verify_signature


def transaction_payload(
    sender: str, recipient: str, amount: int, nonce: int, fee: int = 0,
    chain_id: str = CHAIN_ID,
) -> dict[str, Any]:
    if not sender.startswith("ahm1") or not recipient.startswith("ahm1"):
        raise ValueError("sender and recipient must be AHMCOIN addresses")
    if amount <= 0 or nonce < 0 or fee < 0:
        raise ValueError("amount must be positive; nonce and fee cannot be negative")
    return {
        "chain_id": chain_id,
        "sender": sender,
        "recipient": recipient,
        "amount": amount,
        "nonce": nonce,
        "fee": fee,
    }


def create_signed_transaction(
    wallet: Wallet, recipient: str, amount: int, nonce: int, fee: int = 0,
) -> dict[str, Any]:
    payload = transaction_payload(wallet.address, recipient, amount, nonce, fee)
    public_key = wallet.public_key.hex()
    signature = wallet.sign(payload)
    txid = hashlib.sha256(canonical_json({
        "payload": payload, "public_key": public_key, "signature": signature,
    })).hexdigest()
    return {
        "payload": payload,
        "public_key": public_key,
        "signature": signature,
        "txid": txid,
    }


def verify_signed_transaction(transaction: dict[str, Any]) -> bool:
    try:
        payload = transaction["payload"]
        expected = transaction_payload(
            payload["sender"], payload["recipient"], payload["amount"],
            payload["nonce"], payload["fee"], payload["chain_id"],
        )
        if expected != payload:
            return False
        public_key = transaction["public_key"]
        signature = transaction["signature"]
        if not verify_signature(public_key, payload, signature):
            return False
        from wallet.crypto import address_from_public_key
        if address_from_public_key(bytes.fromhex(public_key)) != payload["sender"]:
            return False
        expected_txid = hashlib.sha256(canonical_json({
            "payload": payload, "public_key": public_key, "signature": signature,
        })).hexdigest()
        return transaction.get("txid") == expected_txid
    except (KeyError, TypeError, ValueError):
        return False
