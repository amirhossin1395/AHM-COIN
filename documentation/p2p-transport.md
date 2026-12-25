# Rust TCP Peer Transport

**Status:** Experimental local TCP transport prototype.  
**Copyright:** C-2026

## Implemented

- Length-prefixed JSON frames with a configurable maximum size and validation before allocation.
- Five-second handshake timeout and bounded handshake payload.
- Protocol-version and chain-ID checks; rejects empty/oversized peer IDs and self-connections.
- TCP connect and accept helpers, plus send/receive methods.
- Typed messages for ping/pong, signed transaction transfer, block requests, and block batches.
- Localhost integration test proving two peers can handshake and exchange ping/pong messages.
- Tests for malformed, empty, and oversized frames and invalid handshakes.

## CLI integration

The Rust binary exposes an experimental `serve` command that uses this transport with `NodeRuntime`. The accept loop performs handshakes sequentially, then admitted peers are handled by bounded worker threads; each connection processes one message and closes. `ping` can be used to verify a local handshake and ping/pong exchange. See [the node runtime guide](node-runtime.md) for commands and archive setup.

## Important boundaries

This is a minimal TCP transport foundation, not a complete P2P network. It does not yet provide peer discovery, authenticated node identities, TLS or Noise encryption, persistent peer management, per-peer rate limits, transaction gossip, automatic block synchronization, fork choice, or consensus. The current bounded peer manager and worker limit do not authenticate the claimed peer identity. The current handshake proves only that both peers claim the same configured chain ID and protocol version; it does not prove identity or trust.

The CLI now refuses non-loopback bind addresses for this unauthenticated transport. Do not remove that restriction until authenticated peer identity, encrypted transport, rate limits, and adversarial tests are implemented. Do not expose this prototype to the public Internet as a production node. Every received transaction and block must be validated independently by the canonical Rust ledger and block executor.
