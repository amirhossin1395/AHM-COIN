# AHMCOIN TypeScript SDK

**Status:** initial typed client for the experimental, read-only local JSON-RPC API. This package is not yet a published npm package.

## Build

```sh
cd sdk/typescript
npm install
npm run typecheck
npm run build
npm test
```

## Example

```ts
import { AhmcoinClient } from "@ahmcoin/sdk";

const client = new AhmcoinClient("http://127.0.0.1:30334");

const status = await client.getChainStatus();
console.log(status.height, status.tip_hash);

const page = await client.getBlockRange(1, 64);
console.log(page.blocks.length, page.has_more);

const account = await client.getAccount("ahm1...");
console.log(account.balance, account.nonce);
```

## Supported methods

- `getChainStatus()` → `ahm_chainStatus`
- `getBlockByHeight(height)` → `ahm_blockByHeight`
- `getBlockRange(fromHeight, limit)` → `ahm_blockRange`
- `getAccount(address)` → `ahm_account`
- `getMempoolStatus()` → `ahm_mempoolStatus`

The SDK validates loopback endpoint hosts, request parameters, JSON-RPC response IDs, and error envelopes. Its Node.js test suite covers endpoint restrictions, method/parameter mapping, response-ID matching, and RPC error handling. It does not expose transaction submission, signing, wallet secrets, or write operations.

## Security and compatibility

The Rust node RPC server is loopback-only, unauthenticated, and unencrypted. It rejects browser `Origin` requests, so this SDK is intended for a trusted local Node.js process or desktop application—not a browser page, public web server, or internet-facing deployment. Do not tunnel or proxy the endpoint to a public interface.

The API is experimental and may change before a stable release. Amounts are decimal strings because the ledger uses `u128`; do not convert them to JavaScript `number` for arithmetic. Use `BigInt` after validating the decimal string.

Copyright C-2026
