# Atomic Signed-Transaction Batch Execution

**Status:** implemented as an experimental Rust ledger primitive; not yet connected to block validation or consensus.

`Ledger::apply_signed_batch` accepts an ordered, non-empty slice of signed transactions and a producer address. It executes each transaction against a private clone of the ledger. Only if every transaction passes chain-domain, address, Ed25519 signature, transaction-ID, nonce, replay, balance, and fee checks is the staged ledger committed to the original state.

## Guarantees in this prototype

- An empty batch is rejected.
- Transactions execute in the supplied order.
- A later invalid transaction causes the entire batch to fail.
- On failure, balances, nonces, treasury accounting, and replay history remain unchanged.
- Fee splits are returned in transaction order.

## Current limitations

This method is not a block format, block proposer protocol, mempool, fork-choice rule, proof-of-work verifier, proof-of-stake protocol, or network consensus. The caller still supplies the producer address. The batch is not persisted as a block and does not create issuance rewards. Those components require separate specifications and tests before a testnet can be considered.

Run the Rust tests:

```bash
cargo test --manifest-path rust/Cargo.toml --all-targets
```
