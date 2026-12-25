# Persistent Mempool Snapshot

**Status:** implemented and connected to the Rust `NodeRuntime` and TCP `serve` startup path; cross-file atomicity with the chain archive is not guaranteed.

The Rust core exposes `save_mempool(path, &pool)` and `load_mempool(path, &ledger)`.

## Format and safeguards

- Versioned JSON payload with the configured transaction and byte limits.
- Chain ID is embedded and checked on load.
- SHA-256 checksum detects accidental payload corruption. It is not a MAC or digital signature and does not protect against a malicious file rewrite.
- Save uses a uniquely created sibling temporary file (`create_new`), flushes it with `sync_all`, atomically renames it over the destination, and syncs the parent directory on Unix. Concurrent writers in one process do not share or truncate the same staging file.
- Load treats the file as untrusted input and revalidates every signed transaction against the supplied current ledger.
- Nonce-dependent transactions are reconstructed iteratively, so serialized transaction ordering is not trusted.
- Wrong-chain, unsupported-version, checksum-invalid, malformed, duplicate, or no-longer-executable snapshots are rejected.

## Runtime integration

`NodeRuntime::open_persistent` restores the snapshot at startup (or creates an empty pool if the file is absent). Accepted local submissions, accepted inbound P2P transactions, and post-block mempool reconciliation write a new snapshot before the staged in-memory pool is committed. The CLI `serve` command uses the sidecar path `<chain-archive>.mempool.json`. A restart test verifies that an accepted transaction is restored; a corruption test verifies startup rejection.

The shared atomic writer prevents same-process temporary-file collisions, but the chain archive and mempool snapshot are still separate files, not a single atomic database transaction. A crash between their writes can leave snapshots from different points in time. Startup revalidates transactions against the loaded chain and rejects an invalid snapshot rather than silently trusting it. A transactional database or journal is still needed for stronger crash consistency.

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
