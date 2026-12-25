# Rust Signed Transaction Verification

**Status:** experimental Rust implementation; tests pass in CI.

## Purpose

The Rust core now verifies the transaction envelope produced by the Python prototype wallet before applying a transfer to the in-memory ledger.

The verifier checks:

1. The fixed local-testnet chain ID: `ahmcoin-local-testnet-v0`.
2. Ed25519 public-key encoding and the sender address derived from SHA-256(public_key), using the first 20 digest bytes.
3. An Ed25519 signature over canonical UTF-8 JSON.
4. The transaction ID: SHA-256 of canonical JSON containing `payload`, `public_key`, and `signature`.
5. Canonical lowercase hexadecimal encoding for public key and signature.
6. A bounded ASCII recipient address (`ahm1` prefix, 5–128 bytes).

## Canonical encoding

Object keys are emitted in lexicographic field order, separators are compact (no spaces), and strings are UTF-8. The payload fields are `amount`, `chain_id`, `fee`, `nonce`, `recipient`, and `sender`. The transaction-ID object keys are `payload`, `public_key`, and `signature`. Address strings are restricted to bounded ASCII and public-key/signature hex must be lowercase, preventing alternate textual encodings of the same key or signature.

This format is intended to match `wallet/crypto.py` and `wallet/transactions.py`. Any change to field names, number encoding, Unicode handling, or canonicalization requires cross-language test vectors and a versioned protocol change.

## Ledger integration

`Ledger::apply_signed_transaction` verifies the envelope and then calls the existing atomic transfer path. The ledger still enforces balance, nonce, duplicate transaction ID, amount, fee arithmetic, and fee split rules.

## Important limitations

- The chain ID is a local-testnet constant, not a production network identity.
- This is not a P2P node, mempool, block executor, fork-choice rule, or consensus protocol.
- The in-memory ledger is not persistent and has no authenticated genesis configuration.
- No independent cryptographic audit has been performed.
- The current address format is provisional and has no checksum or network-version byte.
- The current chain ID remains a local-testnet constant; mainnet identity and address-version migration are not specified.
- Cross-language CI must pass before this implementation is considered verified.

Do not use this prototype to store meaningful funds or handle production private keys.
