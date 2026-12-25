//! Bounded TCP peer transport and chain-domain handshake.
//! This is a transport prototype, not a consensus or encrypted networking layer.
use crate::{Block, SignedTransaction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

pub const PROTOCOL_VERSION: u16 = 1;
pub const DEFAULT_MAX_FRAME_BYTES: usize = 1024 * 1024;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Handshake {
    pub protocol_version: u16,
    pub chain_id: String,
    pub node_id: String,
}

impl Handshake {
    pub fn local(node_id: impl Into<String>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            chain_id: crate::signed_transaction::CHAIN_ID.to_owned(),
            node_id: node_id.into(),
        }
    }

    fn validate_local(&self) -> Result<(), P2pError> {
        if self.node_id.is_empty() || self.node_id.len() > 128 {
            return Err(P2pError::InvalidPeerId);
        }
        Ok(())
    }

    fn validate_remote(&self, remote: &Self) -> Result<(), P2pError> {
        if remote.protocol_version != PROTOCOL_VERSION {
            return Err(P2pError::UnsupportedVersion);
        }
        if remote.chain_id != self.chain_id {
            return Err(P2pError::WrongChain);
        }
        if remote.node_id.is_empty() || remote.node_id.len() > 128 {
            return Err(P2pError::InvalidPeerId);
        }
        if remote.node_id == self.node_id {
            return Err(P2pError::SelfConnection);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "payload")]
pub enum P2pMessage {
    Ping { nonce: u64 },
    Pong { nonce: u64 },
    Transaction { transaction: SignedTransaction },
    TransactionAccepted { txid: String },
    TransactionRejected { txid: String, reason: String },
    RequestBlocks { start_height: u64, max_count: u32 },
    BlockBatch { blocks: Vec<Block> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum P2pError {
    Io(String),
    InvalidFrame,
    FrameTooLarge,
    UnsupportedVersion,
    WrongChain,
    InvalidPeerId,
    SelfConnection,
    InvalidPeerLimit,
    PeerNotAllowed,
    DuplicatePeer,
    PeerCapacity,
}

impl From<std::io::Error> for P2pError {
    fn from(value: std::io::Error) -> Self { Self::Io(value.to_string()) }
}

/// Write one length-prefixed JSON frame. The size limit is checked before I/O.
pub fn write_frame<W: Write>(
    writer: &mut W,
    message: &P2pMessage,
    max_frame_bytes: usize,
) -> Result<(), P2pError> {
    let payload = serde_json::to_vec(message).map_err(|_| P2pError::InvalidFrame)?;
    if payload.is_empty() { return Err(P2pError::InvalidFrame); }
    if payload.len() > max_frame_bytes || payload.len() > u32::MAX as usize {
        return Err(P2pError::FrameTooLarge);
    }
    writer.write_all(&(payload.len() as u32).to_be_bytes())?;
    writer.write_all(&payload)?;
    writer.flush()?;
    Ok(())
}

/// Read one bounded length-prefixed JSON frame. Never allocates above the limit.
pub fn read_frame<R: Read>(
    reader: &mut R,
    max_frame_bytes: usize,
) -> Result<P2pMessage, P2pError> {
    let mut header = [0u8; 4];
    reader.read_exact(&mut header)?;
    let length = u32::from_be_bytes(header) as usize;
    if length == 0 { return Err(P2pError::InvalidFrame); }
    if length > max_frame_bytes { return Err(P2pError::FrameTooLarge); }
    let mut payload = vec![0u8; length];
    reader.read_exact(&mut payload)?;
    serde_json::from_slice(&payload).map_err(|_| P2pError::InvalidFrame)
}

fn exchange_handshake(
    stream: &mut TcpStream,
    local: &Handshake,
) -> Result<Handshake, P2pError> {
    local.validate_local()?;
    stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
    stream.set_write_timeout(Some(HANDSHAKE_TIMEOUT))?;
    let payload = serde_json::to_vec(local).map_err(|_| P2pError::InvalidFrame)?;
    if payload.is_empty() || payload.len() > 4096 {
        return Err(P2pError::FrameTooLarge);
    }
    stream.write_all(&(payload.len() as u32).to_be_bytes())?;
    stream.write_all(&payload)?;
    stream.flush()?;

    let mut header = [0u8; 4];
    stream.read_exact(&mut header)?;
    let length = u32::from_be_bytes(header) as usize;
    if length == 0 || length > 4096 { return Err(P2pError::InvalidFrame); }
    let mut bytes = vec![0u8; length];
    stream.read_exact(&mut bytes)?;
    let remote: Handshake = serde_json::from_slice(&bytes).map_err(|_| P2pError::InvalidFrame)?;
    local.validate_remote(&remote)?;
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;
    Ok(remote)
}

#[derive(Debug)]
pub struct PeerConnection {
    stream: TcpStream,
    pub remote: Handshake,
}

impl PeerConnection {
    pub fn connect(address: SocketAddr, local: &Handshake) -> Result<Self, P2pError> {
        let mut stream = TcpStream::connect_timeout(&address, HANDSHAKE_TIMEOUT)?;
        let remote = exchange_handshake(&mut stream, local)?;
        Ok(Self { stream, remote })
    }

    pub fn accept(listener: &TcpListener, local: &Handshake) -> Result<Self, P2pError> {
        let (stream, _) = listener.accept()?;
        Self::from_stream(stream, local)
    }

    /// Complete the handshake on an already accepted TCP stream.
    /// Callers can run this in a bounded worker instead of blocking the accept loop.
    pub fn from_stream(mut stream: TcpStream, local: &Handshake) -> Result<Self, P2pError> {
        let remote = exchange_handshake(&mut stream, local)?;
        Ok(Self { stream, remote })
    }

    pub fn send(&mut self, message: &P2pMessage) -> Result<(), P2pError> {
        write_frame(&mut self.stream, message, DEFAULT_MAX_FRAME_BYTES)
    }

    pub fn receive(&mut self) -> Result<P2pMessage, P2pError> {
        read_frame(&mut self.stream, DEFAULT_MAX_FRAME_BYTES)
    }

    pub fn peer_addr(&self) -> Result<SocketAddr, P2pError> {
        self.stream.peer_addr().map_err(P2pError::from)
    }
}


/// In-memory registry for bounded peer admission. Node IDs are claims from the
/// unauthenticated handshake; an allowlist is an operational filter, not identity proof.
#[derive(Debug, Clone)]
pub struct PeerManager {
    local_node_id: String,
    max_peers: usize,
    allowlist: Option<HashSet<String>>,
    peers: HashMap<String, SocketAddr>,
}

impl PeerManager {
    pub fn new(
        local_node_id: impl Into<String>,
        max_peers: usize,
        allowlist: Option<HashSet<String>>,
    ) -> Result<Self, P2pError> {
        let local_node_id = local_node_id.into();
        if local_node_id.is_empty() || local_node_id.len() > 128 {
            return Err(P2pError::InvalidPeerId);
        }
        if max_peers == 0 || max_peers > 1024 {
            return Err(P2pError::InvalidPeerLimit);
        }
        if let Some(ids) = &allowlist {
            if ids.iter().any(|id| id.is_empty() || id.len() > 128 || id == &local_node_id) {
                return Err(P2pError::InvalidPeerId);
            }
        }
        Ok(Self { local_node_id, max_peers, allowlist, peers: HashMap::new() })
    }

    pub fn register(&mut self, remote: &Handshake, address: SocketAddr) -> Result<(), P2pError> {
        if remote.node_id.is_empty() || remote.node_id.len() > 128 {
            return Err(P2pError::InvalidPeerId);
        }
        if remote.node_id == self.local_node_id {
            return Err(P2pError::SelfConnection);
        }
        if self.allowlist.as_ref().is_some_and(|ids| !ids.contains(&remote.node_id)) {
            return Err(P2pError::PeerNotAllowed);
        }
        if self.peers.contains_key(&remote.node_id) {
            return Err(P2pError::DuplicatePeer);
        }
        if self.peers.len() >= self.max_peers {
            return Err(P2pError::PeerCapacity);
        }
        self.peers.insert(remote.node_id.clone(), address);
        Ok(())
    }

    pub fn unregister(&mut self, node_id: &str) -> bool {
        self.peers.remove(node_id).is_some()
    }

    pub fn contains(&self, node_id: &str) -> bool {
        self.peers.contains_key(node_id)
    }

    pub fn len(&self) -> usize { self.peers.len() }
    pub fn is_empty(&self) -> bool { self.peers.is_empty() }
    pub fn max_peers(&self) -> usize { self.max_peers }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::thread;

    #[test]
    fn peer_manager_enforces_allowlist_capacity_duplicates_and_removal() {
        let allowed = HashSet::from(["peer-a".to_owned(), "peer-b".to_owned()]);
        let mut manager = PeerManager::new("local", 1, Some(allowed)).unwrap();
        let address: SocketAddr = "127.0.0.1:30333".parse().unwrap();
        let peer_a = Handshake::local("peer-a");
        let peer_b = Handshake::local("peer-b");
        let peer_c = Handshake::local("peer-c");

        assert_eq!(manager.register(&peer_c, address), Err(P2pError::PeerNotAllowed));
        manager.register(&peer_a, address).unwrap();
        assert_eq!(manager.register(&peer_a, address), Err(P2pError::DuplicatePeer));
        assert_eq!(manager.register(&peer_b, address), Err(P2pError::PeerCapacity));
        assert!(manager.contains("peer-a"));
        assert_eq!(manager.len(), 1);
        assert!(manager.unregister("peer-a"));
        assert!(!manager.unregister("peer-a"));
        manager.register(&peer_b, address).unwrap();
        assert_eq!(manager.len(), 1);
    }

    #[test]
    fn peer_manager_rejects_invalid_limits_and_local_identity() {
        assert_eq!(
            PeerManager::new("local", 0, None).err(),
            Some(P2pError::InvalidPeerLimit)
        );
        assert_eq!(
            PeerManager::new("local", 1025, None).err(),
            Some(P2pError::InvalidPeerLimit)
        );
        let mut manager = PeerManager::new("local", 2, None).unwrap();
        let local = Handshake::local("local");
        let address: SocketAddr = "127.0.0.1:30333".parse().unwrap();
        assert_eq!(manager.register(&local, address), Err(P2pError::SelfConnection));
    }

    #[test]
    fn frame_roundtrip_preserves_message() {
        let message = P2pMessage::Ping { nonce: 42 };
        let mut bytes = Vec::new();
        write_frame(&mut bytes, &message, 1024).unwrap();
        assert_eq!(read_frame(&mut Cursor::new(bytes), 1024), Ok(message));
    }

    #[test]
    fn transaction_acknowledgements_roundtrip_over_the_wire() {
        for message in [
            P2pMessage::TransactionAccepted { txid: "abc123".into() },
            P2pMessage::TransactionRejected {
                txid: "def456".into(),
                reason: "invalid_signature".into(),
            },
        ] {
            let mut bytes = Vec::new();
            write_frame(&mut bytes, &message, 1024).unwrap();
            assert_eq!(read_frame(&mut Cursor::new(bytes), 1024), Ok(message));
        }
    }

    #[test]
    fn rejects_zero_length_and_oversized_frames_before_allocation() {
        assert_eq!(read_frame(&mut Cursor::new(vec![0, 0, 0, 0]), 1024), Err(P2pError::InvalidFrame));
        assert_eq!(read_frame(&mut Cursor::new(vec![0, 0, 4, 1]), 1024), Err(P2pError::FrameTooLarge));
    }

    #[test]
    fn rejects_malformed_json_frame() {
        let bytes = [0, 0, 0, 1, b'!'];
        assert_eq!(read_frame(&mut Cursor::new(bytes), 1024), Err(P2pError::InvalidFrame));
    }

    #[test]
    fn rejects_invalid_local_peer_id() {
        let local = Handshake {
            protocol_version: PROTOCOL_VERSION,
            chain_id: crate::signed_transaction::CHAIN_ID.to_owned(),
            node_id: String::new(),
        };
        assert_eq!(local.validate_local(), Err(P2pError::InvalidPeerId));
    }

    #[test]
    fn rejects_wrong_chain_version_and_self_connection() {
        let local = Handshake::local("node-a");
        let mut remote = Handshake::local("node-b");
        remote.chain_id = "another-chain".into();
        assert_eq!(local.validate_remote(&remote), Err(P2pError::WrongChain));
        remote.chain_id = local.chain_id.clone();
        remote.protocol_version += 1;
        assert_eq!(local.validate_remote(&remote), Err(P2pError::UnsupportedVersion));
        remote.protocol_version = PROTOCOL_VERSION;
        remote.node_id = local.node_id.clone();
        assert_eq!(local.validate_remote(&remote), Err(P2pError::SelfConnection));
    }

    #[test]
    fn tcp_peers_complete_handshake_and_exchange_ping() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server_handshake = Handshake::local("server-node");
        let client_handshake = Handshake::local("client-node");
        let server = thread::spawn(move || {
            let mut peer = PeerConnection::accept(&listener, &server_handshake).unwrap();
            assert_eq!(peer.remote.node_id, "client-node");
            assert_eq!(peer.receive().unwrap(), P2pMessage::Ping { nonce: 7 });
            peer.send(&P2pMessage::Pong { nonce: 7 }).unwrap();
        });
        let mut client = PeerConnection::connect(address, &client_handshake).unwrap();
        assert_eq!(client.remote.node_id, "server-node");
        client.send(&P2pMessage::Ping { nonce: 7 }).unwrap();
        assert_eq!(client.receive().unwrap(), P2pMessage::Pong { nonce: 7 });
        server.join().unwrap();
    }
}
