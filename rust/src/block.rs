//! Deterministic local block execution prototype.
//! This is not a network consensus or proof-of-work implementation.
use crate::{Ledger, StateError, SignedTransaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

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

#[derive(Serialize)]
struct HashableBlock<'a> {
    header: &'a BlockHeader,
    transactions: &'a [SignedTransaction],
}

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
}

impl ChainState {
    pub fn from_genesis(ledger: Ledger, genesis_hash: &str, genesis_timestamp: u64) -> Result<Self, BlockError> {
        if !is_hash(genesis_hash) { return Err(BlockError::InvalidGenesisHash); }
        Ok(Self {
            ledger,
            height: 0,
            tip_hash: genesis_hash.to_owned(),
            last_timestamp: genesis_timestamp,
        })
    }

    pub fn ledger(&self) -> &Ledger { &self.ledger }
    pub fn height(&self) -> u64 { self.height }
    pub fn tip_hash(&self) -> &str { &self.tip_hash }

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
        Ok(hash)
    }
}

pub fn block_hash(block: &Block) -> Result<String, BlockError> {
    let canonical = HashableBlock { header: &block.header, transactions: &block.transactions };
    let bytes = serde_json::to_vec(&canonical).map_err(|_| BlockError::InvalidBlockHash)?;
    let digest = Sha256::digest(bytes);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn is_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn valid_address(value: &str) -> bool { value.starts_with("ahm1") && value.len() > 4 }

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
