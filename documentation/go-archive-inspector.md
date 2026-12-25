# Go Archive Inspector

**Status:** Implemented read-only inspection tool; experimental.  
**Copyright:** C-2026

## Purpose

The Go utility reads a local AHMCOIN chain archive produced by the Rust ChainState archive writer. It verifies the archive payload's SHA-256 checksum, checks the archive version and chain ID, and reports basic metadata such as height, block count, transaction count, and genesis account count.

Go is deliberately not a second consensus implementation. It does not execute transactions, replay state transitions, verify Ed25519 signatures, recompute canonical block hashes, select forks, or decide which chain is valid. Rust remains authoritative.

## Run

From the repository root:

\`\`\`bash
cd services/go-archive-inspector
go test ./...
go build -trimpath -o ahm-archive-inspector .
./ahm-archive-inspector /path/to/chain-archive.json
\`\`\`

The program emits a JSON report. Its checksum_verified field means only that the archive payload matches its stored checksum. The report intentionally sets replay_verified and consensus_validated to false.

## Safety and limitations

- Input is limited to 256 MiB.
- Large token amounts are decoded as json.Number, never floating-point values.
- The archive format and chain ID are currently local-testnet prototypes.
- A checksum is not a digital signature. Someone able to rewrite an archive can also recompute its checksum.
- The tool does not replace Rust's archive loader, block replay, or future consensus validation.

This is an operational inspection tool, not a wallet, full node, or block explorer.
