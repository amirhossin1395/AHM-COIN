# AHMCOIN Wallet and Signed Transaction Prototype

**Status:** prototype cryptographic building blocks; not production-ready.  
**Copyright:** C-2026

## Features

- Ed25519 keypair generation through the maintained `cryptography` library.
- Address derivation: `ahm1` plus the first 40 hexadecimal characters of SHA-256(public key).
- Encrypted keystore using scrypt key derivation and AES-256-GCM authenticated encryption.
- Signed transaction envelope with chain identifier, sender, recipient, amount, nonce, and fee.
- Signature, sender-address, and transaction-ID verification.
- Refusal to overwrite existing keystore and output files.

## Install

```bash
python -m pip install -r requirements.txt
```

## Create and inspect a wallet

```bash
python wallet_cli.py create --out wallets/my-wallet.json
python wallet_cli.py address --keystore wallets/my-wallet.json
```

Use a unique, long passphrase. Back up the encrypted keystore and passphrase separately. If the passphrase is lost, the wallet cannot be recovered. Do not send the keystore or passphrase to anyone.

## Sign a test transaction

```bash
python wallet_cli.py sign --keystore wallets/my-wallet.json --to ahm1<recipient-address> --amount 25 --nonce 0 --fee 1
```

This creates a signed JSON envelope only. It does not broadcast the transaction, debit a balance, or place the transaction in a live mempool.

## Security and integration limitations

- These primitives have not undergone independent cryptographic or application security audits.
- The prototype currently has no balance/state transition engine, nonce database, mempool, fee market, transaction inclusion rules, or replay-protection enforcement by a validating network.
- The local test-chain block format has not yet been upgraded to require these signatures. A signed envelope is not yet a spendable on-chain payment.
- The address format is provisional and must be versioned before public testnet launch.
- Key backup, secure memory handling, hardware-wallet support, recovery, and malicious-file defenses remain future work.
- Never use this prototype to store real funds or secrets of value.
