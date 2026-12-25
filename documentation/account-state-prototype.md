# Account State and Transaction Validation (Prototype)

**Status:** experimental in-memory local-testnet component; not production-ready.  
**Copyright:** C-2026

## Implemented

- Explicit genesis allocations; no hidden premine or production faucet.
- Ed25519 signed-transaction verification through the wallet module.
- Chain-ID and sender-address binding validation.
- Exact sequential account nonces, preventing replay of an already accepted nonce.
- Integer-only amount, fee, and nonce checks.
- Balance checks before state mutation.
- Deterministic fee accounting: 70% (rounded down to whole AHM) to the block producer; the remainder to treasury accounting.
- Tests for transfer accounting, replay, insufficient funds, wrong chain, tampering, and genesis allocation validation.

## Important limitations

The state is in memory and is not yet committed to or replayed from blocks. There is no mempool, block-level atomic execution, fork choice, P2P networking, validator consensus, production treasury governance, or reward issuance integration. The 70/30 fee split is a prototype parameter, not a final approved economic rule. Genesis allocations are supplied explicitly by a caller and do not define a public launch allocation. The wallet and cryptographic handling require independent security review before any real funds are used.

## Run tests

```bash
python -m unittest tests.test_state -v
python -m unittest discover -s tests -v
```
