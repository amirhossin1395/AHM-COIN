//! Small integration layer joining local chain execution, the mempool, and P2P messages.
//! It deliberately does not open sockets or claim to implement network consensus.
use crate::{
    Block, BlockError, ChainState, Mempool, MempoolConfig, MempoolError,
    P2pMessage, SignedTransaction, MempoolStoreError,
};
use std::path::{Path, PathBuf};

pub const MAX_BLOCKS_PER_BATCH: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    Mempool(MempoolError),
    Block(BlockError),
    BatchTooLarge,
    Store(MempoolStoreError),
}

impl From<MempoolError> for RuntimeError {
    fn from(value: MempoolError) -> Self { Self::Mempool(value) }
}
impl From<BlockError> for RuntimeError {
    fn from(value: BlockError) -> Self { Self::Block(value) }
}
impl From<MempoolStoreError> for RuntimeError {
    fn from(value: MempoolStoreError) -> Self { Self::Store(value) }
}

/// In-process coordinator. Network I/O is performed by PeerConnection separately;
/// this type handles messages only after framing and JSON decoding have succeeded.
#[derive(Debug, Clone)]
pub struct NodeRuntime {
    chain: ChainState,
    mempool: Mempool,
    mempool_path: Option<PathBuf>,
}

impl NodeRuntime {
    pub fn new(chain: ChainState, mempool_config: MempoolConfig) -> Self {
        Self { chain, mempool: Mempool::new(mempool_config), mempool_path: None }
    }

    /// Open a node runtime and restore its mempool from a validated snapshot.
    /// A missing snapshot starts with an empty pool; any other load error is fatal.
    pub fn open_persistent(
        chain: ChainState,
        mempool_config: MempoolConfig,
        path: impl AsRef<Path>,
    ) -> Result<Self, RuntimeError> {
        let path = path.as_ref().to_path_buf();
        let mempool = match std::fs::metadata(&path) {
            Ok(_) => crate::load_mempool(&path, chain.ledger())?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Mempool::new(mempool_config),
            Err(error) => return Err(RuntimeError::Store(MempoolStoreError::Io(error.to_string()))),
        };
        let runtime = Self { chain, mempool, mempool_path: Some(path) };
        runtime.persist_mempool()?;
        Ok(runtime)
    }

    fn persist_mempool(&self) -> Result<(), RuntimeError> {
        if let Some(path) = &self.mempool_path {
            crate::save_mempool(path, &self.mempool)?;
        }
        Ok(())
    }

    pub fn chain(&self) -> &ChainState { &self.chain }
    pub fn mempool(&self) -> &Mempool { &self.mempool }

    pub fn submit_transaction(&mut self, tx: SignedTransaction) -> Result<(), RuntimeError> {
        let mut next_pool = self.mempool.clone();
        next_pool.admit(self.chain.ledger(), tx)?;
        if let Some(path) = &self.mempool_path { crate::save_mempool(path, &next_pool)?; }
        self.mempool = next_pool;
        Ok(())
    }

    pub fn select_block_transactions(
        &self,
        max_count: usize,
        max_bytes: usize,
    ) -> Vec<SignedTransaction> {
        self.mempool.select_for_block(self.chain.ledger(), max_count, max_bytes)
    }

    /// Apply one independently validated block and reconcile pending transactions.
    pub fn apply_block(&mut self, block: &Block) -> Result<String, RuntimeError> {
        let mut next_chain = self.chain.clone();
        let hash = next_chain.apply_block(block)?;
        let included = block.transactions.iter().map(|tx| tx.txid.clone()).collect::<Vec<_>>();
        let mut next_pool = self.mempool.clone();
        next_pool.reconcile(next_chain.ledger(), &included);
        if let Some(path) = &self.mempool_path { crate::save_mempool(path, &next_pool)?; }
        self.chain = next_chain;
        self.mempool = next_pool;
        Ok(hash)
    }

