//! Loopback-only, read-only JSON-RPC 2.0 endpoint for local development.
//! This is deliberately not an internet-facing or authenticated API.
use crate::NodeRuntime;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Deserialize)]
struct RpcRequest {
    jsonrpc: String,
    method: String,
    #[serde(default)]
    params: Value,
    #[serde(default)]
    id: Value,
}

#[derive(Debug, Serialize)]
struct RpcError {
    code: i32,
    message: &'static str,
}

#[derive(Debug, Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcError>,
    id: Value,
}

fn success(id: Value, result: Value) -> RpcResponse {
    RpcResponse { jsonrpc: "2.0", result: Some(result), error: None, id }
}

fn failure(id: Value, code: i32, message: &'static str) -> RpcResponse {
    RpcResponse {
        jsonrpc: "2.0",
        result: None,
        error: Some(RpcError { code, message }),
        id,
    }
}

/// Process a JSON-RPC request without performing any state mutation.
pub fn handle_request(runtime: &NodeRuntime, body: &[u8]) -> Vec<u8> {
    let request: RpcRequest = match serde_json::from_slice(body) {
        Ok(request) => request,
        Err(_) => return serde_json::to_vec(&failure(Value::Null, -32700, "Parse error")).unwrap(),
    };
    if request.jsonrpc != "2.0" {
        return serde_json::to_vec(&failure(request.id, -32600, "Invalid Request")).unwrap();
    }

    let response = match request.method.as_str() {
        "ahm_chainStatus" => {
            if !request.params.is_null() && request.params != json!({}) {
                failure(request.id, -32602, "Invalid params")
            } else {
                success(request.id, json!({
                    "chain_id": crate::signed_transaction::CHAIN_ID,
                    "height": runtime.chain().height(),
                    "tip_hash": runtime.chain().tip_hash(),
                    "accounts": runtime.chain().ledger().account_count(),
                    "treasury_balance": runtime.chain().ledger().treasury_balance().to_string(),
                    "producer_fee_percent": runtime.chain().ledger().producer_fee_percent(),
                    "mempool_size": runtime.mempool().len()
                }))
            }
        }
        "ahm_blockByHeight" => {
            let height = request.params.get("height").and_then(Value::as_u64);
            match height {
                Some(0) => failure(request.id, -32004, "Genesis block body is not stored"),
                Some(height) => match runtime.chain().blocks().iter().find(|block| block.header.height == height) {
                    Some(block) => success(request.id, serde_json::to_value(block).unwrap()),
                    None => failure(request.id, -32004, "Block not found"),
                },
                None => failure(request.id, -32602, "Expected params.height as an unsigned integer"),
            }
        }
        "ahm_blockRange" => {
            let from_height = request.params.get("from_height").and_then(Value::as_u64);
            let limit = request.params.get("limit").and_then(Value::as_u64);
            match (from_height, limit) {
                (Some(from_height), Some(limit)) if from_height > 0 && limit > 0 && limit <= 128 => {
                    // Read one extra item to distinguish a full page from the final page.
                    let mut blocks = runtime.chain().blocks().iter()
                        .filter(|block| block.header.height >= from_height)
                        .take(limit as usize + 1)
                        .collect::<Vec<_>>();
                    let has_more = blocks.len() > limit as usize;
                    if has_more { blocks.pop(); }
                    let next_from_height = if has_more {
                        blocks.last().and_then(|block| block.header.height.checked_add(1))
                    } else {
                        None
                    };
                    success(request.id, json!({
                        "blocks": blocks,
                        "has_more": has_more,
                        "next_from_height": next_from_height
                    }))
                }
                _ => failure(request.id, -32602, "Expected from_height >= 1 and limit (1..=128)"),
            }
        }
        "ahm_account" => {
            let address = request.params.get("address").and_then(Value::as_str);
            match address {
                Some(address) if address.starts_with("ahm1") && address.is_ascii() && address.len() <= 128 => {
                    let account = runtime.chain().ledger().account(address);
                    success(request.id, json!({
                        "address": address,
                        "balance": account.balance.to_string(),
                        "nonce": account.nonce
                    }))
                }
                _ => failure(request.id, -32602, "Expected a valid params.address"),
            }
        }
        "ahm_mempoolStatus" => {
            if !request.params.is_null() && request.params != json!({}) {
                failure(request.id, -32602, "Invalid params")
            } else {
                success(request.id, json!({
                    "size": runtime.mempool().len(),
                    "transaction_ids": runtime.mempool().transactions().iter().map(|tx| tx.txid.clone()).collect::<Vec<_>>()
                }))
            }
        }
        _ => failure(request.id, -32601, "Method not found"),
    };
    serde_json::to_vec(&response).unwrap_or_else(|_| {
        serde_json::to_vec(&failure(Value::Null, -32603, "Internal error")).unwrap()
    })
}

fn read_http_body(stream: &mut TcpStream) -> Result<Vec<u8>, &'static str> {
    stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(|_| "timeout setup failed")?;
    stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(|_| "timeout setup failed")?;
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line).map_err(|_| "request read failed")?;
    if request_line.len() > 4096 || !request_line.starts_with("POST ") {
        return Err("only POST is supported");
    }

    let mut header_bytes = request_line.len();
    let mut content_length = None;
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).map_err(|_| "header read failed")?;
        if read == 0 { return Err("incomplete headers"); }
        header_bytes = header_bytes.saturating_add(read);
        if header_bytes > MAX_HEADER_BYTES { return Err("headers too large"); }
        if line == "\r\n" || line == "\n" { break; }
        let (name, value) = line.split_once(':').ok_or("malformed header")?;
        if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() { return Err("duplicate content length"); }
            content_length = Some(value.trim().parse::<usize>().map_err(|_| "invalid content length")?);
        }
        if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("transfer encoding is not supported");
        }
    }

    let length = content_length.ok_or("content length is required")?;
    if length > MAX_BODY_BYTES { return Err("request body too large"); }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).map_err(|_| "incomplete request body")?;
    Ok(body)
}

