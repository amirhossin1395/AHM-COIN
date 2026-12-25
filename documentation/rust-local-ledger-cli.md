# Rust Local Ledger CLI

**Status:** experimental local CLI; CI verification is tracked by the repository workflow.

Build and test from the repository root:

```bash
cargo test --manifest-path rust/Cargo.toml --all-targets
cargo build --manifest-path rust/Cargo.toml --release --bin ahmcoin-node
```

Commands:

```bash
ahmcoin-node init --data ./data/devnet.json
ahmcoin-node status --data ./data/devnet.json
ahmcoin-node verify --data ./data/devnet.json
ahmcoin-node apply --data ./data/devnet.json --tx ./transaction.json --producer ahm1...
```

The `init` command creates an empty ledger and refuses to overwrite an existing state file. It does not mint coins or create a genesis allocation. `apply` loads a signed transaction JSON file, verifies it through the Rust core, applies the state transition, and persists the new snapshot.

An empty ledger has no spendable balances. There is intentionally no public mint/faucet or arbitrary genesis-allocation command. A deterministic, reviewed genesis specification and issuance policy must be designed before a usable public testnet can be initialized.

This is a single-process local ledger utility. It is not a peer-to-peer node, does not discover peers, and does not provide consensus or mainnet functionality.
