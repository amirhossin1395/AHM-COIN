# AHMCOIN Polyglot Engineering Architecture

**Status:** Architecture proposal; not evidence that every language adapter or service is implemented.
**Copyright:** C-2026

## 1. Objective

AHMCOIN uses multiple languages only where each has a clear engineering boundary. The protocol must have one authoritative consensus implementation. Multiple implementations of consensus or transaction rules would create divergence and consensus-split risk.

## 2. Language responsibilities

| Technology | Assigned responsibility | Must not become |
|---|---|---|
| Rust | Authoritative ledger state transitions, transaction/block validation, consensus, cryptographic protocol integration, and the primary node | A wrapper around another implementation of consensus |
| Python | Economic simulation, research notebooks, test-vector generation, migration utilities, offline analysis, and developer tooling | A source of consensus-critical decisions in production |
| TypeScript | Typed JSON-RPC client/SDK, web dashboard, explorer UI, and application integrations | A trusted authority for balances or block validity |
| Go | Read-only local archive inspection and operational reporting; future indexing only after a stable read API exists | A second consensus engine or an unaudited source of canonical state |
| C11 | Small, bounded low-level routines only when profiling proves a need; called through a narrow, documented FFI | A parallel ledger implementation |
| C++20 | Optional performance-sensitive native components and interoperability layers, behind stable interfaces and benchmark gates | A second source of protocol truth |
| AHMDev 3.0 | Human-readable project automation, local developer scripts, reproducible workflows, and safe configuration/task files | A consensus VM, wallet key custodian, or execution environment for untrusted scripts |

## 3. Implemented native modules\n\nThe repository contains standalone C11 helpers for bounded hexadecimal encoding and checked 64-bit addition, a C++20 operational latency summary (count/min/max/mean), and a Go read-only archive inspector. Each has tests in CI. These are diagnostic/tooling components only and are not consensus authorities. See [native C/C++ implementation notes](native-c-cpp.md) and [Go archive inspector](go-archive-inspector.md).\n\n## 4. Authority and data flow

```text
                         TypeScript applications
                      dashboard / explorer / SDK
                                  |
                              JSON-RPC
                                  |
                       Rust AHMCOIN full node
                ┌─────────────────┼────────────────┐
                |                 |                |
          ledger/state       validation        consensus
                |                 |                |
                └──────── canonical state ────────┘
                                  |
             ┌────────────────────┼────────────────────┐
             |                    |                    |
       Go indexer/ops       Python research      C11/C++20
       non-authoritative    offline only          optional FFI
                                  |
                           AHMDev 3.0 tooling
                       developer automation only
```

Rust is the only authority for accepted transactions, balances, block validity, and consensus. Other components consume validated outputs or submit requests through documented interfaces.

## 5. AHMDev integration boundary

The AHMDev repository currently describes a bilingual Persian/English language with `.ahmdev` source files. Its 3.0 line documents project tooling, formatting, type checking, debugging, bytecode, and a VM. AHMCOIN must pin a reviewed AHMDev release or commit before relying on it.

The first integration is now present as bilingual developer-side economic consistency scripts under `scripts/ahmdev/`, invoked by a dedicated CI job using the pinned AHMDev 3.0 commit `1cedfcca87e83c48a77ca80328fa202889ae5cba`. This is a tooling smoke check, not a consensus implementation. AHMDev must not be embedded in the node's consensus path. AHMDev scripts must not receive private wallet keys, seed phrases, signing capabilities, or unrestricted production credentials.

Before adding AHMDev scripts to the repository, verify the exact syntax and CLI behavior against the pinned 3.0 source and add executable tests. A documentation claim alone is not an integration test.

## 6. Protocol boundaries

- Define canonical transaction and block encodings before cross-language implementations are added.
- Use fixed-width integer amounts and explicit overflow checks. Do not use floating-point values for balances, fees, or consensus calculations.
- Specify address derivation, signature bytes, domain separation, chain ID, nonce rules, and error codes once.
- Generate shared test vectors and run them against every implementation that parses or validates protocol data.
- Keep Go indexers and TypeScript clients read-only with respect to canonical state; all writes go through the Rust node API.
- C and C++ FFI calls must validate lengths, ownership, error returns, and panic/exception boundaries.
- AHMDev automation must be deterministic where used in CI and must not silently change protocol parameters.

## 7. Repository layout target

```text
rust/                 # authoritative node and protocol crates
wallet/               # wallet formats and signing interoperability tests
sdk/typescript/       # typed RPC SDK and application client
services/go-archive-inspector/ # read-only local archive inspection
native/c/              # bounded C11 byte/arithmetic helpers
native/cpp/            # C++20 operational telemetry helper, if justified
scripts/ahmdev/        # reviewed AHMDev developer automation
scripts/python/        # research and offline tooling
tests/vectors/         # language-neutral protocol test vectors
documentation/         # English specifications
documentation/fa/      # Persian specifications
```

Existing paths may be retained during migration; this is a target layout, not a claim that all directories already contain production code.

## 8. Implementation phases

1. **Protocol foundation:** freeze canonical serialization, address rules, signature format, nonce semantics, amount units, and error codes.
2. **Rust state machine:** make transfer application atomic and alias-safe; connect signature verification and account state to block execution.
3. **Cross-language conformance:** publish test vectors; make Python and TypeScript tooling consume the same fixtures; keep Go tooling read-only until a stable read API exists; do not infer canonical state from unverified data.
4. **Native optimization:** benchmark first; add C11/C++20 only for demonstrated bottlenecks and fuzz the FFI boundary.
5. **AHMDev tooling:** pin a version, add safe scripts for formatting, documentation checks, release preparation, and test orchestration.
6. **Network and operations:** implement authenticated P2P, synchronization, RPC, observability, backups, and reproducible node releases.
7. **Independent review:** security audit, economic stress testing, privacy review, legal review, and independent Sharia review before any real-value use.

## 9. Current status and non-goals

This document defines intended responsibilities. Go currently has a read-only archive inspector, not a live indexer or node service. C/C++ helpers and AHMDev automation are present, while production RPC, authenticated P2P, consensus, and a mainnet are not implemented. Existing Rust, Python, and TypeScript components remain prototypes and must pass local tests and CI before being treated as working integrations.

AHMCOIN has no hard maximum lifetime supply in the current economic design. That policy does not authorize uncontrolled issuance; issuance rules must remain explicit, deterministic, and independently reviewed.

Do not use the prototype for real funds or production custody.