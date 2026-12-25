//! Deterministic local block execution prototype.
//! This is not a network consensus or proof-of-work implementation.
use crate::{Ledger, StateError, SignedTransaction};
use crate::signed_transaction::canonical_txid_body;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockHeader {
    pub height: u64,
    pub previous_hash: String,
    pub timestamp: u64,
    pub producer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<SignedTransaction>,
}

const BLOCK_HASH_DOMAIN_V1: &[u8] = b"AHMCOIN_BLOCK_V1\0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockError {
    InvalidGenesisHash,
    WrongHeight,
    WrongParent,
    InvalidTimestamp,
    EmptyBlock,
    InvalidBlockHash,
    State(StateError),
}

impl From<StateError> for BlockError {
    fn from(value: StateError) -> Self { Self::State(value) }
}

/// Local execution state. The caller supplies an explicit trusted genesis hash.
/// No mining, peer agreement, fork choice, or consensus is implied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainState {
    ledger: Ledger,
    height: u64,
    tip_hash: String,
    last_timestamp: u64,
    genesis_ledger: Ledger,
    genesis_hash: String,
    genesis_timestamp: u64,
    blocks: Vec<Block>,
}

impl ChainState {
    pub fn from_genesis(ledger: Ledger, genesis_hash: &str, genesis_timestamp: u64) -> Result<Self, BlockError> {
        if !is_hash(genesis_hash) { return Err(BlockError::InvalidGenesisHash); }
        Ok(Self {
            ledger: ledger.clone(),
            height: 0,
            tip_hash: genesis_hash.to_owned(),
            last_timestamp: genesis_timestamp,
            genesis_ledger: ledger,
            genesis_hash: genesis_hash.to_owned(),
            genesis_timestamp,
            blocks: Vec::new(),
        })
    }

    pub fn ledger(&self) -> &Ledger { &self.ledger }
    pub fn height(&self) -> u64 { self.height }
    pub fn tip_hash(&self) -> &str { &self.tip_hash }
    pub fn blocks(&self) -> &[Block] { &self.blocks }

