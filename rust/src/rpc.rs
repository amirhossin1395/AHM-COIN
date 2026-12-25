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
    id: Option<Value>,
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
        return serde_json::to_vec(&failure(request.id.unwrap_or(Value::Null), -32600, "Invalid Request")).unwrap();
    }
    let id = request.id.clone().unwrap_or(Value::Null);
    if let Some(value) = request.id.as_ref() {
        let valid_id = value.is_null()
            || value.as_str().is_some()
            || value.as_i64().is_some()
            || value.as_u64().is_some();
        if !valid_id {
            return serde_json::to_vec(&failure(Value::Null, -32600, "Invalid Request")).unwrap();
        }
    }

    let response = match request.method.as_str() {
        "ahm_chainStatus" => {
            if !request.params.is_null() && request.params != json!({}) {
                failure(id.clone(), -32602, "Invalid params")
            } else {
                success(id.clone(), json!({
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
                Some(0) => failure(id.clone(), -32004, "Genesis block body is not stored"),
                Some(height) => match runtime.chain().blocks().iter().find(|block| block.header.height == height) {
                    Some(block) => success(id.clone(), serde_json::to_value(block).unwrap()),
                    None => failure(id.clone(), -32004, "Block not found"),
                },
                None => failure(id.clone(), -32602, "Expected params.height as an unsigned integer"),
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
                    success(id.clone(), json!({
                        "blocks": blocks,
                        "has_more": has_more,
                        "next_from_height": next_from_height
                    }))
                }
                _ => failure(id.clone(), -32602, "Expected from_height >= 1 and limit (1..=128)"),
            }
        }
        "ahm_account" => {
            let address = request.params.get("address").and_then(Value::as_str);
            match address {
                Some(address) if address.starts_with("ahm1") && address.is_ascii() && address.len() <= 128 => {
                    let account = runtime.chain().ledger().account(address);
                    success(id.clone(), json!({
                        "address": address,
                        "balance": account.balance.to_string(),
                        "nonce": account.nonce
                    }))
                }
                _ => failure(id.clone(), -32602, "Expected a valid params.address"),
            }
        }
        "ahm_blockHashByHeight" => {
            let height = request.params.get("height").and_then(Value::as_u64);
            match height {
                Some(0) => success(id.clone(), json!({
                    "height": 0,
                    "hash": runtime.chain().genesis_hash()
                })),
                Some(height) => match runtime.chain().blocks().iter().find(|block| block.header.height == height) {
                    Some(block) => match crate::block::block_hash(block) {
                        Ok(hash) => success(id.clone(), json!({ "height": height, "hash": hash })),
                        Err(_) => failure(id.clone(), -32603, "Block hash unavailable"),
                    },
                    None => failure(id.clone(), -32004, "Block not found"),
                },
                None => failure(id.clone(), -32602, "Expected params.height as an unsigned integer"),
            }
        }
        "ahm_blockByHash" => {
            let hash = request.params.get("hash").and_then(Value::as_str);
            match hash {
                Some(hash) if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    let found = runtime.chain().blocks().iter().find(|block| {
                        crate::block::block_hash(block).is_ok_and(|candidate| candidate == hash)
                    });
                    match found {
                        Some(block) => success(id.clone(), serde_json::to_value(block).unwrap()),
                        None => failure(id.clone(), -32004, "Block not found"),
                    }
                }
                _ => failure(id.clone(), -32602, "Expected params.hash as a 64-character hexadecimal string"),
            }
        }
        "ahm_transactionById" => {
            let txid = request.params.get("txid").and_then(Value::as_str);
            match txid {
                Some(txid) if txid.len() == 64 && txid.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    if let Some(tx) = runtime.mempool().transactions().into_iter().find(|tx| tx.txid == txid) {
                        success(id.clone(), json!({
                            "transaction": tx,
                            "status": "pending",
                            "block_height": Value::Null,
                            "block_hash": Value::Null
                        }))
                    } else {
                        let found = runtime.chain().blocks().iter().find_map(|block| {
                            block.transactions.iter().find(|tx| tx.txid == txid).map(|tx| {
                                (block, tx)
                            })
                        });
                        match found {
                            Some((block, tx)) => {
                                let hash = crate::block::block_hash(block).unwrap_or_default();
                                success(id.clone(), json!({
                                    "transaction": tx,
                                    "status": "included",
                                    "block_height": block.header.height,
                                    "block_hash": hash
                                }))
                            }
                            None => failure(id.clone(), -32004, "Transaction not found"),
                        }
                    }
                }
                _ => failure(id.clone(), -32602, "Expected params.txid as a non-empty string"),
            }
        }
        "ahm_mempoolTransactions" => {
            let offset = request.params.get("offset").and_then(Value::as_u64).unwrap_or(0);
            let limit = request.params.get("limit").and_then(Value::as_u64);
            match limit {
                Some(limit) if limit > 0 && limit <= 100 => {
                    let transactions = runtime.mempool().transactions();
                    let start = usize::try_from(offset).unwrap_or(usize::MAX).min(transactions.len());
                    let end = start.saturating_add(limit as usize).min(transactions.len());
                    let page = &transactions[start..end];
                    success(id.clone(), json!({
                        "transactions": page,
                        "total": transactions.len(),
                        "offset": start,
                        "next_offset": if end < transactions.len() { Some(end) } else { None }
                    }))
                }
                _ => failure(id.clone(), -32602, "Expected params.limit in the range 1..=100 and optional offset"),
            }
        }
        "ahm_mempoolStatus" => {
            if !request.params.is_null() && request.params != json!({}) {
                failure(id.clone(), -32602, "Invalid params")
            } else {
                success(id.clone(), json!({
                    "size": runtime.mempool().len(),
                    "transaction_ids": runtime.mempool().transactions().iter().map(|tx| tx.txid.clone()).collect::<Vec<_>>()
                }))
            }
        }
        _ => failure(id.clone(), -32601, "Method not found"),
    };
    // JSON-RPC notifications omit the id and must not receive a response.
    if request.id.is_none() {
        return Vec::new();
    }
    serde_json::to_vec(&response).unwrap_or_else(|_| {
        serde_json::to_vec(&failure(Value::Null, -32603, "Internal error")).unwrap()
    })
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    maximum: usize,
) -> Result<Option<Vec<u8>>, &'static str> {
    let mut output = Vec::new();
    loop {
        let available = reader.fill_buf().map_err(|_| "header read failed")?;
        if available.is_empty() {
            return if output.is_empty() { Ok(None) } else { Err("incomplete header line") };
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let count = newline.map_or(available.len(), |index| index + 1);
        if output.len().saturating_add(count) > maximum {
            return Err("headers too large");
        }
        output.extend_from_slice(&available[..count]);
        reader.consume(count);
        if newline.is_some() {
            return Ok(Some(output));
        }
    }
}

