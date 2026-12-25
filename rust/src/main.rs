use ahmcoin_core::rpc;
use ahmcoin_core::{
    Block, BlockHeader, ChainState, Handshake, Ledger, MempoolConfig, NodeRuntime,
    PeerConnection, PeerManager, P2pMessage, SignedTransaction,
};
use std::env;
use std::fs;
use std::collections::HashSet;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

struct ConnectionSlotGuard {
    counter: Arc<AtomicUsize>,
}

impl ConnectionSlotGuard {
    fn try_acquire(counter: Arc<AtomicUsize>, limit: usize) -> Option<Self> {
        counter.fetch_update(
            Ordering::AcqRel,
            Ordering::Acquire,
            |active| (active < limit).then_some(active + 1),
        ).ok()?;
        Some(Self { counter })
    }
}

impl Drop for ConnectionSlotGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
    }
}

fn require_loopback_listener(address: SocketAddr, service: &str) -> Result<(), String> {
    if address.ip().is_loopback() {
        Ok(())
    } else {
        Err(format!("{service} is restricted to loopback until peer identity authentication and encrypted transport are implemented"))
    }
}

fn usage() {
    eprintln!("AHMCOIN experimental local ledger and TCP node");
    eprintln!("Usage:");
    eprintln!("  ahmcoin-node init   --data <snapshot.json> [--producer-fee-percent <0..100>]");
    eprintln!("  ahmcoin-node status --data <snapshot.json>");
    eprintln!("  ahmcoin-node verify --data <snapshot.json>");
    eprintln!("  ahmcoin-node apply  --data <snapshot.json> --tx <signed-tx.json> --producer <ahm1...>");
    eprintln!("  ahmcoin-node init-chain --data <chain-archive.json>");
    eprintln!("  ahmcoin-node serve --data <chain-archive.json> --listen <127.0.0.1:30333> [--node-id <id>] [--max-peers <1..1024>] [--allow-peer <id> ...]");
    eprintln!("  ahmcoin-node ping --peer <127.0.0.1:30333> [--node-id <id>]");
    eprintln!("  ahmcoin-node sync --data <chain-archive.json> --peer <127.0.0.1:30333> [--node-id <id>]");
    eprintln!("  ahmcoin-node rpc --data <chain-archive.json> --listen <127.0.0.1:30334>");
    eprintln!("The TCP prototype uses bounded worker threads but still has unauthenticated claimed peer IDs. Keep it on localhost or a trusted private network.");
    eprintln!("This is not a production full node, public mainnet client, or consensus implementation.");
}

fn value(args: &[String], key: &str) -> Result<String, String> {
    let index = args.iter().position(|v| v == key)
        .ok_or_else(|| format!("missing required argument {key}"))?;
    args.get(index + 1).cloned().ok_or_else(|| format!("missing value after {key}"))
}

fn serve_one(
    listener: &TcpListener,
    runtime: &mut NodeRuntime,
    archive_path: &Path,
    node_id: &str,
) -> Result<(), String> {
    let mut peer = PeerConnection::accept(listener, &Handshake::local(node_id))
        .map_err(|e| format!("peer handshake failed: {e:?}"))?;
    let message = peer.receive()
        .map_err(|e| format!("peer message receive failed: {e:?}"))?;
    let changes_chain = matches!(&message, P2pMessage::BlockBatch { .. });

    // Stage runtime changes. A failed message or failed archive write leaves the
    // live in-memory runtime untouched.
    let mut staged = runtime.clone();
    let response = staged.handle_message(message)
        .map_err(|e| format!("peer message rejected: {e:?}"))?;
    if changes_chain {
        staged.chain().save_to_path(archive_path)
            .map_err(|e| format!("cannot persist updated chain archive: {e:?}"))?;
    }
    *runtime = staged;

    if let Some(response) = response {
        peer.send(&response)
            .map_err(|e| format!("cannot send peer response: {e:?}"))?;
    }
    eprintln!("Handled one message from {}", peer.remote.node_id);
    Ok(())
}

