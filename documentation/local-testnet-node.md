# AHMCOIN Local Testnet Node Prototype

**Status:** experimental single-process prototype, not a public blockchain.  
**Copyright:** C-2026

## Included

- Deterministic SHA-256 block hashing.
- Educational proof-of-work loop.
- Local block creation with the current draft reward of 10 AHM.
- Basic transaction data validation.
- JSON persistence and chain integrity checks.
- Command-line init, mine, status, and verify commands.

## Run

Requires Python 3.10+ and no third-party packages.

```bash
python node.py init
python node.py mine --miner demo-miner
python node.py status
python node.py verify
python -m unittest discover -s tests -v
```

To use a different local chain file:

```bash
python node.py --data data/devnet.json init
python node.py --data data/devnet.json mine --miner demo-miner
```

## Important limitations

This prototype is a learning and engineering milestone only. It is not safe for real funds and is not ready for public deployment. It does not yet implement peer-to-peer networking, digital signatures, account balances, nonce/replay protection, mempool policy, fork choice, difficulty adjustment, validator/PoS consensus, smart contracts, a wallet, an explorer, or production database storage. Its proof-of-work is deliberately simple and must not be treated as a secure mining algorithm.

The genesis block is local to this prototype. Independent computers do not yet discover or synchronize with one another. Do not advertise this as a live decentralized network.

## Next milestones

1. Signed transactions and key management.
2. Balance/state transition rules and replay protection.
3. P2P peer discovery and block synchronization.
4. Adversarial consensus and reorganization tests.
5. Resource limits, fuzzing, security review, and independent audit.
6. Only after these steps, deploy a public testnet.
