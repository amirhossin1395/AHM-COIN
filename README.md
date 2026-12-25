# AHMCOIN

**AHMCOIN** is an experimental open-source blockchain research project.  
**Copyright:** C-2026

**Implemented source technologies:** Rust, Python, TypeScript, AHMDev, C11, and C++20.  
**Implemented auxiliary tooling:** Go (read-only archive inspector; not consensus).  
[English](README.md) | [فارسی](README.fa.md)  
**Repository:** https://github.com/amirhossin1395/AHM-COIN  
**Documentation:** [Bilingual documentation index](documentation/README.md) | [Consensus design draft](documentation/consensus-protocol-draft.md) | [Security threat model](documentation/security-threat-model.md) | [Network/mainnet readiness](documentation/mainnet-readiness.md) | [Chain sync](documentation/chain-sync.md)  
- [Local JSON-RPC API](documentation/json-rpc.md) | [TypeScript SDK guide](sdk/typescript/README.md)
**Source-language statistics:** [English report](documentation/technology-statistics.md) | [گزارش فارسی](documentation/fa/technology-statistics.md)

> This repository contains prototypes and research documents. It is not a launched cryptocurrency, is not suitable for real funds, and has not undergone independent security, legal, or Sharia audits.

## Current implementation

- Offline economic simulator with an uncapped lifetime-supply assumption and explicit issuance parameters.
- Local single-process test-chain prototype with SHA-256 block hashing and demonstration proof-of-work.
- Encrypted Ed25519 wallet keystore prototype using scrypt and AES-256-GCM.
- Python signed-transaction envelope with Rust Ed25519 verification and in-memory ledger execution.
- Atomic ordered batches of signed transactions: a failed transaction leaves the entire staged ledger unchanged.
- Deterministic local Rust block execution with parent/height/time checks, ordered signed-transaction execution, versioned canonical block bytes (`AHMCOIN_BLOCK_V1`), SHA-256 block IDs, and atomic tip/ledger updates.
- Bounded Rust mempool with signature/domain checks, nonce-aware admission, deterministic local selection, block reconciliation, versioned checksummed snapshots, and startup/restart recovery integrated into `NodeRuntime`.
- Experimental TCP peer transport with bounded length-prefixed frames, chain/protocol handshake checks, and localhost ping/pong integration tests; peer identity is not cryptographically authenticated and transport is not encrypted.
- In-process Rust NodeRuntime connecting the chain executor, mempool, and P2P message handling, including atomic block-batch application and mempool reconciliation.
- Rust ledger snapshot persistence with version and SHA-256 integrity check (not authenticated storage).
- Rust CLI for empty-ledger initialization, status, snapshot verification, signed-transaction application, empty chain-archive initialization, bounded-concurrency TCP serving, peer ping/pong, paginated trusted-peer chain sync, and loopback-only read-only JSON-RPC.
- Isolated account-state prototype with explicit genesis allocations, balance checks, sequential nonces, replay rejection, and deterministic fee accounting.
- Standalone C11 byte/checked-arithmetic utilities with tests.
- Standalone C++20 operational latency-summary utility with tests.
- Read-only Go archive inspector with bounded input, SHA-256 checksum verification, metadata reporting, and unit tests.
- AHMDev 3.0 developer scripts in Persian and English, validated against a pinned compiler/toolchain in CI.
- Initial typed TypeScript SDK aligned with the current read-only JSON-RPC methods; local Node.js/desktop use only (not browser or public RPC).
- GitHub Actions checks for Rust, TypeScript, AHMDev, C11, C++20, Go, and source-statistics consistency.

## Quick start

Python 3.10+ is required. Install the wallet dependency:

```bash
python -m pip install -r requirements.txt
```

Initialize and use a local demo chain:

```bash
python node.py init
python node.py mine --miner demo-miner
python node.py status
python node.py verify
```

Create an encrypted prototype wallet:

```bash
python wallet_cli.py create --out wallets/my-wallet.json
```

Build the experimental Rust TCP node and initialize an empty chain archive:

```bash
cargo build --release --manifest-path rust/Cargo.toml
./rust/target/release/ahmcoin-node init-chain --data ./ahmcoin-chain.json
./rust/target/release/ahmcoin-node serve --data ./ahmcoin-chain.json --listen 127.0.0.1:30333 --node-id node-a --max-peers 16
```

In another terminal, test a local peer handshake and ping/pong:

```bash
./rust/target/release/ahmcoin-node ping --peer 127.0.0.1:30333 --node-id node-b
```

Start the local read-only JSON-RPC API in another terminal:

```bash
./rust/target/release/ahmcoin-node rpc --data ./ahmcoin-chain.json --listen 127.0.0.1:30334
```

The API supports `ahm_chainStatus`, `ahm_blockByHeight`, bounded `ahm_blockRange` (up to 128 blocks per request), `ahm_account`, and `ahm_mempoolStatus`. It is loopback-only, unauthenticated, and read-only; see [the JSON-RPC guide](documentation/json-rpc.md).

On Windows, run `rust\target\release\ahmcoin-node.exe` with the same arguments. The daemon uses bounded concurrent workers but remains unauthenticated and experimental; keep it on localhost. See [the node runtime guide](documentation/node-runtime.md).

Run tests:

```bash
python -m unittest discover -s tests -v
```

Regenerate and verify the source-language reports:

```bash
python scripts/language_stats.py
python scripts/language_stats.py --check
```

## Important limitations

The Python demonstration chain remains local and single-node. The Rust ChainState does execute signed transactions atomically within a local block and can archive/replay its block history; this is separate from the Python demo chain and the current CLI does not yet expose full ChainState operation. The Rust CLI does not create genesis funds; its ledger apply command requires an already funded ledger snapshot. The `init-chain` command creates an empty experimental chain archive, and `serve` defaults to an explicitly supplied listen address. A bounded mempool with persistent snapshot recovery, minimal TCP transport, and NodeRuntime are connected to an experimental bounded-concurrency TCP daemon. The CLI includes paginated append-only synchronization from a trusted peer; it validates blocks locally but does not implement fork choice or reorganization ([sync guide](documentation/chain-sync.md)). Admitted peers are handled by a capped worker pool, with optional claimed-node-ID allowlisting; state changes and archive writes remain serialized. Each connection handles one message and closes. Peer IDs are not cryptographically authenticated, transport is not encrypted, and the node is not production-ready. There is no peer discovery, cryptographically authenticated peer identity, encrypted transport, automatic transaction gossip, automatic block synchronization, fork choice, production consensus, production mining, smart contracts, production wallet, or block explorer. Block and ledger archive checksums detect accidental corruption but do not authenticate data against malicious replacement. Do not use this software to hold or transfer real value.

## Supply policy

The current economic draft specifies **no hard maximum lifetime supply**. This does not mean uncontrolled issuance. The emission schedule, inflation controls, validator incentives, and security budget must be fully specified and stress-tested before any public testnet or mainnet.

## Engineering architecture

The intended responsibilities and integration boundaries for Rust, Python, TypeScript, Go, C11, C++20, and AHMDev are documented in the [polyglot engineering architecture](documentation/polyglot-engineering-architecture.md). Go is implemented only as a read-only archive-inspection utility; it is not a second consensus implementation. Only components explicitly listed under current implementation are present today.

## Roadmap

1. Complete cross-language conformance vectors for the versioned block and transaction encodings; define a trusted genesis specification and state-transition rules.
2. Complete the bounded-concurrency TCP daemon with authenticated peer identities, encrypted transport, peer discovery, quotas, automatic gossip, and background synchronization.
3. Specify and test consensus, fork choice, validator rules, reorganization handling, and attack resistance.
4. Add a real RPC server, explorer, wallet UX, mining clients, and operational monitoring.
5. Conduct independent security, economic, legal, privacy, and Sharia reviews before any real-world launch.

## License and brand

Source code is licensed under Apache-2.0 where the repository license file applies. The license does not grant ownership of the AHMCOIN name, logo, or trademarks.