fn serve_peer(
    mut peer: PeerConnection,
    runtime: Arc<Mutex<NodeRuntime>>,
    archive_path: PathBuf,
) -> Result<(), String> {
    let message = peer.receive()
        .map_err(|e| format!("peer message receive failed: {e:?}"))?;
    let changes_chain = matches!(&message, P2pMessage::BlockBatch { .. });
    let response = {
        let mut live = runtime.lock().map_err(|_| "node runtime lock poisoned".to_string())?;
        let mut staged = live.clone();
        let response = staged.handle_message(message)
            .map_err(|e| format!("peer message rejected: {e:?}"))?;
        if changes_chain {
            staged.chain().save_to_path(&archive_path)
                .map_err(|e| format!("cannot persist updated chain archive: {e:?}"))?;
        }
        *live = staged;
        response
    };
    if let Some(response) = response {
        peer.send(&response)
            .map_err(|e| format!("cannot send peer response: {e:?}"))?;
    }
    eprintln!("Handled one message from {}", peer.remote.node_id);
    Ok(())
}

fn serve(
    listener: TcpListener,
    runtime: NodeRuntime,
    archive_path: &Path,
    node_id: &str,
    max_peers: usize,
    allowlist: Option<HashSet<String>>,
) -> Result<(), String> {
    let manager = Arc::new(Mutex::new(
        PeerManager::new(node_id, max_peers, allowlist)
            .map_err(|e| format!("invalid peer manager configuration: {e:?}"))?
    ));
    let runtime = Arc::new(Mutex::new(runtime));
    eprintln!("AHMCOIN experimental node listening on {}", listener.local_addr().map_err(|e| e.to_string())?);
    eprintln!("Chain ID: {}", ahmcoin_core::signed_transaction::CHAIN_ID);
    eprintln!("Node ID: {node_id}");
    eprintln!("Bounded TCP workers (handshake + message); maximum concurrent connections: {max_peers}; one message per connection.");
    eprintln!("Peer IDs are unauthenticated claims. No TLS/Noise, peer discovery, or consensus.");

    // Count pending handshakes and established peers together. This prevents
    // slow handshakes from blocking accept() and prevents unbounded thread growth.
    let active_connections = Arc::new(AtomicUsize::new(0));

    loop {
        let (stream, address) = match listener.accept() {
            Ok(connection) => connection,
            Err(error) => {
                eprintln!("TCP accept failed: {error}");
                continue;
            }
        };

        let Some(connection_slot) = ConnectionSlotGuard::try_acquire(
            Arc::clone(&active_connections),
            max_peers,
        ) else {
            eprintln!("Rejected connection from {address}: connection worker limit reached");
            drop(stream);
            continue;
        };

        let worker_runtime = Arc::clone(&runtime);
        let worker_manager = Arc::clone(&manager);
        let worker_archive = archive_path.to_path_buf();
        let worker_node_id = node_id.to_owned();
        let spawned = thread::Builder::new()
            .name(format!("ahm-conn-{}", address.port()))
            .spawn(move || {
                // The guard releases the slot on normal return and during panic unwinding.
                let _connection_slot = connection_slot;
                let result = (|| -> Result<(), String> {
                    let peer = PeerConnection::from_stream(
                        stream,
                        &Handshake::local(worker_node_id),
                    ).map_err(|error| format!("peer handshake failed: {error:?}"))?;
                    let peer_id = peer.remote.node_id.clone();
                    worker_manager.lock()
                        .map_err(|_| "peer manager lock poisoned".to_string())?
                        .register(&peer.remote, address)
                        .map_err(|error| format!("peer {peer_id} rejected: {error:?}"))?;
                    let outcome = serve_peer(peer, worker_runtime, worker_archive);
                    if let Ok(mut peers) = worker_manager.lock() {
                        peers.unregister(&peer_id);
                    }
                    outcome
                })();
                if let Err(error) = result {
                    eprintln!("Connection from {address} closed: {error}");
                }
            });
        if let Err(error) = spawned {
            // The rejected closure is dropped by Builder::spawn, releasing its guard.
            eprintln!("Could not start connection worker for {address}: {error}");
        }
    }
}


