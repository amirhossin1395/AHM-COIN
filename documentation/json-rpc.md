# Local JSON-RPC API

**Status:** experimental, read-only, loopback-only API. It is not a public RPC service.

## Start

```sh
ahmcoin-node rpc --data ./data/chain.json --listen 127.0.0.1:30334
```

The command loads and replay-validates the chain archive and restores the persistent mempool sidecar. It refuses non-loopback listen addresses.

## HTTP and JSON-RPC

Send HTTP POST requests to `http://127.0.0.1:30334/` with `Content-Type: application/json`.

### Chain status

```sh
curl -s http://127.0.0.1:30334/ \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","method":"ahm_chainStatus","params":{},"id":1}'
```

### Block by height

```json
{"jsonrpc":"2.0","method":"ahm_blockByHeight","params":{"height":1},"id":2}
```

### Bounded block range

Request up to 128 stored blocks beginning at a height. The response includes `has_more`. Use `next_from_height` only when `has_more` is true; it is `null` on the final or empty page. The starting height must be at least 1.

```json
{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":1,"limit":64},"id":5}
```

The server rejects a zero limit or any limit above 128.

### Block hash by height

Example: `{"jsonrpc":"2.0","method":"ahm_blockHashByHeight","params":{"height":1},"id":6}`

Height zero returns the configured genesis hash. Other heights return the deterministic hash of the stored block.

### Block by hash

Example: `{"jsonrpc":"2.0","method":"ahm_blockByHash","params":{"hash":"<64 lowercase hex characters>"},"id":7}`

### Transaction by ID

Example: `{"jsonrpc":"2.0","method":"ahm_transactionById","params":{"txid":"<transaction-id>"},"id":8}`

The result reports `pending` for a mempool transaction or `included` with its containing block height and hash for a transaction found in the local canonical archive.

### Paginated mempool transactions

Example: `{"jsonrpc":"2.0","method":"ahm_mempoolTransactions","params":{"limit":50,"offset":0},"id":9}`

The limit is required and must be 1..=100. Offset defaults to zero. The response includes the total count and `next_offset` when another page exists.

### Account

```json
{"jsonrpc":"2.0","method":"ahm_account","params":{"address":"ahm1..."},"id":3}
```

### Mempool status

```json
{"jsonrpc":"2.0","method":"ahm_mempoolStatus","params":{},"id":4}
```

Requests without an `id` are JSON-RPC notifications: the method is processed, but the server returns an empty response body. Request IDs may be strings, integers, or `null`; arrays, objects, booleans, and fractional numbers are rejected as invalid requests. Successful responses preserve the supplied ID.

Amounts are returned as decimal strings to avoid JSON number precision loss for u128 values.

## Safety boundary

- Read-only methods only; no remote transaction submission or wallet signing.
- Loopback addresses only; no authentication or TLS is provided.
- The HTTP parser accepts only `POST / HTTP/1.1`, requires a `Host` matching the loopback listener and `Content-Type: application/json`, and rejects browser `Origin` requests.
- Header lines are read with a strict bound before allocation; total headers are limited to 16 KiB and JSON bodies to 1 MiB.
- Malformed HTTP requests receive a 400 response; successful responses include `Cache-Control: no-store`.
- Each connection handles one request and closes.
- Do not tunnel or proxy this development endpoint onto a public interface.
- This API is not yet a stable compatibility contract.
