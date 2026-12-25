# Account State and Transaction Validation (Prototype)

This module is the next isolated step toward connecting signed wallet transactions
to a deterministic AHMCOIN ledger. It is an in-memory local-testnet prototype,
not a production ledger or consensus implementation.

## Implemented

- Explicit genesis allocations; no hidden premine and no production faucet.
- Ed25519 signed-transaction verification through the existing wallet module.
- Chain-ID validation.
- Exact sequential account nonce checks, preventing replay of an already accepted nonce.
- Integer-only amount, fee, and nonce checks.
- Balance checks before state mutation.
- Deterministic fee accounting: 70% (rounded down to the nearest whole AHM) to
  the block producer; the remainder to the treasury accounting balance.
- Tests for transfer accounting, replay, insufficient funds, wrong chain,
  invalid signatures, and genesis allocation validation.

## Important limitations

- The state is in memory and is not yet committed/replayed from blocks.
- There is no mempool, block-level atomic execution, fork-choice, P2P networking,
  validator consensus, production treasury governance, or reward issuance integration.
- The 70/30 fee split is a prototype parameter inherited from the current economic
  draft, not a final or independently approved economic rule.
- Genesis allocations are supplied explicitly by a caller and must be reviewed;
  this module does not define a public launch allocation.
- The wallet format and all cryptographic handling require independent security
  review before any real funds are used.

## Run tests

```bash
python -m unittest discover -s tests -p 'test_account_state.py' -v
```