fn sync_from_peer(
    runtime: &mut NodeRuntime,
    peer_address: SocketAddr,
    node_id: &str,
    archive_path: &Path,
) -> Result<usize, String> {
    const PAGE_SIZE: u32 = 128;
    const MAX_PAGES_PER_RUN: usize = 10_000;
    let mut total = 0usize;

    for _ in 0..MAX_PAGES_PER_RUN {
        let start_height = runtime.chain().height().checked_add(1)
            .ok_or_else(|| "local chain height overflow".to_string())?;
        let mut peer = PeerConnection::connect(peer_address, &Handshake::local(node_id))
            .map_err(|e| format!("trusted peer connection failed: {e:?}"))?;
        peer.send(&P2pMessage::RequestBlocks { start_height, max_count: PAGE_SIZE })
            .map_err(|e| format!("cannot request blocks: {e:?}"))?;
        let response = peer.receive()
            .map_err(|e| format!("cannot receive block page: {e:?}"))?;
        let blocks = match response {
            P2pMessage::BlockBatch { blocks } => blocks,
            other => return Err(format!("unexpected sync response: {other:?}")),
        };
        if blocks.is_empty() {
            return Ok(total);
        }
        if blocks.len() > PAGE_SIZE as usize {
            return Err("peer returned an oversized block page".into());
        }
        let count = blocks.len();
        runtime.handle_message(P2pMessage::BlockBatch { blocks })
            .map_err(|e| format!("received block page failed local validation: {e:?}"))?;
        runtime.chain().save_to_path(archive_path)
            .map_err(|e| format!("cannot persist synchronized chain: {e:?}"))?;
        total = total.checked_add(count).ok_or_else(|| "sync block count overflow".to_string())?;
        if count < PAGE_SIZE as usize {
            return Ok(total);
        }
    }
    Err("sync stopped at the per-run page safety limit; run it again to continue".into())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        usage();
        return Err("missing command".into());
    };

    match command {
        "init" => {
            let data = value(&args, "--data")?;
            if Path::new(&data).exists() {
                return Err(format!("refusing to overwrite existing state file: {data}"));
            }
            let fee = if args.iter().any(|v| v == "--producer-fee-percent") {
                value(&args, "--producer-fee-percent")?.parse::<u8>()
                    .map_err(|_| "producer fee must be an integer from 0 to 100".to_string())?
            } else { 70 };
            let ledger = Ledger::new(fee).map_err(|e| format!("invalid ledger config: {e:?}"))?;
            ledger.save_to_path(&data).map_err(|e| format!("cannot save state: {e:?}"))?;
            println!("Initialized empty local ledger at {data}");
            println!("Chain ID: {}", ahmcoin_core::signed_transaction::CHAIN_ID);
            println!("Producer fee share: {fee}%");
            println!("No coins were minted; no genesis allocation was created.");
        }
        "verify" => {
            let data = value(&args, "--data")?;
            let ledger = Ledger::load_from_path(&data)
                .map_err(|e| format!("snapshot verification failed: {e:?}"))?;
            println!("Snapshot valid.");
            println!("Accounts: {}", ledger.account_count());
            println!("Treasury: {} AHM base units", ledger.treasury_balance());
        }
        "status" => {
            let data = value(&args, "--data")?;
            let ledger = Ledger::load_from_path(&data)
                .map_err(|e| format!("cannot load state: {e:?}"))?;
            println!("AHMCOIN local ledger status");
            println!("Chain ID: {}", ahmcoin_core::signed_transaction::CHAIN_ID);
            println!("Accounts: {}", ledger.account_count());
            println!("Treasury: {} AHM base units", ledger.treasury_balance());
            println!("Producer fee share: {}%", ledger.producer_fee_percent());
        }
        "apply" => {
            let data = value(&args, "--data")?;
            let tx_path = value(&args, "--tx")?;
            let producer = value(&args, "--producer")?;
            let raw = fs::read(&tx_path).map_err(|e| format!("cannot read transaction: {e}"))?;
            let tx: SignedTransaction = serde_json::from_slice(&raw)
                .map_err(|e| format!("invalid transaction JSON: {e}"))?;
            let mut ledger = Ledger::load_from_path(&data)
                .map_err(|e| format!("cannot load state: {e:?}"))?;
            let split = ledger.apply_signed_transaction(&tx, &producer)
                .map_err(|e| format!("transaction rejected: {e:?}"))?;
            ledger.save_to_path(&data).map_err(|e| format!("cannot persist state: {e:?}"))?;
            println!("Transaction accepted and persisted: {}", tx.txid);
            println!("Producer fee: {} AHM base units", split.producer);
            println!("Treasury fee: {} AHM base units", split.treasury);
        }
        "init-chain" => {
            let data = value(&args, "--data")?;
            if Path::new(&data).exists() {
                return Err(format!("refusing to overwrite existing chain archive: {data}"));
            }
            let ledger = Ledger::new(70).map_err(|e| format!("invalid ledger config: {e:?}"))?;
            let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0)
                .map_err(|e| format!("cannot initialize chain: {e:?}"))?;
            chain.save_to_path(&data)
                .map_err(|e| format!("cannot save chain archive: {e:?}"))?;
            println!("Initialized empty local chain archive at {data}");
            println!("Chain ID: {}", ahmcoin_core::signed_transaction::CHAIN_ID);
            println!("Height: 0; no genesis balances or coins were created.");
        }
        "serve" => {
            let data = value(&args, "--data")?;
            let listen = value(&args, "--listen")?.parse::<SocketAddr>()
                .map_err(|e| format!("invalid listen address: {e}"))?;
            let node_id = if args.iter().any(|v| v == "--node-id") {
                value(&args, "--node-id")?
            } else {
                "ahmcoin-local-node".to_owned()
            };
            let max_peers = if args.iter().any(|v| v == "--max-peers") {
                value(&args, "--max-peers")?.parse::<usize>()
                    .map_err(|_| "--max-peers must be an integer from 1 to 1024".to_string())?
            } else { 16 };
            let allowed_ids = args.windows(2)
                .filter(|pair| pair[0] == "--allow-peer")
                .map(|pair| pair[1].clone())
                .collect::<HashSet<_>>();
            let allowlist = if allowed_ids.is_empty() { None } else { Some(allowed_ids) };
            let chain = ChainState::load_from_path(&data)
                .map_err(|e| format!("cannot load chain archive: {e:?}"))?;
            require_loopback_listener(listen, "P2P TCP service")?;
            let listener = TcpListener::bind(listen)
                .map_err(|e| format!("cannot bind TCP listener: {e}"))?;
            let mempool_path = PathBuf::from(format!("{data}.mempool.json"));
            let runtime = NodeRuntime::open_persistent(chain, MempoolConfig::default(), &mempool_path)
                .map_err(|e| format!("cannot restore persistent mempool: {e:?}"))?;
            eprintln!("Persistent mempool snapshot: {}", mempool_path.display());
            serve(listener, runtime, Path::new(&data), &node_id, max_peers, allowlist)?;
        }
        "sync" => {
            let data = value(&args, "--data")?;
            let peer_address = value(&args, "--peer")?.parse::<SocketAddr>()
                .map_err(|e| format!("invalid peer address: {e}"))?;
            let node_id = if args.iter().any(|v| v == "--node-id") {
                value(&args, "--node-id")?
            } else {
                "ahmcoin-sync-client".to_owned()
            };
            let chain = ChainState::load_from_path(&data)
                .map_err(|e| format!("cannot load local chain archive: {e:?}"))?;
            let mempool_path = PathBuf::from(format!("{data}.mempool.json"));
            let mut runtime = NodeRuntime::open_persistent(chain, MempoolConfig::default(), &mempool_path)
                .map_err(|e| format!("cannot restore local mempool: {e:?}"))?;
            let before = runtime.chain().height();
            let downloaded = sync_from_peer(&mut runtime, peer_address, &node_id, Path::new(&data))?;
            println!("Trusted-peer sync completed.");
            println!("Starting height: {before}");
            println!("Current height: {}", runtime.chain().height());
            println!("Blocks downloaded: {downloaded}");
            println!("Peer identity is not cryptographically authenticated; use only a trusted peer.");
        }
        "rpc" => {
            let data = value(&args, "--data")?;
            let listen = value(&args, "--listen")?.parse::<SocketAddr>()
                .map_err(|e| format!("invalid RPC listen address: {e}"))?;
            require_loopback_listener(listen, "read-only JSON-RPC")?;
            let chain = ChainState::load_from_path(&data)
                .map_err(|e| format!("cannot load chain archive: {e:?}"))?;
            let mempool_path = PathBuf::from(format!("{data}.mempool.json"));
            let runtime = NodeRuntime::open_persistent(chain, MempoolConfig::default(), &mempool_path)
                .map_err(|e| format!("cannot restore persistent mempool: {e:?}"))?;
            let listener = TcpListener::bind(listen)
                .map_err(|e| format!("cannot bind RPC listener: {e}"))?;
            rpc::serve(listener, runtime)?;
        }
        "ping" => {
            let peer_address = value(&args, "--peer")?.parse::<SocketAddr>()
                .map_err(|e| format!("invalid peer address: {e}"))?;
            let node_id = if args.iter().any(|v| v == "--node-id") {
                value(&args, "--node-id")?
            } else {
                "ahmcoin-ping-client".to_owned()
            };
            let mut peer = PeerConnection::connect(peer_address, &Handshake::local(node_id))
                .map_err(|e| format!("peer connection failed: {e:?}"))?;
            peer.send(&P2pMessage::Ping { nonce: 1 })
                .map_err(|e| format!("cannot send ping: {e:?}"))?;
            match peer.receive().map_err(|e| format!("cannot receive pong: {e:?}"))? {
                P2pMessage::Pong { nonce: 1 } => println!("Peer handshake and ping/pong succeeded: {}", peer.remote.node_id),
                other => return Err(format!("unexpected peer response: {other:?}")),
            }
        }
        _ => {
            usage();
            return Err(format!("unknown command: {command}"));
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn connection_slot_guard_enforces_limit_and_releases_on_drop() {
        let counter = Arc::new(AtomicUsize::new(0));
        let first = ConnectionSlotGuard::try_acquire(Arc::clone(&counter), 1).unwrap();
        assert_eq!(counter.load(Ordering::Acquire), 1);
        assert!(ConnectionSlotGuard::try_acquire(Arc::clone(&counter), 1).is_none());
        drop(first);
        assert_eq!(counter.load(Ordering::Acquire), 0);
        assert!(ConnectionSlotGuard::try_acquire(Arc::clone(&counter), 1).is_some());
    }

    #[test]
    fn connection_slot_guard_releases_during_worker_panic() {
        let counter = Arc::new(AtomicUsize::new(0));
        let slot = ConnectionSlotGuard::try_acquire(Arc::clone(&counter), 1).unwrap();
        let worker = thread::spawn(move || {
            let _slot = slot;
            panic!("simulated worker panic");
        });
        assert!(worker.join().is_err());
        assert_eq!(counter.load(Ordering::Acquire), 0);
    }

    #[test]
    fn network_services_reject_non_loopback_bind_addresses() {
        let local: SocketAddr = "127.0.0.1:30333".parse().unwrap();
        let local_v6: SocketAddr = "[::1]:30333".parse().unwrap();
        let remote: SocketAddr = "192.168.1.10:30333".parse().unwrap();
        assert!(require_loopback_listener(local, "P2P").is_ok());
        assert!(require_loopback_listener(local_v6, "RPC").is_ok());
        assert!(require_loopback_listener(remote, "P2P").is_err());
    }

    #[test]
    fn serve_one_handles_tcp_ping_and_pong() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let ledger = Ledger::new(70).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        let mut runtime = NodeRuntime::new(chain, MempoolConfig::default());
        let archive = std::env::temp_dir().join(format!("ahmcoin-serve-one-{}.json", std::process::id()));
        let _ = fs::remove_file(&archive);
        let server_archive = archive.clone();

        let server = thread::spawn(move || {
            serve_one(&listener, &mut runtime, &server_archive, "server-node").unwrap();
            runtime
        });
        let mut client = PeerConnection::connect(address, &Handshake::local("client-node")).unwrap();
        client.send(&P2pMessage::Ping { nonce: 1 }).unwrap();
        assert_eq!(client.receive().unwrap(), P2pMessage::Pong { nonce: 1 });
        let runtime = server.join().unwrap();
        assert_eq!(runtime.chain().height(), 0);
        let _ = fs::remove_file(archive);
    }


    #[test]
    fn serve_one_returns_transaction_acceptance_to_tcp_peer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let tx: SignedTransaction = serde_json::from_str(include_str!("../../tests/vectors/signed_transaction_v1.json")).unwrap();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        let mut runtime = NodeRuntime::new(chain, MempoolConfig::default());
        let archive = std::env::temp_dir().join(format!("ahmcoin-serve-tx-{}.json", std::process::id()));
        let _ = fs::remove_file(&archive);
        let server_archive = archive.clone();

        let server = thread::spawn(move || {
            serve_one(&listener, &mut runtime, &server_archive, "server-node").unwrap();
            runtime
        });
        let mut client = PeerConnection::connect(address, &Handshake::local("client-node")).unwrap();
        let txid = tx.txid.clone();
        client.send(&P2pMessage::Transaction { transaction: tx }).unwrap();
        assert_eq!(
            client.receive().unwrap(),
            P2pMessage::TransactionAccepted { txid }
        );
        let runtime = server.join().unwrap();
        assert_eq!(runtime.mempool().len(), 1);
        assert_eq!(runtime.chain().height(), 0);
        let _ = fs::remove_file(archive);
    }

    #[test]
    fn serve_one_persists_a_valid_received_block_batch() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let tx: SignedTransaction = serde_json::from_str(include_str!("../../tests/vectors/signed_transaction_v1.json")).unwrap();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        let mut runtime = NodeRuntime::new(chain, MempoolConfig::default());
        let archive = std::env::temp_dir().join(format!("ahmcoin-serve-block-{}.json", std::process::id()));
        let _ = fs::remove_file(&archive);
        let server_archive = archive.clone();

        let server = thread::spawn(move || {
            serve_one(&listener, &mut runtime, &server_archive, "server-node").unwrap();
            runtime
        });
        let mut client = PeerConnection::connect(address, &Handshake::local("client-node")).unwrap();
        client.send(&P2pMessage::BlockBatch {
            blocks: vec![Block {
                header: BlockHeader {
                    height: 1,
                    previous_hash: "00".repeat(32),
                    timestamp: 1,
                    producer: "ahm1testproducer".into(),
                },
                transactions: vec![tx],
            }],
        }).unwrap();
        drop(client);
        let runtime = server.join().unwrap();
        assert_eq!(runtime.chain().height(), 1);
        let restored = ChainState::load_from_path(&archive).unwrap();
        assert_eq!(restored.height(), 1);
        assert_eq!(restored.blocks().len(), 1);
        fs::remove_file(archive).unwrap();
    }

    #[test]
    fn init_chain_archive_can_be_reloaded() {
        let archive = std::env::temp_dir().join(format!("ahmcoin-init-chain-{}.json", std::process::id()));
        let _ = fs::remove_file(&archive);
        let ledger = Ledger::new(70).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        chain.save_to_path(&archive).unwrap();
        let restored = ChainState::load_from_path(&archive).unwrap();
        assert_eq!(restored.height(), 0);
        assert_eq!(restored.blocks().len(), 0);
        fs::remove_file(archive).unwrap();
    }
    #[test]
    fn sync_from_trusted_peer_downloads_and_validates_blocks() {
        let tx: SignedTransaction = serde_json::from_str(include_str!("../../tests/vectors/signed_transaction_v1.json")).unwrap();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let genesis = ChainState::from_genesis(ledger, &"00".repeat(32), 0).unwrap();
        let mut remote_chain = genesis.clone();
        remote_chain.apply_block(&Block {
            header: BlockHeader {
                height: 1,
                previous_hash: remote_chain.tip_hash().to_owned(),
                timestamp: 1,
                producer: "ahm1syncproducer".into(),
            },
            transactions: vec![tx],
        }).unwrap();
        let remote_runtime = NodeRuntime::new(remote_chain, MempoolConfig::default());

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let archive = std::env::temp_dir().join(format!("ahmcoin-sync-{}.json", std::process::id()));
        let _ = fs::remove_file(&archive);
        let server_archive = archive.clone();
        let server = thread::spawn(move || {
            let mut runtime = remote_runtime;
            serve_one(&listener, &mut runtime, &server_archive, "trusted-sync-peer").unwrap();
        });

        let mempool_path = std::env::temp_dir().join(format!("ahmcoin-sync-pool-{}.json", std::process::id()));
        let _ = fs::remove_file(&mempool_path);
        let mut local_runtime = NodeRuntime::open_persistent(
            genesis, MempoolConfig::default(), &mempool_path
        ).unwrap();
        let downloaded = sync_from_peer(
            &mut local_runtime, address, "sync-test-client", &archive
        ).unwrap();
        server.join().unwrap();

        assert_eq!(downloaded, 1);
        assert_eq!(local_runtime.chain().height(), 1);
        assert_eq!(ChainState::load_from_path(&archive).unwrap().height(), 1);
        let _ = fs::remove_file(archive);
        let _ = fs::remove_file(mempool_path);
    }

}
