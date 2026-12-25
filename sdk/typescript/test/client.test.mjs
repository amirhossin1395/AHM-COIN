import test from "node:test";
import assert from "node:assert/strict";
import {
  AhmcoinClient,
  AhmcoinRpcError,
} from "../dist/index.js";

function fakeFetch(result, options = {}) {
  const calls = [];
  const fetchImpl = async (_url, init) => {
    calls.push(init);
    const request = JSON.parse(init.body);
    const payload = typeof result === "function" ? result(request) : result;
    return new Response(JSON.stringify(payload), {
      status: options.status ?? 200,
      headers: { "content-type": "application/json" },
    });
  };
  return { fetchImpl, calls };
}

test("client refuses non-loopback endpoints", () => {
  assert.throws(() => new AhmcoinClient("https://example.com"), /loopback/);
  assert.throws(() => new AhmcoinClient("http://192.168.1.5:30334"), /loopback/);
  assert.throws(() => new AhmcoinClient("ftp://127.0.0.1"), /HTTP or HTTPS/);
  assert.doesNotThrow(() => new AhmcoinClient("http://127.0.0.1:30334"));
  assert.doesNotThrow(() => new AhmcoinClient("http://[::1]:30334"));
});

test("getChainStatus calls the implemented method and validates response ID", async () => {
  const { fetchImpl, calls } = fakeFetch((request) => ({
    jsonrpc: "2.0",
    id: request.id,
    result: {
      chain_id: "AHMCOIN-TEST",
      height: 7,
      tip_hash: "00".repeat(32),
      accounts: 3,
      treasury_balance: "1200",
      producer_fee_percent: 70,
      mempool_size: 1,
    },
  }));
  const client = new AhmcoinClient("http://localhost:30334", fetchImpl);
  const status = await client.getChainStatus();
  assert.equal(status.height, 7);
  assert.equal(status.treasury_balance, "1200");
  assert.equal(JSON.parse(calls[0].body).method, "ahm_chainStatus");
  assert.equal(calls[0].cache, "no-store");
  assert.equal(calls[0].redirect, "error");
});

test("block range uses snake_case parameters and validates bounds", async () => {
  const { fetchImpl, calls } = fakeFetch((request) => ({
    jsonrpc: "2.0",
    id: request.id,
    result: { blocks: [], has_more: false, next_from_height: null },
  }));
  const client = new AhmcoinClient("http://127.0.0.1:30334", fetchImpl);
  const page = await client.getBlockRange(10, 32);
  assert.equal(page.has_more, false);
  assert.deepEqual(JSON.parse(calls[0].body).params, { from_height: 10, limit: 32 });
  assert.throws(() => client.getBlockRange(0), RangeError);
  assert.throws(() => client.getBlockRange(1, 129), RangeError);
});

test("account query matches the Rust RPC method and validates address shape", async () => {
  const { fetchImpl, calls } = fakeFetch((request) => ({
    jsonrpc: "2.0",
    id: request.id,
    result: { address: request.params.address, balance: "42", nonce: 2 },
  }));
  const client = new AhmcoinClient("http://127.0.0.1:30334", fetchImpl);
  const account = await client.getAccount("ahm1example");
  assert.equal(account.balance, "42");
  assert.equal(JSON.parse(calls[0].body).method, "ahm_account");
  assert.throws(() => client.getAccount("not-an-address"), TypeError);
});

test("RPC errors retain their protocol code", async () => {
  const { fetchImpl } = fakeFetch((request) => ({
    jsonrpc: "2.0",
    id: request.id,
    error: { code: -32601, message: "Method not found" },
  }));
  const client = new AhmcoinClient("http://127.0.0.1:30334", fetchImpl);
  await assert.rejects(
    client.getChainStatus(),
    (error) => error instanceof AhmcoinRpcError && error.code === -32601,
  );
});

test("mismatched IDs and malformed response envelopes are rejected", async () => {
  const mismatched = new AhmcoinClient("http://127.0.0.1:30334", async () =>
    new Response(JSON.stringify({ jsonrpc: "2.0", id: 999, result: {} })),
  );
  await assert.rejects(mismatched.getChainStatus(), /mismatched response/);

  const malformed = new AhmcoinClient("http://127.0.0.1:30334", async () =>
    new Response(JSON.stringify({ jsonrpc: "1.0", id: 1, result: {} })),
  );
  await assert.rejects(malformed.getChainStatus(), /invalid or mismatched response/);
});

test("block hash and transaction lookups call the expanded read-only RPC methods", async () => {
  const { fetchImpl, calls } = fakeFetch((request) => ({
    jsonrpc: "2.0",
    id: request.id,
    result: request.method === "ahm_blockHashByHeight"
      ? { height: 0, hash: "00".repeat(32) }
      : { transaction: {}, status: "pending", block_height: null, block_hash: null },
  }));
  const client = new AhmcoinClient("http://127.0.0.1:30334", fetchImpl);
  const genesis = await client.getBlockHashByHeight(0);
  assert.equal(genesis.hash, "00".repeat(32));
  const tx = await client.getTransactionById("tx-123");
  assert.equal(tx.status, "pending");
  assert.equal(JSON.parse(calls[0].body).method, "ahm_blockHashByHeight");
  assert.equal(JSON.parse(calls[1].body).method, "ahm_transactionById");
  assert.throws(() => client.getBlockByHash("ABC"), TypeError);
});

test("mempool transaction pages enforce client-side bounds", async () => {
  const { fetchImpl, calls } = fakeFetch((request) => ({
    jsonrpc: "2.0",
    id: request.id,
    result: { transactions: [], total: 0, offset: request.params.offset, next_offset: null },
  }));
  const client = new AhmcoinClient("http://127.0.0.1:30334", fetchImpl);
  const page = await client.getMempoolTransactions(25, 50);
  assert.equal(page.offset, 50);
  assert.deepEqual(JSON.parse(calls[0].body).params, { limit: 25, offset: 50 });
  assert.throws(() => client.getMempoolTransactions(101), RangeError);
  assert.throws(() => client.getMempoolTransactions(10, -1), RangeError);
});
