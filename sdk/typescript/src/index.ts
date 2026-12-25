export type JsonValue =
  | null | boolean | number | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export interface JsonRpcRequest<TParams extends JsonValue = JsonValue> {
  jsonrpc: "2.0";
  id: string | number;
  method: string;
  params: TParams;
}

export interface JsonRpcSuccess<TResult extends JsonValue = JsonValue> {
  jsonrpc: "2.0";
  id: string | number;
  result: TResult;
}

export interface JsonRpcFailure {
  jsonrpc: "2.0";
  id: string | number;
  error: { code: number; message: string; data?: JsonValue };
}

export type JsonRpcResponse<TResult extends JsonValue = JsonValue> =
  | JsonRpcSuccess<TResult>
  | JsonRpcFailure;

export interface NodeInfo {
  chain_id: string;
  software_version: string;
  height: number;
  best_block_hash: string;
  syncing: boolean;
}

export interface AccountInfo {
  address: string;
  balance_atomic: string;
  nonce: number;
}

export class AhmcoinRpcError extends Error {
  constructor(public readonly code: number, message: string, public readonly data?: JsonValue) {
    super(message);
    this.name = "AhmcoinRpcError";
  }
}

/** Minimal typed JSON-RPC client. It expects a separately running node RPC endpoint. */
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
  }

  private async call<TResult extends JsonValue>(
    method: string,
    params: JsonValue = {},
  ): Promise<TResult> {
    const request: JsonRpcRequest = {
      jsonrpc: "2.0",
      id: this.nextId++,
      method,
      params,
    };
    const response = await this.fetchImpl(this.endpoint, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(request),
    });
    if (!response.ok) {
      throw new Error(`AHMCOIN RPC HTTP error: ${response.status}`);
    }
    const payload = await response.json() as JsonRpcResponse<TResult>;
    if ("error" in payload) {
      throw new AhmcoinRpcError(payload.error.code, payload.error.message, payload.error.data);
    }
    return payload.result;
  }

  getNodeInfo(): Promise<NodeInfo> {
    return this.call<NodeInfo>("ahm_getNodeInfo");
  }

  getAccount(address: string): Promise<AccountInfo> {
    if (!address.startsWith("ahm1")) throw new TypeError("Invalid AHMCOIN address prefix");
    return this.call<AccountInfo>("ahm_getAccount", { address });
  }

  getBlock(heightOrHash: number | string): Promise<JsonValue> {
    return this.call<JsonValue>("ahm_getBlock", { block: heightOrHash });
  }
}
