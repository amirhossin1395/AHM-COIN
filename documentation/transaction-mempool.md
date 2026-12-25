# Rust Transaction Mempool

**Status:** Experimental in-memory prototype.  
**Copyright:** C-2026

## Implemented

- Bounded transaction count and serialized transaction size.
- Ed25519 signature, chain-domain, sender-address, and transaction-ID verification through the canonical Rust verifier.
- Duplicate transaction rejection.
- Admission only when the transaction can execute after the current ledger and the already-pending transactions. Contiguous future nonces are supported; nonce gaps are rejected.
- Deterministic local block selection: currently executable sender-head transactions are selected by descending absolute fee, with transaction ID as the tie-breaker.
- Reconciliation after a block: included transactions are removed and the remaining pool is replay-validated against the new ledger.
- Unit tests for valid admission, duplicates, invalid signatures, nonce gaps, capacity, size limits, nonce ordering, fee priority, and reconciliation.

## API

The module is exported from ahmcoin_core:

- Mempool::default()
- Mempool::new(MempoolConfig { max_transactions, max_transaction_bytes })
- admit(&Ledger, SignedTransaction)
- select_for_block(&Ledger, max_count, max_bytes)
- reconcile(&Ledger, included_txids)

## Important boundaries

The mempool is local node policy, not consensus. Different nodes may have different pending transactions and selection policies. Every proposed block must still be independently validated by the Rust block executor.

The pool is memory-only and is lost on process restart. It has no P2P gossip, fee market, replacement-by-fee, expiration policy, rate limiting by peer, persistent journal, or adversarial-load benchmark. Fee selection currently uses absolute fee, not fee-per-byte. The simulation uses a virtual producer account solely to test pending sender balances; this does not create rewards or modify the canonical ledger.

This module does not make AHMCOIN a public network or production-ready cryptocurrency.
