# Rust Block-History Archive and Replay

**Status:** local experimental persistence feature; Rust tests pass in CI.  
**Copyright:** C-2026

## What is stored

Archive format version 2 stores the chain ID, explicit genesis ledger, genesis hash and timestamp, ordered block history, final height, final tip hash, and final timestamp. A SHA-256 checksum detects accidental archive corruption. The archive is written through a uniquely created sibling staging file, synced, atomically renamed, and followed by a parent-directory sync on Unix; this prevents same-process writers from sharing or truncating the same staging file. Version 2 accompanies the switch to the canonical `AHMCOIN_BLOCK_V1` block-hash encoding.

## Loading and validation

Loading does not trust a serialized final ledger. It verifies the archive format version, chain ID, and checksum, creates a fresh state from the archived genesis ledger, and replays every block through the same Rust block executor. It then compares the replayed height, tip hash, and timestamp with the archive metadata. Invalid blocks or mismatched metadata cause rejection.

## API

- `ChainState::save_to_path(path)`
- `ChainState::load_from_path(path)`
- `ChainState::blocks()`

## Security and operational limitations

The checksum is not an authentication mechanism. An attacker who can rewrite the archive can also recompute its checksum; trust in the genesis configuration must come from an independently trusted source. The archive is a single-process development format and does not provide database transactions, multi-writer locking, backups, replication, pruning, or protection against disk failure. The archive does not add consensus, fork choice, peer synchronization, or proof-of-work validation.

## Tests

Rust tests cover a complete save/load/replay round trip and rejection of an archive whose block data is changed without updating its checksum. Archives written with the earlier experimental format version 1 are rejected; no automatic migration tool is provided. Further work is required for crash injection, large-history performance, explicit migration tooling, and adversarial storage testing.
