# AHMCOIN Security Threat Model

**Status:** initial engineering threat model; not an audit or proof of security.
**Scope:** Rust local ledger, TCP transport, persistent files, CLI sync, and loopback JSON-RPC.
**Copyright:** C-2026

## Assets

Private keys and recovery material; account balances and nonces; transaction replay state; treasury accounting; chain history and canonical tip; mempool; chain identity; node identity keys (not implemented); build/release integrity; user privacy and local service availability.

## Trust boundaries

1. Wallet process and local device.
2. CLI/RPC client and local node.
3. Node and remote TCP peer.
4. Node process and chain/mempool files.
5. Build pipeline and third-party actions, crates, npm/Go modules, and AHMDev tooling.
6. Maintainers and users/operators/future treasury custodians.

Every boundary must validate input and enforce least privilege. A checksum is not authentication.

## Adversary capabilities

Assume an attacker can connect to a reachable TCP listener; send malformed, oversized, delayed, duplicated, or semantically invalid messages; claim arbitrary peer IDs in the unauthenticated handshake; operate a malicious trusted peer and withhold or lie about chain data; replace files after gaining filesystem write access; interrupt persistence; compromise dependencies/build tooling; phish users into disclosing recovery phrases or signing misleading transactions; create Sybil identities or eclipse a node; and, in a future network, gain majority consensus power.

## Current mitigations

- Rust execution verifies signed transactions.
- Ledger amount arithmetic uses checked integer operations.
- Block execution stages state before commit.
- Chain and mempool snapshots use version checks and SHA-256 checksums to detect accidental corruption.
- TCP frames and peer counts have explicit bounds.
- JSON-RPC is loopback-only and read-only; its HTTP parser validates the exact request target, loopback Host, JSON content type, rejects browser Origin headers, and bounds individual header lines before allocation.
- Trusted-peer sync validates blocks locally before appending.
- CI tests Rust, TypeScript, Go, C/C++, AHMDev, and Python components.

These controls reduce specific risks but do not establish production security.

## High-risk gaps

| Gap | Risk | Required mitigation |
|---|---|---|
| Unauthenticated claimed peer IDs | Impersonation and allowlist bypass | Persistent cryptographic identity, signed challenge-response, pinning and rotation |
| Plain TCP | Observation, tampering, active interception | Audited Noise or mutual TLS with downgrade protection |
| Manual trusted-peer sync | Withholding, eclipse, malicious history | Authenticated peers, independent sources, consensus proofs and fork choice |
| No consensus/fork choice | Competing histories cannot be safely resolved | Reviewed consensus and atomic reorganization |
| Separate chain/mempool files | Cross-file mismatch after crash | Transactional DB or write-ahead journal with recovery tests |
| Loopback RPC without auth | Local processes can read node data | Keep loopback-only; OS user isolation; authentication before any remote binding |
| Experimental wallet key storage | Key loss or disclosure | Review KDF/AEAD parameters, OS keystore, backup and recovery tests |
| No fuzzing/formal review | Parser/state-machine defects | Fuzzing, property tests, independent review |
| No independent audit | Unknown implementation flaws | External protocol and implementation audit |

## Mandatory operational rules

- Do not expose current TCP or JSON-RPC services to the public internet.
- Do not store real funds or advertise a live tradable asset.
- Never ask users to send recovery phrases or private keys.
- Use test-only keys and valueless test tokens during development.
- Encrypt and restrict backups; test recovery.
- Pin dependencies and review automated updates before release.
- Treat peer data as untrusted even after a successful handshake.
- A successful checksum is not proof of authenticity or consensus validity.

## Incident response required before public testnet

Define a security contact and severity levels; private vulnerability reporting; key/node compromise playbooks; chain halt/upgrade authority and expiry; backup restore/replay procedures; public incident timeline and postmortem policy; and dependency compromise/release revocation procedures. Emergency controls must be narrow, time-limited, independently reviewable, and must not permit silent balance edits or hidden issuance.

## Release gates

1. Authenticated peer identity and encrypted transport with adversarial tests.
2. Transactional chain/mempool persistence and recovery.
3. Consensus, fork choice, and reorganization.
4. Fuzzing, property tests, fault injection, and adversarial multi-node tests.
5. Wallet key-handling and build-pipeline review.
6. Independent security audit and remediation of critical/high findings.
7. Published threat-model updates and incident response procedures.

**Conclusion:** this is a research prototype, not safe for public internet exposure or real-value custody.
