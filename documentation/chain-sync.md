# Trusted-Peer Chain Synchronization

**Status:** experimental, one-shot paginated synchronization is implemented in the Rust CLI. This is not trustless synchronization and does not implement fork choice or reorganization.

## Command

```sh
ahmcoin-node sync --data ./data/chain.json --peer 127.0.0.1:30333
```

The command:
1. Loads and replays the local chain archive.
2. Restores the persistent mempool sidecar.
3. Requests block pages beginning at local height + 1 (up to 128 blocks per page).
4. Validates every block in order using the existing local state-transition rules.
5. Saves the validated chain archive after each page.
6. Stops on an empty or short page, or at a fixed per-run safety limit.

## Trust and limitations

- The peer handshake currently checks protocol version, chain ID, and claimed node ID only. The claimed ID is not cryptographically authenticated.
- Transport is plain TCP: no TLS or Noise encryption, confidentiality, or transport integrity.
- A malicious peer can withhold blocks or waste resources. Local validation rejects invalid blocks, but there is no consensus rule to compare competing valid histories.
- Sync only appends to the current tip. It cannot resolve forks, select the canonical chain, or reorganize state.
- Use only a trusted peer on localhost or a private network. Do not expose this prototype to the public internet.

A production design requires authenticated peer identity, encrypted transport, rate limits, peer scoring, checkpoint/genesis trust policy, fork-choice rules, cumulative-work or validator-weight verification, and adversarial network testing.
