"""Encrypted Ed25519 keystores for the AHMCOIN prototype.

Requires the 'cryptography' package. This is prototype wallet infrastructure,
not audited production key-management software.
"""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
from typing import Any

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import (
    Ed25519PrivateKey, Ed25519PublicKey,
)
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.kdf.scrypt import Scrypt

CHAIN_ID = "ahmcoin-local-testnet-v0"
KEYSTORE_VERSION = 1
SCRYPT_N = 2**14
SCRYPT_R = 8
SCRYPT_P = 1


def canonical_json(value: Any) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def address_from_public_key(public_key: bytes) -> str:
    if len(public_key) != 32:
        raise ValueError("Ed25519 public key must be 32 bytes")
    return "ahm1" + hashlib.sha256(public_key).hexdigest()[:40]


def _derive_key(passphrase: str, salt: bytes) -> bytes:
    if len(passphrase) < 10:
        raise ValueError("passphrase must contain at least 10 characters")
    return Scrypt(salt=salt, length=32, n=SCRYPT_N, r=SCRYPT_R, p=SCRYPT_P).derive(passphrase.encode("utf-8"))


class Wallet:
    def __init__(self, private_key: Ed25519PrivateKey):
        self._private_key = private_key
        self.public_key = private_key.public_key().public_bytes(
            encoding=serialization.Encoding.Raw,
            format=serialization.PublicFormat.Raw,
        )
        self.address = address_from_public_key(self.public_key)

    @classmethod
    def generate(cls) -> "Wallet":
        return cls(Ed25519PrivateKey.generate())

    def sign(self, payload: dict[str, Any]) -> str:
        return self._private_key.sign(canonical_json(payload)).hex()

    def save_encrypted(self, path: str | Path, passphrase: str) -> None:
        destination = Path(path)
        if destination.exists():
            raise FileExistsError(f"Refusing to overwrite existing keystore: {destination}")
        destination.parent.mkdir(parents=True, exist_ok=True)
        salt, nonce = os.urandom(16), os.urandom(12)
        key = _derive_key(passphrase, salt)
        private_bytes = self._private_key.private_bytes(
            encoding=serialization.Encoding.Raw,
            format=serialization.PrivateFormat.Raw,
            encryption_algorithm=serialization.NoEncryption(),
        )
        aad = f"AHMCOIN-KEYSTORE-{KEYSTORE_VERSION}".encode()
        ciphertext = AESGCM(key).encrypt(nonce, private_bytes, aad)
        document = {
            "version": KEYSTORE_VERSION,
            "algorithm": "Ed25519",
            "kdf": {"name": "scrypt", "n": SCRYPT_N, "r": SCRYPT_R, "p": SCRYPT_P},
            "cipher": "AES-256-GCM",
            "salt": salt.hex(),
            "nonce": nonce.hex(),
            "ciphertext": ciphertext.hex(),
            "public_key": self.public_key.hex(),
            "address": self.address,
        }
        temporary = destination.with_suffix(destination.suffix + ".tmp")
        temporary.write_text(json.dumps(document, indent=2), encoding="utf-8")
        try:
            os.chmod(temporary, 0o600)
        except OSError:
            pass
        temporary.replace(destination)
        try:
            os.chmod(destination, 0o600)
        except OSError:
            pass

    @classmethod
    def load_encrypted(cls, path: str | Path, passphrase: str) -> "Wallet":
        document = json.loads(Path(path).read_text(encoding="utf-8"))
        if document.get("version") != KEYSTORE_VERSION or document.get("algorithm") != "Ed25519":
            raise ValueError("unsupported keystore format")
        kdf = document.get("kdf", {})
        if kdf != {"name": "scrypt", "n": SCRYPT_N, "r": SCRYPT_R, "p": SCRYPT_P}:
            raise ValueError("unexpected keystore KDF parameters")
        salt, nonce = bytes.fromhex(document["salt"]), bytes.fromhex(document["nonce"])
        if len(salt) != 16 or len(nonce) != 12:
            raise ValueError("invalid keystore salt or nonce")
        key = _derive_key(passphrase, salt)
        aad = f"AHMCOIN-KEYSTORE-{KEYSTORE_VERSION}".encode()
        private_bytes = AESGCM(key).decrypt(nonce, bytes.fromhex(document["ciphertext"]), aad)
        wallet = cls(Ed25519PrivateKey.from_private_bytes(private_bytes))
        if wallet.public_key.hex() != document.get("public_key") or wallet.address != document.get("address"):
            raise ValueError("keystore integrity check failed")
        return wallet


def verify_signature(public_key_hex: str, payload: dict[str, Any], signature_hex: str) -> bool:
    try:
        public_key = Ed25519PublicKey.from_public_bytes(bytes.fromhex(public_key_hex))
        public_key.verify(bytes.fromhex(signature_hex), canonical_json(payload))
        return True
    except (ValueError, TypeError):
        return False
    except Exception:
        return False