    /// Handle one decoded P2P message. Batch application is atomic across the
    /// entire batch: if any block is invalid, neither chain nor mempool changes.
    pub fn handle_message(
        &mut self,
        message: P2pMessage,
    ) -> Result<Option<P2pMessage>, RuntimeError> {
        match message {
            P2pMessage::Ping { nonce } => Ok(Some(P2pMessage::Pong { nonce })),
            P2pMessage::Pong { .. } => Ok(None),
            P2pMessage::Transaction { transaction } => {
                let txid = transaction.txid.clone();
                let mut next_pool = self.mempool.clone();
                match next_pool.admit(self.chain.ledger(), transaction) {
                    Ok(()) => {
                        if let Some(path) = &self.mempool_path { crate::save_mempool(path, &next_pool)?; }
                        self.mempool = next_pool;
                        Ok(Some(P2pMessage::TransactionAccepted { txid }))
                    },
                    Err(error) => Ok(Some(P2pMessage::TransactionRejected {
                        txid,
                        reason: match error {
                            MempoolError::Duplicate => "duplicate",
                            MempoolError::Capacity => "mempool_full",
                            MempoolError::TransactionTooLarge => "transaction_too_large",
                            MempoolError::InvalidSignature => "invalid_signature",
                            MempoolError::StateRejected => "state_rejected",
                        }.to_owned(),
                    })),
                }
            }
            P2pMessage::TransactionAccepted { .. }
            | P2pMessage::TransactionRejected { .. } => Ok(None),
            P2pMessage::RequestBlocks { start_height, max_count } => {
                let count = (max_count as usize).min(MAX_BLOCKS_PER_BATCH);
                let blocks = self.chain.blocks().iter()
                    .filter(|block| block.header.height >= start_height.max(1))
                    .take(count)
                    .cloned()
                    .collect();
                Ok(Some(P2pMessage::BlockBatch { blocks }))
            }
            P2pMessage::BlockBatch { blocks } => {
                if blocks.len() > MAX_BLOCKS_PER_BATCH {
                    return Err(RuntimeError::BatchTooLarge);
                }
                let mut next_chain = self.chain.clone();
                let mut included = Vec::new();
                for block in &blocks {
                    next_chain.apply_block(block)?;
                    included.extend(block.transactions.iter().map(|tx| tx.txid.clone()));
                }
                let mut next_pool = self.mempool.clone();
                next_pool.reconcile(next_chain.ledger(), &included);
                if let Some(path) = &self.mempool_path { crate::save_mempool(path, &next_pool)?; }
                self.chain = next_chain;
                self.mempool = next_pool;
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlockHeader, Ledger};
    use crate::signed_transaction::SignedTransaction;

    fn fixture() -> SignedTransaction {
        serde_json::from_str(include_str!("../../tests/vectors/signed_transaction_v1.json")).unwrap()
    }
    fn runtime() -> NodeRuntime {
        let tx = fixture();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 100).unwrap();
        NodeRuntime::new(chain, MempoolConfig::default())
    }
    fn block(runtime: &NodeRuntime, tx: SignedTransaction, height: u64, timestamp: u64) -> Block {
        Block {
            header: BlockHeader {
                height,
                previous_hash: runtime.chain().tip_hash().to_owned(),
                timestamp,
                producer: "ahm1runtimeproducer".into(),
            },
            transactions: vec![tx],
        }
    }

    #[test]
    fn ping_is_answered_with_matching_pong() {
        let mut node = runtime();
        assert_eq!(
            node.handle_message(P2pMessage::Ping { nonce: 77 }).unwrap(),
            Some(P2pMessage::Pong { nonce: 77 })
        );
    }

    #[test]
    fn incoming_signed_transaction_enters_mempool() {
        let mut node = runtime();
        node.handle_message(P2pMessage::Transaction { transaction: fixture() }).unwrap();
        assert_eq!(node.mempool().len(), 1);
    }

    #[test]
    fn transaction_message_returns_an_explicit_acceptance_acknowledgement() {
        let mut node = runtime();
        let tx = fixture();
        let txid = tx.txid.clone();
        assert_eq!(
            node.handle_message(P2pMessage::Transaction { transaction: tx }).unwrap(),
            Some(P2pMessage::TransactionAccepted { txid })
        );
        assert_eq!(node.mempool().len(), 1);
    }

    #[test]
    fn transaction_message_returns_a_stable_rejection_code() {
        let mut node = runtime();
        let mut tx = fixture();
        let txid = tx.txid.clone();
        tx.payload.amount += 1;
        assert_eq!(
            node.handle_message(P2pMessage::Transaction { transaction: tx }).unwrap(),
            Some(P2pMessage::TransactionRejected {
                txid,
                reason: "invalid_signature".into(),
            })
        );
        assert!(node.mempool().is_empty());
    }

    #[test]
    fn block_application_removes_included_transaction_from_mempool() {
        let mut node = runtime();
        let tx = fixture();
        node.submit_transaction(tx.clone()).unwrap();
        let candidate = block(&node, tx, 1, 101);
        node.apply_block(&candidate).unwrap();
        assert_eq!(node.chain().height(), 1);
        assert!(node.mempool().is_empty());
    }

    #[test]
    fn block_batch_request_returns_requested_history() {
        let mut node = runtime();
        let candidate = block(&node, fixture(), 1, 101);
        node.apply_block(&candidate).unwrap();
        let response = node.handle_message(P2pMessage::RequestBlocks {
            start_height: 1,
            max_count: 10,
        }).unwrap();
        match response {
            Some(P2pMessage::BlockBatch { blocks }) => {
                assert_eq!(blocks.len(), 1);
                assert_eq!(blocks[0], candidate);
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    #[test]
    fn invalid_block_batch_does_not_partially_advance_chain() {
        let mut node = runtime();
        let valid = block(&node, fixture(), 1, 101);
        let mut invalid = block(&node, fixture(), 2, 102);
        invalid.header.previous_hash = crate::block::block_hash(&valid).unwrap();
        invalid.transactions[0].payload.amount += 1;
        let before = node.chain().clone();
        assert!(node.handle_message(P2pMessage::BlockBatch {
            blocks: vec![valid, invalid],
        }).is_err());
        assert_eq!(node.chain(), &before);
    }

    #[test]
    fn rejects_excessively_large_block_batch_without_mutation() {
        let mut node = runtime();
        let blocks = vec![block(&node, fixture(), 1, 101); MAX_BLOCKS_PER_BATCH + 1];
        assert_eq!(
            node.handle_message(P2pMessage::BlockBatch { blocks }),
            Err(RuntimeError::BatchTooLarge)
        );
        assert_eq!(node.chain().height(), 0);
    }

    #[test]
    fn persistent_runtime_restores_accepted_transactions_after_restart() {
        let tx = fixture();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 100).unwrap();
        let path = std::env::temp_dir().join(format!(
            "ahmcoin-runtime-mempool-{}.json", std::process::id()
        ));
        let _ = std::fs::remove_file(&path);

        {
            let mut node = NodeRuntime::open_persistent(
                chain.clone(), MempoolConfig::default(), &path
            ).unwrap();
            node.submit_transaction(tx.clone()).unwrap();
            assert_eq!(node.mempool().len(), 1);
        }

        let restored = NodeRuntime::open_persistent(
            chain, MempoolConfig::default(), &path
        ).unwrap();
        assert_eq!(restored.mempool().len(), 1);
        assert_eq!(restored.mempool().transactions()[0].txid, tx.txid);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn persistent_runtime_rejects_corrupted_snapshot_on_startup() {
        let tx = fixture();
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 1_000_000).unwrap();
        let chain = ChainState::from_genesis(ledger, &"00".repeat(32), 100).unwrap();
        let path = std::env::temp_dir().join(format!(
            "ahmcoin-runtime-corrupt-{}.json", std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let node = NodeRuntime::open_persistent(
            chain.clone(), MempoolConfig::default(), &path
        ).unwrap();
        drop(node);
        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        snapshot["payload"]["config"]["max_transactions"] = serde_json::json!(5001);
        std::fs::write(&path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
        assert!(NodeRuntime::open_persistent(
            chain, MempoolConfig::default(), &path
        ).is_err());
        let _ = std::fs::remove_file(path);
    }

}
