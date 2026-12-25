# Rust and TypeScript Engineering Architecture

**Status:** architecture decision and initial scaffolding; not a production implementation.  
**Copyright:** C-2026

## Language responsibilities

- **Rust:** consensus-critical and state-critical node components: deterministic state transitions, block validation, transaction execution, P2P protocol implementation, and performance-sensitive cryptographic integration. Safety invariants and reproducible builds are mandatory.
- **TypeScript:** developer SDK, typed JSON-RPC client, explorer/dashboard frontend, and API-facing integration. It must not independently decide consensus validity or balances.
- **Python:** research, economic simulation, data analysis, and test tooling. Python is not the authoritative consensus implementation.

## Repository layout

- `rust/`: Cargo workspace root and Rust core crate.
- `sdk/typescript/`: strict TypeScript SDK package.
- Existing Python prototypes remain research/test scaffolding until behavior is specified, ported, and cross-validated.

## Initial components

The Rust crate contains a deterministic in-memory account transfer primitive using integer atomic units, checked arithmetic, explicit genesis allocation, sequential nonces, duplicate transaction-ID rejection, and deterministic fee splitting. It does **not** yet verify transaction signatures, execute blocks, persist state, or implement consensus.

The TypeScript package contains a typed JSON-RPC client contract for a future node API. It expects a node endpoint; no RPC server is implemented yet.

## Engineering rules

1. Consensus and money arithmetic use integer atomic units only; no floating-point token balances.
2. Rust is the single source of truth for consensus state transitions.
3. TypeScript clients display node results and submit requests; they do not calculate authoritative state.
4. RPC schemas are versioned and documented before public release.
5. Python and Rust implementations must share golden test vectors before Python research code can be retired.
6. No public funds, production keys, or mainnet launch before independent audits and adult/legal oversight.

## Build and test

Rust (requires Rust toolchain):
```bash
cd rust
cargo test
```

TypeScript (requires Node.js and npm):
```bash
cd sdk/typescript
npm install
npm run typecheck
npm run build
```

These commands are instructions, not claims that the current repository CI has already executed them.
