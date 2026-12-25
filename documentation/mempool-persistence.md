# Persistent Mempool Snapshot

**Status:** implemented storage primitive; automatic node lifecycle integration is pending.

The Rust core exposes `save_mempool(path, &pool)` and `load_mempool(path, &ledger)`.

## Format and safeguards

- Versioned JSON payload with the configured transaction and byte limits.
- Chain ID is embedded and checked on load.
- SHA-256 checksum detects accidental payload corruption. It is not a MAC or digital signature and does not protect against a malicious file rewrite.
- Save writes a temporary file, flushes it with `sync_all`, then renames it over the destination.
- Load treats the file as untrusted input and revalidates every signed transaction against the supplied current ledger.
- Nonce-dependent transactions are reconstructed iteratively, so serialized transaction ordering is not trusted.
- Wrong-chain, unsupported-version, checksum-invalid, malformed, duplicate, or no-longer-executable snapshots are rejected.

## Important integration gap

The storage API is not yet wired into every transaction admission, P2P admission, block reconciliation, and node startup/shutdown path. Until that work and restart/crash tests are complete, the running node still uses an in-memory mempool. Do not describe this as automatic durable mempool operation yet.

## Example

```rust
use ahmcoin_core::{load_mempool, save_mempool, Ledger, Mempool, MempoolConfig};

let ledger = Ledger::new(70)?;
let pool = Mempool::new(MempoolConfig::default());
save_mempool("data/mempool.json", &pool)?;
let restored = load_mempool("data/mempool.json", &ledger)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

A snapshot checksum is for corruption detection only. The authoritative state remains the validated chain and ledger, not the mempool file.
