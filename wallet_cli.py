#!/usr/bin/env python3
"""Create and inspect encrypted AHMCOIN prototype wallets."""
from __future__ import annotations

import argparse
import getpass
import json
from pathlib import Path

from wallet.crypto import Wallet
from wallet.transactions import create_signed_transaction


def main() -> None:
    parser = argparse.ArgumentParser(description="AHMCOIN wallet prototype")
    sub = parser.add_subparsers(dest="command", required=True)
    create = sub.add_parser("create", help="create an encrypted wallet keystore")
    create.add_argument("--out", default="wallets/my-wallet.json")
    address = sub.add_parser("address", help="show address from an encrypted keystore")
    address.add_argument("--keystore", required=True)
    send = sub.add_parser("sign", help="create a signed transaction JSON file")
    send.add_argument("--keystore", required=True)
    send.add_argument("--to", required=True)
    send.add_argument("--amount", required=True, type=int)
    send.add_argument("--nonce", required=True, type=int)
    send.add_argument("--fee", type=int, default=0)
    send.add_argument("--out", default="signed-transaction.json")
    args = parser.parse_args()

    if args.command == "create":
        wallet = Wallet.generate()
        password = getpass.getpass("Set keystore passphrase (minimum 10 characters): ")
        confirm = getpass.getpass("Confirm passphrase: ")
        if password != confirm:
            raise SystemExit("Passphrases do not match.")
        wallet.save_encrypted(args.out, password)
        print(json.dumps({"address": wallet.address, "keystore": args.out}, indent=2))
        print("Back up the keystore and passphrase separately. Never share either.")
        return

    password = getpass.getpass("Keystore passphrase: ")
    wallet = Wallet.load_encrypted(args.keystore, password)
    if args.command == "address":
        print(wallet.address)
    elif args.command == "sign":
        tx = create_signed_transaction(wallet, args.to, args.amount, args.nonce, args.fee)
        destination = Path(args.out)
        if destination.exists():
            raise SystemExit(f"Refusing to overwrite: {destination}")
        destination.write_text(json.dumps(tx, indent=2), encoding="utf-8")
        print(f"Signed transaction written to {destination}")
        print(f"Transaction ID: {tx['txid']}")


if __name__ == "__main__":
    main()
