# Deterministic Block Execution Prototype

**Status:** Experimental local Rust execution primitive; Rust tests pass in CI.
**Copyright:** C-2026

The Rust core defines a block header (height, parent hash, timestamp, producer), a block containing signed transactions, a versioned canonical byte encoding (`AHMCOIN_BLOCK_V1`), deterministic SHA-256 block hashing, and a `ChainState` executor.

## Canonical block-hash encoding

`canonical_block_bytes` encodes the domain separator `AHMCOIN_BLOCK_V1` followed by a zero byte, height (`u64` big-endian), timestamp (`u64` big-endian), the 32-byte parent hash, producer length (`u16` big-endian) and ASCII producer bytes, transaction count (`u32` big-endian), then each transaction's canonical signed body prefixed by its `u32` big-endian byte length. The transaction body uses the field order defined by the Rust signed-transaction canonicalization. The SHA-256 digest of these bytes is the block ID.

A stable golden vector is checked in tests: the example block hashes to `65ff1051e308e7900f0a145a5fb657bd8627f169483e21d813eeb72d012e30d4`.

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
