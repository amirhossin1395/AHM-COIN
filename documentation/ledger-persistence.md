# Rust Ledger Snapshot Persistence

**Status:** implemented in the experimental Rust core; CI verification pending.

## API

- `Ledger::save_to_path(path)` validates internal state, serializes a versioned snapshot, calculates a SHA-256 checksum, writes a uniquely created sibling temporary file, syncs it, atomically renames it to the target path, and syncs the parent directory on Unix. Unique `create_new` staging files prevent concurrent writers in this process from truncating the same temporary file.
- `Ledger::load_from_path(path)` parses the snapshot, checks its format version and local-testnet chain ID, verifies the checksum, and validates ledger invariants before returning the ledger.

The snapshot preserves account balances, account nonces, applied transaction IDs, treasury balance, and the producer fee percentage.

## Integrity and safety boundaries

The checksum detects accidental file corruption. It is **not** a digital signature, MAC, authenticated database, rollback protection, or defense against an attacker who can edit the snapshot and recompute its checksum.

The shared atomic writer avoids same-process temporary-file collisions, but this remains a single-process development snapshot format. It does not provide multi-process locking, crash-safe database transactions across multiple files, backups, replication, pruning, schema migration tooling, or protection against disk failure. Do not use it as production financial storage.

## Tests

The Rust test suite covers snapshot round-trip and rejection of a snapshot whose ledger contents are changed without updating the checksum. Further work is required for crash injection, concurrent writers, migration compatibility, and adversarial storage testing.
