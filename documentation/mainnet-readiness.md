# AHMCOIN Network and Mainnet Readiness

**Release classification: experimental development prototype. Not a public-chain release.**

This document is the authoritative implementation-status ledger for networking and mainnet-facing work. A feature is marked implemented only when code exists and relevant automated tests pass. A design note is not an implementation.

## Implemented and CI-tested

- Versioned transaction signing and local ledger state transitions in Rust.
- Deterministic block encoding/hash and append-only local block execution.
- Replay-validated chain archive with checksum.
- Bounded mempool with signed-transaction validation and reconciliation after block inclusion.
- Versioned mempool snapshot persistence, chain-ID/checksum validation, runtime startup recovery, and persistence on accepted local/P2P transactions.
- Bounded TCP framing, protocol/chain-domain handshake, peer-count limit, claimed-ID allowlist, and bounded concurrent peer workers.
- One-shot, paginated append-only sync from a manually selected trusted peer; blocks are validated locally before archive persistence.
- Initial TypeScript SDK aligned with the implemented JSON-RPC methods, loopback endpoint checks, and response-ID validation; typecheck, build, and unit tests in CI.
- Experimental read-only JSON-RPC on loopback only: chain status, block-by-height/hash, block hash by height, bounded block-range pagination, account, transaction lookup, mempool status, and bounded mempool pagination; strict HTTP parser, browser-Origin rejection, and JSON-RPC notification/ID validation.
- Matching TypeScript SDK methods and tests for block-hash lookup, transaction lookup, and bounded mempool pages.
- CI coverage for Rust, TypeScript, Go, C/C++, AHMDev, and Python workflows.

## Not implemented

| Capability | Current state | Required before public deployment |
|---|---|---|
| Cryptographic peer identity | Node ID is a handshake claim | Persistent node keys, fresh challenge-response signatures, key rotation/revocation, replay protection |
| Encrypted P2P | Plain TCP | Audited Noise or mutual TLS; certificate/key pinning and downgrade protection |
| Peer discovery | Manual address only | Authenticated discovery, Sybil resistance, peer scoring, rate limits |
| Automatic chain sync | Manual trusted-peer sync command | Background sync, peer selection, pagination under adversarial input, checkpoint policy |
| Fork choice and reorganization | Append-only tip extension | Consensus-derived chain weight, deterministic tie-breaking, atomic rollback/replay, mempool reorg reconciliation |
| Consensus | No network consensus | Fully specified and independently reviewed consensus rules |
| Mining/block production | No mining; local block application only | Difficulty/target verification, subsidy and fee rules, nonce search, cancellation, hardware safety, block validation |
| RPC | Experimental read-only JSON-RPC on loopback; block and transaction queries, bounded pagination; no authentication/TLS | Production API versioning, authentication/authorization, rate limiting, API compatibility tests, and reorg-aware query semantics |
| Block explorer | No explorer | Indexed read model, reorg-aware indexing, pagination, query limits |
| GUI wallet | CLI/offline wallet primitives only | Desktop/mobile UX, secure key storage, recovery, transaction review, signing and release testing |
| Independent security audit | Not performed | External protocol, cryptography, wallet, economic, and implementation audits |
| Public mainnet | Not ready | Reproducible builds, threat model, incident response, monitoring, bootstrap nodes, legal review, staged testnet and release gates |

## Critical data consistency note

The chain archive and mempool snapshot are separate files. The current write sequence is not one atomic database transaction. A crash can leave them at different points in time. Startup revalidates the mempool against the loaded chain, but this is not equivalent to transactional crash consistency. A journal or transactional database is required before production.

## Consensus and economic parameters are not silently finalized

The project vision includes unlimited total supply and has discussed an indicative reward of 10 AHM per 60-second block. Those values are not a complete consensus specification and must not be treated as production parameters. A consensus decision must specify at least:
- Proof-of-Work or Proof-of-Stake and its attack assumptions.
- Exact block header serialization, signature/hash domains, and genesis trust.
- Difficulty/validator-weight adjustment and chain-weight calculation.
- Reward schedule, fee handling, issuance accounting, and overflow bounds.
- Timestamp rules, finality/reorg policy, maximum reorganization depth, and upgrade governance.
- DoS resistance, eclipse/Sybil assumptions, network partitions, and recovery behavior.

A price index or a target market value is not consensus and cannot guarantee a market price.

## Public-network release gates

1. Freeze a versioned protocol and genesis specification.
2. Implement authenticated encrypted peer transport and adversarial network tests.
3. Implement and formally review consensus, mining/validation, fork choice, and reorganization.
4. Implement crash-consistent storage and recovery tests.
5. Implement RPC, reorg-aware explorer indexing, and wallet signing/recovery UX.
6. Run a public testnet with monitoring, fuzzing, fault injection, and independent audits.
7. Resolve legal, custody, consumer-protection, and operational requirements with qualified adults and professionals before any real-value use.

**Do not run the current TCP prototype on the public internet or use it to hold real funds.**
