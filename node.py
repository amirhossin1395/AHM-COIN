#!/usr/bin/env python3
"""Command-line runner for the AHMCOIN local test-chain prototype."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from blockchain.core import Blockchain


def main() -> None:
    parser = argparse.ArgumentParser(description="AHMCOIN local testnet node prototype")
    parser.add_argument("--data", default="data/ahmcoin-chain.json", help="chain data file")
    parser.add_argument("--reward", type=int, default=10, help="prototype block reward in AHM")
    parser.add_argument("--difficulty", type=int, default=3, help="demo proof-of-work difficulty (1-6)")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("init", help="create a new local test chain")
    mine = sub.add_parser("mine", help="mine one local test block")
    mine.add_argument("--miner", required=True, help="public miner label (not a wallet address)")
    sub.add_parser("status", help="show local chain status")
    sub.add_parser("verify", help="verify the local chain")

    args = parser.parse_args()
    path = Path(args.data)

    if args.command == "init":
        if path.exists():
            raise SystemExit(f"Refusing to overwrite existing chain: {path}")
        chain = Blockchain(reward_ahm=args.reward, difficulty=args.difficulty)
        chain.save(path)
        print(f"Initialized {chain.to_dict()['chain_id']} at {path}")
        return

    if not path.exists():
        raise SystemExit(f"No chain found at {path}. Run: python node.py init")

    chain = Blockchain.load(path)
    if args.command == "mine":
        block = chain.mine_block(args.miner)
        chain.save(path)
        print(json.dumps({
            "status": "mined",
            "height": block.index,
            "hash": block.hash,
            "miner": block.miner,
            "reward_ahm": block.reward,
        }, indent=2))
    elif args.command == "status":
        print(json.dumps({
            "chain_id": chain.to_dict()["chain_id"],
            "height": len(chain.chain) - 1,
            "blocks": len(chain.chain),
            "latest_hash": chain.latest_block.hash,
            "reward_ahm": chain.reward_ahm,
            "difficulty": chain.difficulty,
            "valid": chain.validate(),
        }, indent=2))
    elif args.command == "verify":
        print("VALID" if chain.validate() else "INVALID")


if __name__ == "__main__":
    main()