fn read_http_body(stream: &mut TcpStream) -> Result<Vec<u8>, &'static str> {
    stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(|_| "timeout setup failed")?;
    stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(|_| "timeout setup failed")?;
    let port = stream.local_addr().map_err(|_| "local address unavailable")?.port();
    let expected_host_v4 = format!("127.0.0.1:{port}");
    let expected_host_v6 = format!("[::1]:{port}");
    let mut reader = BufReader::new(stream);
    let request_line = read_bounded_line(&mut reader, 4096)?
        .ok_or("incomplete request line")?;
    if request_line != b"POST / HTTP/1.1\r\n" {
        return Err("only POST / HTTP/1.1 is supported");
    }

    let mut header_bytes = request_line.len();
    let mut content_length = None;
    let mut content_type_seen = false;
    let mut content_type_ok = false;
    let mut host_seen = false;
    let mut host_ok = false;
    let mut origin_seen = false;
    loop {
        let remaining = MAX_HEADER_BYTES.saturating_sub(header_bytes);
        let line = read_bounded_line(&mut reader, remaining)?
            .ok_or("incomplete headers")?;
        header_bytes = header_bytes.saturating_add(line.len());
        if line == b"\r\n" || line == b"\n" { break; }
        if !line.is_ascii() { return Err("headers must be valid ASCII"); }
        let line = std::str::from_utf8(&line).map_err(|_| "headers must be valid ASCII")?;
        let (name, value) = line.split_once(':').ok_or("malformed header")?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() { return Err("duplicate content length"); }
            content_length = Some(value.parse::<usize>().map_err(|_| "invalid content length")?);
        } else if name.eq_ignore_ascii_case("content-type") {
            if content_type_seen { return Err("duplicate content type"); }
            content_type_seen = true;
            let media_type = value.split(';').next().unwrap_or("").trim();
            content_type_ok = media_type.eq_ignore_ascii_case("application/json");
        } else if name.eq_ignore_ascii_case("host") {
            if host_seen { return Err("duplicate host header"); }
            host_seen = true;
            host_ok = value.eq_ignore_ascii_case(&expected_host_v4)
                || value.eq_ignore_ascii_case(&expected_host_v6)
                || value.eq_ignore_ascii_case(&format!("localhost:{port}"));
        } else if name.eq_ignore_ascii_case("origin") {
            origin_seen = true;
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("transfer encoding is not supported");
        }
    }

    if !host_ok { return Err("Host must match the loopback RPC listener"); }
    if !content_type_ok { return Err("Content-Type must be application/json"); }
    if origin_seen { return Err("browser Origin requests are not supported"); }
    let length = content_length.ok_or("content length is required")?;
    if length > MAX_BODY_BYTES { return Err("request body too large"); }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).map_err(|_| "incomplete request body")?;
    Ok(body)
}

