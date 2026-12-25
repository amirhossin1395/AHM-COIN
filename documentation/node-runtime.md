# Integrated Rust Node Runtime

**Status:** Experimental in-process integration layer.  
**Copyright:** C-2026

## What is implemented

The `NodeRuntime` type connects three existing Rust prototypes:

- `ChainState`: validates and applies local blocks.
- `Mempool`: admits signed transactions, enforces local nonce/balance policy, and selects candidate transactions.
- `P2pMessage`: provides typed message handling after a peer transport has decoded a frame.

Supported operations:

- Submit an Ed25519-signed transaction into the mempool.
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

P2P message framing and the handshake are handled by `PeerConnection`. The runtime does not open sockets or run an accept loop itself.

## Boundaries

This is an in-process coordinator, not a complete node daemon. It does not provide:

- Peer discovery, authenticated peer identities, TLS/Noise encryption, connection quotas, or peer reputation.
- Automatic transaction gossip or automatic block synchronization loops.
- Fork choice, chain reorganization, consensus, validator election, or production mining.
- Persistent mempool recovery or a database-backed chain store.
- RPC server, wallet, explorer, or production genesis management.

The TCP handshake currently checks only claimed protocol version and chain ID; it does not authenticate a peer's identity. Do not expose the prototype as a public production node or use it with real funds.
