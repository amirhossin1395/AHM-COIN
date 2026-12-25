# Deterministic Block Execution Prototype

**Status:** Implemented as a local Rust execution primitive; CI verification pending.
**Copyright:** C-2026

The Rust core now defines a block header (height, parent hash, timestamp, producer), a block containing signed transactions, deterministic SHA-256 block hashing, and a `ChainState` executor.

## Rules enforced

- The next block must have exactly the current height plus one.
- Its parent hash must equal the current tip.
- Its timestamp must be strictly greater than the previous timestamp.
- Empty blocks are rejected.
- The producer address must use the current provisional AHM address prefix.
- Every transaction is signature-verified and applied in order.
- The ledger and chain tip are updated only after the entire block succeeds. A failed transaction leaves both unchanged.

## Current limitations

This is **block execution, not blockchain consensus**. It does not implement proof-of-work validation, difficulty adjustment, validator selection, fork choice, peer-to-peer networking, block persistence/replay, mempool selection, block rewards, or network synchronization. The genesis hash and initial ledger are supplied by the caller; no public genesis allocation or faucet is defined. The current block hash encoding uses deterministic struct serialization within this Rust implementation; a versioned cross-language canonical block encoding still needs a formal specification and golden test vectors.

No real-value use is safe or supported.