fn write_http_response(
    stream: &mut TcpStream,
    body: &[u8],
    status: u16,
) -> std::io::Result<()> {
    let reason = if status == 200 { "OK" } else { "Bad Request" };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\n\r\n",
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
                let _ = write_http_response(&mut stream, &body, 400);
                continue;
            }
        };
        let body = handle_request(&runtime, &request_body);
        if let Err(error) = write_http_response(&mut stream, &body, 200) {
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
    fn bounded_header_reader_rejects_oversized_single_line() {
        let input = vec![b'a'; 32];
        let mut reader = BufReader::new(input.as_slice());
        assert_eq!(read_bounded_line(&mut reader, 16), Err("headers too large"));
    }

    #[test]
    fn bounded_header_reader_stops_at_newline_without_consuming_body() {
        let input = b"Header: value\r\nBODY";
        let mut reader = BufReader::new(&input[..]);
        assert_eq!(read_bounded_line(&mut reader, 32).unwrap().unwrap(), b"Header: value\r\n");
        let mut body = [0u8; 4];
        reader.read_exact(&mut body).unwrap();
        assert_eq!(&body, b"BODY");
    }

    fn http_request(raw: &str) -> Result<Vec<u8>, &'static str> {
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        client.write_all(raw.as_bytes()).unwrap();
        drop(client);
        read_http_body(&mut server)
    }

    #[test]
    fn http_parser_accepts_only_expected_local_json_request() {
        let body = r#"{"jsonrpc":"2.0","method":"ahm_chainStatus","id":1}"#;
        let request = format!(
            "POST / HTTP/1.1\r\nHost: 127.0.0.1:{{port}}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
            body.len(), body
        );
        // Resolve the ephemeral listener port without weakening the Host check.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        let request = request.replace("{port}", &address.port().to_string());
        client.write_all(request.as_bytes()).unwrap();
        drop(client);
        assert_eq!(read_http_body(&mut server).unwrap(), body.as_bytes());
    }

    #[test]
    fn http_parser_rejects_browser_origin_and_wrong_content_type() {
        let body = "{}";
        let base = |headers: &str| format!(
            "POST / HTTP/1.1\r\nHost: 127.0.0.1:{{port}}\r\nContent-Length: 2\r\n{headers}\r\n{}",
            body
        );
        for headers in [
            "Content-Type: text/plain\r\n",
            "Content-Type: application/json\r\nOrigin: https://attacker.example\r\n",
        ] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let mut client = TcpStream::connect(address).unwrap();
            let (mut server, _) = listener.accept().unwrap();
            let request = base(headers).replace("{port}", &address.port().to_string());
            client.write_all(request.as_bytes()).unwrap();
            drop(client);
            assert!(read_http_body(&mut server).is_err());
        }
    }

    #[test]
    fn http_parser_rejects_host_mismatch_and_duplicate_security_headers() {
        for headers in [
            "Host: attacker.example\r\nContent-Type: application/json\r\n",
            "Host: 127.0.0.1:{port}\r\nHost: localhost:{port}\r\nContent-Type: application/json\r\n",
            "Host: 127.0.0.1:{port}\r\nContent-Type: text/plain\r\nContent-Type: application/json\r\n",
        ] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let mut client = TcpStream::connect(address).unwrap();
            let (mut server, _) = listener.accept().unwrap();
            let request = format!(
                "POST / HTTP/1.1\r\n{headers}Content-Length: 2\r\n\r\n{{}}"
            ).replace("{port}", &address.port().to_string());
            client.write_all(request.as_bytes()).unwrap();
            drop(client);
            assert!(read_http_body(&mut server).is_err());
        }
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
    fn notification_is_processed_without_a_response() {
        let node = runtime();
        let response = handle_request(
            &node,
            br#"{"jsonrpc":"2.0","method":"ahm_chainStatus","params":{}}"#,
        );
        assert!(response.is_empty());
    }

    #[test]
    fn invalid_array_object_boolean_and_fractional_ids_are_rejected() {
        for id in ["[]", "{}", "true", "1.5"] {
            let body = format!(r#"{{"jsonrpc":"2.0","method":"ahm_chainStatus","id":{id}}}"#);
            let result = parsed(&runtime(), &body);
            assert_eq!(result["error"]["code"], -32600, "id={id}");
        }
    }

    #[test]
    fn string_and_integer_ids_are_preserved() {
        let string_id = parsed(&runtime(), r#"{"jsonrpc":"2.0","method":"ahm_chainStatus","id":"request-7"}"#);
        assert_eq!(string_id["id"], "request-7");
        let integer_id = parsed(&runtime(), r#"{"jsonrpc":"2.0","method":"ahm_chainStatus","id":7}"#);
        assert_eq!(integer_id["id"], 7);
    }

    #[test]
    fn transaction_lookup_and_mempool_pagination_return_bounded_results() {
        let node = runtime();
        let empty = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_mempoolTransactions","params":{"limit":10},"id":41}"#);
        assert_eq!(empty["result"]["total"], 0);
        assert!(empty["result"]["next_offset"].is_null());
        let bad = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_mempoolTransactions","params":{"limit":101},"id":42}"#);
        assert_eq!(bad["error"]["code"], -32602);
        let missing = parsed(&node, &format!(r#"{{"jsonrpc":"2.0","method":"ahm_transactionById","params":{{"txid":"{}"}},"id":43}}"#, "ff".repeat(32)));
        assert_eq!(missing["error"]["code"], -32004);
    }

    #[test]
    fn rpc_finds_included_transaction_and_block_by_hash() {
        let tx: crate::SignedTransaction = serde_json::from_str(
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
                producer: "ahm1rpcproducer".to_owned(),
            },
            transactions: vec![tx.clone()],
        };
        let expected_hash = crate::block::block_hash(&block).unwrap();
        chain.apply_block(&block).unwrap();
        let node = NodeRuntime::new(chain, MempoolConfig::default());

        let by_height = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockHashByHeight","params":{"height":1},"id":51}"#);
        assert_eq!(by_height["result"]["hash"], expected_hash);

        let by_hash = parsed(&node, &format!(
            r#"{{"jsonrpc":"2.0","method":"ahm_blockByHash","params":{{"hash":"{}"}},"id":52}}"#,
            expected_hash
        ));
        assert_eq!(by_hash["result"]["header"]["height"], 1);

        let by_txid = parsed(&node, &format!(
            r#"{{"jsonrpc":"2.0","method":"ahm_transactionById","params":{{"txid":"{}"}},"id":53}}"#,
            tx.txid
        ));
        assert_eq!(by_txid["result"]["status"], "included");
        assert_eq!(by_txid["result"]["block_height"], 1);
        assert_eq!(by_txid["result"]["block_hash"], expected_hash);
    }

    #[test]
    fn rpc_finds_pending_transaction_and_returns_mempool_page() {
        let tx: crate::SignedTransaction = serde_json::from_str(
            include_str!("../../tests/vectors/signed_transaction_v1.json")
        ).unwrap();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        let mut node = NodeRuntime::new(chain, MempoolConfig::default());
        let txid = tx.txid.clone();
        node.submit_transaction(tx).unwrap();

        let pending = parsed(&node, &format!(
            r#"{{"jsonrpc":"2.0","method":"ahm_transactionById","params":{{"txid":"{}"}},"id":54}}"#,
            txid
        ));
        assert_eq!(pending["result"]["status"], "pending");
        assert!(pending["result"]["block_height"].is_null());

        let page = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_mempoolTransactions","params":{"limit":1,"offset":0},"id":55}"#);
        assert_eq!(page["result"]["total"], 1);
        assert_eq!(page["result"]["transactions"][0]["txid"], txid);
        assert!(page["result"]["next_offset"].is_null());
    }

    #[test]
    fn block_hash_lookup_returns_genesis_and_rejects_unknown_hash() {
        let node = runtime();
        let genesis = parsed(&node, r#"{"jsonrpc":"2.0","method":"ahm_blockHashByHeight","params":{"height":0},"id":44}"#);
        assert_eq!(genesis["result"]["hash"], "00".repeat(32));
        let unknown = parsed(&node, &format!(
            r#"{{"jsonrpc":"2.0","method":"ahm_blockByHash","params":{{"hash":"{}"}},"id":45}}"#,
            "11".repeat(32)
        ));
        assert_eq!(unknown["error"]["code"], -32004);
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