    /// Save genesis data and the complete ordered block history.
    /// Loading always replays every block instead of trusting a stored ledger.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> Result<(), BlockStoreError> {
        let payload = ChainArchivePayload {
            format_version: CHAIN_ARCHIVE_VERSION,
            chain_id: crate::signed_transaction::CHAIN_ID.to_owned(),
            genesis_ledger: self.genesis_ledger.clone(),
            genesis_hash: self.genesis_hash.clone(),
            genesis_timestamp: self.genesis_timestamp,
            blocks: self.blocks.clone(),
            height: self.height,
            tip_hash: self.tip_hash.clone(),
            last_timestamp: self.last_timestamp,
        };
        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|_| BlockStoreError::Serialization)?;
        let checksum = sha256_hex(&payload_bytes);
        let archive = ChainArchiveFile {
            payload,
            checksum,
        };
        let bytes = serde_json::to_vec_pretty(&archive)
            .map_err(|_| BlockStoreError::Serialization)?;
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| BlockStoreError::Io(e.to_string()))?;
            }
        }
        let mut temp = path.as_os_str().to_os_string();
        temp.push(format!(".tmp-{}", std::process::id()));
        let temp_path = std::path::PathBuf::from(temp);
        let result = (|| {
            let mut file = OpenOptions::new().write(true).create(true).truncate(true).open(&temp_path)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::rename(&temp_path, path)?;
            Ok::<(), std::io::Error>(())
        })();
        if let Err(error) = result {
            let _ = fs::remove_file(&temp_path);
            return Err(BlockStoreError::Io(error.to_string()));
        }
        Ok(())
    }

    /// Load an archive, verify its checksum, then reconstruct state by replaying
    /// every block from the archived genesis ledger.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, BlockStoreError> {
        let mut file = File::open(path.as_ref()).map_err(|e| BlockStoreError::Io(e.to_string()))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|e| BlockStoreError::Io(e.to_string()))?;
        let archive: ChainArchiveFile = serde_json::from_slice(&bytes)
            .map_err(|_| BlockStoreError::CorruptArchive)?;
        if archive.payload.format_version != CHAIN_ARCHIVE_VERSION {
            return Err(BlockStoreError::UnsupportedVersion);
        }
        if archive.payload.chain_id != crate::signed_transaction::CHAIN_ID {
            return Err(BlockStoreError::WrongChain);
        }
        let payload_bytes = serde_json::to_vec(&archive.payload)
            .map_err(|_| BlockStoreError::CorruptArchive)?;
        if sha256_hex(&payload_bytes) != archive.checksum {
            return Err(BlockStoreError::CorruptArchive);
        }
        let mut chain = ChainState::from_genesis(
            archive.payload.genesis_ledger,
            &archive.payload.genesis_hash,
            archive.payload.genesis_timestamp,
        ).map_err(BlockStoreError::InvalidBlock)?;
        for block in &archive.payload.blocks {
            chain.apply_block(block).map_err(BlockStoreError::InvalidBlock)?;
        }
        if chain.height != archive.payload.height
            || chain.tip_hash != archive.payload.tip_hash
            || chain.last_timestamp != archive.payload.last_timestamp
        {
            return Err(BlockStoreError::ReplayMismatch);
        }
        Ok(chain)
    }

    pub fn apply_block(&mut self, block: &Block) -> Result<String, BlockError> {
        if block.header.height != self.height.checked_add(1).ok_or(BlockError::WrongHeight)? {
            return Err(BlockError::WrongHeight);
        }
        if block.header.previous_hash != self.tip_hash { return Err(BlockError::WrongParent); }
        if block.header.timestamp <= self.last_timestamp { return Err(BlockError::InvalidTimestamp); }
        if block.transactions.is_empty() { return Err(BlockError::EmptyBlock); }
        if !valid_address(&block.header.producer) { return Err(BlockError::State(StateError::InvalidAddress)); }

        // All state changes are staged. A failed transaction leaves both the
        // ledger and chain tip unchanged.
        let mut next_ledger = self.ledger.clone();
        next_ledger.apply_signed_batch(&block.transactions, &block.header.producer)?;
        let hash = block_hash(block)?;
        if !is_hash(&hash) { return Err(BlockError::InvalidBlockHash); }
        self.ledger = next_ledger;
        self.height = block.header.height;
        self.tip_hash = hash.clone();
        self.last_timestamp = block.header.timestamp;
        self.blocks.push(block.clone());
        Ok(hash)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockStoreError {
    Io(String),
    Serialization,
    CorruptArchive,
    UnsupportedVersion,
    WrongChain,
    InvalidBlock(BlockError),
    ReplayMismatch,
}

const CHAIN_ARCHIVE_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChainArchivePayload {
    format_version: u32,
    chain_id: String,
    genesis_ledger: Ledger,
    genesis_hash: String,
    genesis_timestamp: u64,
    blocks: Vec<Block>,
    height: u64,
    tip_hash: String,
    last_timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChainArchiveFile {
    payload: ChainArchivePayload,
    checksum: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Encode a block using the versioned AHMCOIN_BLOCK_V1 byte format.
/// Integer fields are big-endian; variable fields are length-prefixed.
pub fn canonical_block_bytes(block: &Block) -> Result<Vec<u8>, BlockError> {
    if !valid_address(&block.header.producer) {
        return Err(BlockError::State(StateError::InvalidAddress));
    }
    let previous_hash = decode_hash(&block.header.previous_hash)
        .ok_or(BlockError::InvalidBlockHash)?;
    let producer = block.header.producer.as_bytes();
    let producer_len = u16::try_from(producer.len()).map_err(|_| BlockError::InvalidBlockHash)?;
    let tx_count = u32::try_from(block.transactions.len()).map_err(|_| BlockError::InvalidBlockHash)?;

    let mut bytes = Vec::new();
    bytes.extend_from_slice(BLOCK_HASH_DOMAIN_V1);
    bytes.extend_from_slice(&block.header.height.to_be_bytes());
    bytes.extend_from_slice(&block.header.timestamp.to_be_bytes());
    bytes.extend_from_slice(&previous_hash);
    bytes.extend_from_slice(&producer_len.to_be_bytes());
    bytes.extend_from_slice(producer);
    bytes.extend_from_slice(&tx_count.to_be_bytes());

    for transaction in &block.transactions {
        let encoded = canonical_txid_body(transaction)
            .map_err(|_| BlockError::InvalidBlockHash)?;
        let encoded_len = u32::try_from(encoded.len()).map_err(|_| BlockError::InvalidBlockHash)?;
        bytes.extend_from_slice(&encoded_len.to_be_bytes());
        bytes.extend_from_slice(&encoded);
    }
    Ok(bytes)
}

pub fn block_hash(block: &Block) -> Result<String, BlockError> {
    let digest = Sha256::digest(canonical_block_bytes(block)?);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn decode_hash(value: &str) -> Option<[u8; 32]> {
    if !is_hash(value) { return None; }
    let mut result = [0u8; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let high = (pair[0] as char).to_digit(16)? as u8;
        let low = (pair[1] as char).to_digit(16)? as u8;
        result[index] = (high << 4) | low;
    }
    Some(result)
}

fn is_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn valid_address(value: &str) -> bool {
    value.starts_with("ahm1") && value.len() > 4 && value.len() <= 128 && value.is_ascii()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signed_transaction::SignedTransaction;

    fn fixture() -> SignedTransaction {
        serde_json::from_str(include_str!("../../tests/vectors/signed_transaction_v1.json")).unwrap()
    }
    fn setup() -> (ChainState, SignedTransaction, String) {
        let tx = fixture();
        let sender = tx.payload.sender.clone();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 100).unwrap();
        (chain, tx, sender)
    }
    fn block(tx: SignedTransaction, parent: String, height: u64, timestamp: u64) -> Block {
        Block {
            header: BlockHeader { height, previous_hash: parent, timestamp, producer: "ahm1producer".into() },
            transactions: vec![tx],
        }
    }

    #[test]
    fn versioned_block_hash_matches_stable_golden_vector() {
        let tx = fixture();
        let b = block(tx, "00".repeat(32), 1, 101);
        assert_eq!(
            block_hash(&b).unwrap(),
            "65ff1051e308e7900f0a145a5fb657bd8627f169483e21d813eeb72d012e30d4"
        );
        assert_eq!(canonical_block_bytes(&b).unwrap().len(), 475);
    }

    #[test]
    fn block_hash_commits_to_header_and_transaction_content() {
        let tx = fixture();
        let original = block(tx.clone(), "00".repeat(32), 1, 101);
        let mut changed = original.clone();
        changed.header.timestamp += 1;
        assert_ne!(block_hash(&original).unwrap(), block_hash(&changed).unwrap());
        changed = original.clone();
        changed.transactions[0].payload.amount += 1;
        assert_ne!(block_hash(&original).unwrap(), block_hash(&changed).unwrap());
    }

    #[test]
    fn rejects_noncanonical_parent_hash_and_invalid_producer() {
        let tx = fixture();
        let mut b = block(tx.clone(), "AA".repeat(32), 1, 101);
        assert_eq!(block_hash(&b), Err(BlockError::InvalidBlockHash));
        b = block(tx, "00".repeat(32), 1, 101);
        b.header.producer = "ahm1bad\\nproducer".into();
        assert_eq!(block_hash(&b), Err(BlockError::State(StateError::InvalidAddress)));
    }

    #[test]
    fn valid_block_executes_signed_transaction_and_advances_tip() {
        let (mut chain, tx, sender) = setup();
        let before = chain.ledger().account(&sender).balance;
        let b = block(tx.clone(), chain.tip_hash().into(), 1, 101);
        let expected = block_hash(&b).unwrap();
        assert_eq!(chain.apply_block(&b), Ok(expected.clone()));
        assert_eq!(chain.height(), 1);
        assert_eq!(chain.tip_hash(), expected);
        assert_eq!(chain.ledger().account(&sender).balance, before - tx.payload.amount - tx.payload.fee);
    }

    #[test]
    fn wrong_parent_does_not_change_chain_or_ledger() {
        let (mut chain, tx, _) = setup();
        let before = chain.clone();
        let b = block(tx, "11".repeat(32), 1, 101);
        assert_eq!(chain.apply_block(&b), Err(BlockError::WrongParent));
        assert_eq!(chain, before);
    }

    #[test]
    fn invalid_transaction_keeps_entire_block_atomic() {
        let (mut chain, mut tx, _) = setup();
        tx.payload.amount += 1;
        let before = chain.clone();
        let b = block(tx, chain.tip_hash().into(), 1, 101);
        assert!(chain.apply_block(&b).is_err());
        assert_eq!(chain, before);
    }

    #[test]
    fn archive_roundtrip_replays_complete_block_history() {
        let (mut chain, tx, sender) = setup();
        let first = block(tx, chain.tip_hash().into(), 1, 101);
        chain.apply_block(&first).unwrap();
        let expected = chain.clone();
        let path = std::env::temp_dir().join(format!(
            "ahmcoin-chain-archive-{}-{}.json",
            std::process::id(),
            expected.height()
        ));
        let _ = std::fs::remove_file(&path);
        chain.save_to_path(&path).unwrap();
        let restored = ChainState::load_from_path(&path).unwrap();
        assert_eq!(restored, expected);
        assert_eq!(restored.blocks().len(), 1);
        assert_eq!(restored.ledger().account(&sender), expected.ledger().account(&sender));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn archive_rejects_tampering() {
        let (mut chain, tx, _) = setup();
        chain.apply_block(&block(tx, chain.tip_hash().into(), 1, 101)).unwrap();
        let path = std::env::temp_dir().join(format!("ahmcoin-chain-tamper-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        chain.save_to_path(&path).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        value["payload"]["blocks"][0]["header"]["timestamp"] = serde_json::json!(999);
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(ChainState::load_from_path(&path), Err(BlockStoreError::CorruptArchive));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_wrong_height_timestamp_and_empty_block() {
        let (mut chain, tx, _) = setup();
        let wrong_height = block(tx.clone(), chain.tip_hash().into(), 2, 101);
        assert_eq!(chain.apply_block(&wrong_height), Err(BlockError::WrongHeight));
        let old_time = block(tx.clone(), chain.tip_hash().into(), 1, 100);
        assert_eq!(chain.apply_block(&old_time), Err(BlockError::InvalidTimestamp));
        let empty = Block { header: BlockHeader { height: 1, previous_hash: chain.tip_hash().into(), timestamp: 101, producer: "ahm1producer".into() }, transactions: vec![] };
        assert_eq!(chain.apply_block(&empty), Err(BlockError::EmptyBlock));
    }
}
