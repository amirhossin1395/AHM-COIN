# Integrated Rust Node Runtime

**Status:** Experimental in-process runtime with bounded concurrent TCP peer workers.  
**Copyright:** C-2026

## What is implemented

The `NodeRuntime` type connects three existing Rust prototypes:

- `ChainState`: validates and applies local blocks.
- `Mempool`: admits signed transactions, enforces local nonce/balance policy, and selects candidate transactions.
- `P2pMessage`: provides typed message handling after a peer transport has decoded a frame.

Supported operations:

- Submit an Ed25519-signed transaction into the mempool.
- Return an explicit `TransactionAccepted` acknowledgement or a stable `TransactionRejected` reason code (`duplicate`, `mempool_full`, `transaction_too_large`, `invalid_signature`, or `state_rejected`).
- Select candidate transactions using the mempool's local policy.
- Apply one block and reconcile transactions included in that block.
- Answer ping messages with pong.
- Answer block-history requests with a bounded block batch.
- Accept a block batch atomically: if any block is invalid, the runtime leaves its chain and mempool unchanged.
- Enforce a maximum of 128 blocks per inbound batch.

## Integration example

```rust
use ahmcoin_core::{
    ChainState, Ledger, MempoolConfig, NodeRuntime,
};

let ledger = Ledger::new(70)?;
let genesis_hash = "00".repeat(32);
let chain = ChainState::from_genesis(ledger, &genesis_hash, 1_700_000_000)?;
let mut node = NodeRuntime::new(chain, MempoolConfig::default());
```

A production genesis process must supply a reviewed, independently trusted allocation and configuration. The example intentionally starts with an empty ledger.

## Atomicity and validation

The runtime stages a cloned chain and mempool before committing block or batch changes. Every block still passes through `ChainState::apply_block`, which checks height, parent, timestamp, producer address, signatures, nonce, balances, and duplicate transactions through the canonical Rust state transition path.

The CLI exposes `init-chain`, `serve`, `ping`, paginated trusted-peer `sync`, and loopback-only read-only `rpc`. The accept loop performs the peer handshake sequentially, then hands admitted peers to bounded worker threads. Each worker reads one bounded message per connection and dispatches it to `NodeRuntime`. The `serve` CLI restores the mempool sidecar at startup and persists accepted mempool changes. Accepted block batches are written to the chain archive. The chain archive and mempool sidecar are separate files, so cross-file crash atomicity is not guaranteed. The RPC server provides read-only chain status, block-by-height, bounded block-range pagination (up to 128 blocks), account, and mempool-status methods; it binds to loopback only.

## Boundaries

The CLI can run a basic TCP daemon, but this remains a minimal experimental node prototype. It does not provide:

- Peer discovery, authenticated peer identities, TLS/Noise encryption, connection quotas, or peer reputation.
- Automatic transaction gossip, persistent peer sessions, or automatic block synchronization loops. Transaction submission now returns a per-message acknowledgement, but there is still no automatic retry or gossip layer.
- Fork choice, chain reorganization, consensus, validator election, or production mining.
- A database-backed unified chain-and-mempool store or cross-file crash atomicity. The chain history is saved as a checksummed JSON archive and the mempool uses a separate checksummed sidecar snapshot.
- A production RPC service, wallet, explorer, or production genesis management. The existing JSON-RPC endpoint is experimental, read-only, and loopback-only.

The accept loop performs handshakes sequentially, then admitted peers are handled by bounded worker threads; each connection processes one message and closes. The TCP handshake currently checks only claimed protocol version and chain ID; it does not authenticate a peer's identity. Bind to `127.0.0.1` for local tests and do not expose this prototype to the public Internet. Do not expose the prototype as a public production node or use it with real funds.
