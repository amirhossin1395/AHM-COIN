export type JsonValue =
  | null | boolean | number | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export type JsonRpcId = string | number | null;

export interface JsonRpcRequest<TParams extends JsonValue = JsonValue> {
  jsonrpc: "2.0";
  id: string | number;
  method: string;
  params: TParams;
}

export interface JsonRpcSuccess<TResult = JsonValue> {
  jsonrpc: "2.0";
  id: JsonRpcId;
  result: TResult;
}

export interface JsonRpcFailure {
  jsonrpc: "2.0";
  id: JsonRpcId;
  error: { code: number; message: string; data?: JsonValue };
}

export type JsonRpcResponse<TResult = JsonValue> =
  | JsonRpcSuccess<TResult>
  | JsonRpcFailure;

export interface ChainStatus {
  chain_id: string;
  height: number;
  tip_hash: string;
  accounts: number;
  treasury_balance: string;
  producer_fee_percent: number;
  mempool_size: number;
}

export interface AccountInfo {
  address: string;
  balance: string;
  nonce: number;
}

export interface BlockRange {
  blocks: JsonValue[];
  has_more: boolean;
  next_from_height: number | null;
}

export interface MempoolStatus {
  size: number;
  transaction_ids: string[];
}

export interface BlockHashInfo {
  height: number;
  hash: string;
}

export interface TransactionInfo {
  transaction: JsonValue;
  status: "pending" | "included";
  block_height: number | null;
  block_hash: string | null;
}

export interface MempoolPage {
  transactions: JsonValue[];
  total: number;
  offset: number;
  next_offset: number | null;
}

export class AhmcoinRpcError extends Error {
  constructor(
    public readonly code: number,
    message: string,
    public readonly data?: JsonValue,
  ) {
    super(message);
    this.name = "AhmcoinRpcError";
  }
}

/**
 * Typed client for the current experimental, read-only AHMCOIN JSON-RPC API.
 *
 * The node binds RPC to loopback and rejects browser Origin headers. Use this
 * client from a trusted local Node.js process or desktop application, not from
 * a browser page or an internet-facing service.
 */
export class AhmcoinClient {
  private nextId = 1;

  constructor(
    private readonly endpoint: string,
    private readonly fetchImpl: typeof fetch = fetch,
  ) {
    const url = new URL(endpoint);
    if (url.protocol !== "http:" && url.protocol !== "https:") {
      throw new TypeError("RPC endpoint must use HTTP or HTTPS");
    }
    const hostname = url.hostname.replace(/^\[|\]$/g, "").toLowerCase();
    if (
      hostname !== "localhost"
      && hostname !== "127.0.0.1"
      && hostname !== "::1"
    ) {
      throw new TypeError("AHMCOIN RPC endpoint must be a loopback host");
    }
    if (url.username || url.password) {
      throw new TypeError("RPC endpoint must not contain credentials");
    }
  }

  private async call<TResult>(
    method: string,
    params: JsonValue = {},
  ): Promise<TResult> {
    const id = this.nextId++;
    const request: JsonRpcRequest = {
      jsonrpc: "2.0",
      id,
      method,
      params,
    };
    const response = await this.fetchImpl(this.endpoint, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(request),
      cache: "no-store",
      redirect: "error",
    });
    if (!response.ok) {
      throw new Error(`AHMCOIN RPC HTTP error: ${response.status}`);
    }

    let payload: unknown;
    try {
      payload = await response.json();
    } catch {
      throw new Error("AHMCOIN RPC returned invalid JSON");
    }
    if (
      typeof payload !== "object"
      || payload === null
      || !("jsonrpc" in payload)
      || payload.jsonrpc !== "2.0"
      || !("id" in payload)
      || payload.id !== id
    ) {
      throw new Error("AHMCOIN RPC returned an invalid or mismatched response");
    }
    if ("error" in payload) {
      const error = payload.error;
      if (
        typeof error !== "object"
        || error === null
        || !("code" in error)
        || typeof error.code !== "number"
        || !("message" in error)
        || typeof error.message !== "string"
      ) {
        throw new Error("AHMCOIN RPC returned a malformed error");
      }
      throw new AhmcoinRpcError(
        error.code,
        error.message,
        "data" in error ? error.data as JsonValue : undefined,
      );
    }
    if (!("result" in payload)) {
      throw new Error("AHMCOIN RPC response has no result");
    }
    return payload.result as TResult;
  }

  getChainStatus(): Promise<ChainStatus> {
    return this.call<ChainStatus>("ahm_chainStatus");
  }

  getBlockByHeight(height: number): Promise<JsonValue> {
    if (!Number.isSafeInteger(height) || height < 1) {
      throw new RangeError("Block height must be a positive safe integer");
    }
    return this.call<JsonValue>("ahm_blockByHeight", { height });
  }

  getBlockRange(fromHeight: number, limit = 64): Promise<BlockRange> {
    if (!Number.isSafeInteger(fromHeight) || fromHeight < 1) {
      throw new RangeError("Starting block height must be a positive safe integer");
    }
    if (!Number.isInteger(limit) || limit < 1 || limit > 128) {
      throw new RangeError("Block range limit must be between 1 and 128");
    }
    return this.call<BlockRange>("ahm_blockRange", {
      from_height: fromHeight,
      limit,
    });
  }

  getAccount(address: string): Promise<AccountInfo> {
    if (!/^ahm1[\x21-\x7e]{1,124}$/.test(address)) {
      throw new TypeError("Invalid AHMCOIN address format");
    }
    return this.call<AccountInfo>("ahm_account", { address });
  }

  getMempoolStatus(): Promise<MempoolStatus> {
    return this.call<MempoolStatus>("ahm_mempoolStatus");
  }

  getBlockHashByHeight(height: number): Promise<BlockHashInfo> {
    if (!Number.isSafeInteger(height) || height < 0) {
      throw new RangeError("Block height must be a non-negative safe integer");
    }
    return this.call<BlockHashInfo>("ahm_blockHashByHeight", { height });
  }

  getBlockByHash(hash: string): Promise<JsonValue> {
    if (!/^[0-9a-f]{64}$/.test(hash)) {
      throw new TypeError("Block hash must be 64 lowercase hexadecimal characters");
    }
    return this.call<JsonValue>("ahm_blockByHash", { hash });
  }

  getTransactionById(txid: string): Promise<TransactionInfo> {
    if (!/^[\x21-\x7e]{1,128}$/.test(txid)) {
      throw new TypeError("Transaction ID must be 1..128 printable ASCII characters");
    }
    return this.call<TransactionInfo>("ahm_transactionById", { txid });
  }

  getMempoolTransactions(limit = 50, offset = 0): Promise<MempoolPage> {
    if (!Number.isInteger(limit) || limit < 1 || limit > 100) {
      throw new RangeError("Mempool page limit must be between 1 and 100");
    }
    if (!Number.isSafeInteger(offset) || offset < 0) {
      throw new RangeError("Mempool offset must be a non-negative safe integer");
    }
    return this.call<MempoolPage>("ahm_mempoolTransactions", { limit, offset });
  }
}