fn write_http_response(stream: &mut TcpStream, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    stream.flush()
}

/// Serve read-only JSON-RPC on a loopback address only. The caller must bind
/// explicitly to 127.0.0.1 or ::1; public interfaces are rejected here too.
pub fn serve(listener: TcpListener, runtime: NodeRuntime) -> Result<(), String> {
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    if !address.ip().is_loopback() {
        return Err("JSON-RPC is restricted to loopback addresses".into());
    }
    eprintln!("AHMCOIN read-only JSON-RPC listening on http://{address}");
    eprintln!("No authentication or TLS: loopback access only; do not expose this port.");
    for incoming in listener.incoming() {
        let stream = match incoming {
            Ok(stream) => stream,
            Err(error) => {
                eprintln!("RPC accept error: {error}");
                continue;
            }
        };
        let mut stream = stream;
        let request_body = match read_http_body(&mut stream) {
            Ok(value) => value,
            Err(message) => {
                let body = serde_json::to_vec(&failure(Value::Null, -32600, message)).unwrap();
                // Best-effort error response; malformed clients are then disconnected.
                let _ = write_http_response(&mut stream, &body);
                continue;
            }
        };
        let body = handle_request(&runtime, &request_body);
        if let Err(error) = write_http_response(&mut stream, &body) {
            eprintln!("RPC response write error: {error}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChainState, Ledger, MempoolConfig};

    fn runtime() -> NodeRuntime {
        let ledger = Ledger::new(70).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        NodeRuntime::new(chain, MempoolConfig::default())
    }

    fn parsed(runtime: &NodeRuntime, body: &str) -> Value {
        serde_json::from_slice(&handle_request(runtime, body.as_bytes())).unwrap()
    }

    #[test]
    fn chain_status_is_read_only_and_returns_chain_metadata() {
        let node = runtime();
        let result = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_chainStatus","params":{},"id":1}"#);
        assert_eq!(result["result"]["height"], 0);
        assert_eq!(result["result"]["mempool_size"], 0);
        assert_eq!(node.chain().height(), 0);
    }

    #[test]
    fn unknown_method_returns_json_rpc_method_not_found() {
        let result = parsed(&runtime(), r#"{"jsonrpc":"2.0","method":"unknown","id":"x"}"#);
        assert_eq!(result["error"]["code"], -32601);
        assert_eq!(result["id"], "x");
    }

    #[test]
    fn malformed_json_returns_parse_error() {
        let result: Value = serde_json::from_slice(&handle_request(&runtime(), b"{")).unwrap();
        assert_eq!(result["error"]["code"], -32700);
    }

    #[test]
    fn block_range_requires_bounded_positive_limit() {
        let node = runtime();
        let bad_zero = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":1,"limit":0},"id":4}"#);
        assert_eq!(bad_zero["error"]["code"], -32602);
        let bad_large = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":1,"limit":129},"id":5}"#);
        assert_eq!(bad_large["error"]["code"], -32602);
        let bad_missing = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":1},"id":6}"#);
        assert_eq!(bad_missing["error"]["code"], -32602);
    }

    #[test]
    fn block_range_returns_stored_block_and_final_page_cursor() {
        use crate::signed_transaction::SignedTransaction;
        let tx: SignedTransaction = serde_json::from_str(
            include_str!("../../tests/vectors/signed_transaction_v1.json")
        ).unwrap();
        let sender = tx.payload.sender.clone();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&sender, 1_000_000).unwrap();
        let mut chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        let block = crate::Block {
            header: crate::BlockHeader {
                height: 1,
                previous_hash: chain.tip_hash().to_owned(),
                timestamp: 1,
                producer: "ahm1producer".to_owned(),
            },
            transactions: vec![tx],
        };
        chain.apply_block(&block).unwrap();
        let node = NodeRuntime::new(chain, MempoolConfig::default());
        let result = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":1,"limit":1},"id":9}"#);
        assert_eq!(result["result"]["blocks"].as_array().unwrap().len(), 1);
        assert_eq!(result["result"]["has_more"], false);
        assert!(result["result"]["next_from_height"].is_null());
    }
    #[test]
    fn block_range_rejects_zero_start_height() {
        let result = parsed(&runtime(), r#"{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":0,"limit":10},"id":7}"#);
        assert_eq!(result["error"]["code"], -32602);
    }

    #[test]
    fn empty_block_range_has_no_next_page() {
        let result = parsed(&runtime(), r#"{"jsonrpc":"2.0","method":"ahm_blockRange","params":{"from_height":1,"limit":10},"id":8}"#);
        assert_eq!(result["result"]["blocks"].as_array().unwrap().len(), 0);
        assert_eq!(result["result"]["has_more"], false);
        assert!(result["result"]["next_from_height"].is_null());
    }
    #[test]
    fn rpc_rejects_bad_params_and_unknown_block() {
        let node = runtime();
        let bad = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockByHeight","params":{"height":-1},"id":2}"#);
        assert_eq!(bad["error"]["code"], -32602);
        let missing = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockByHeight","params":{"height":9},"id":3}"#);
        assert_eq!(missing["error"]["code"], -32004);
    }
}
