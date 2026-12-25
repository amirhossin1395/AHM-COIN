//! AHMCOIN deterministic state primitives.
//!
//! Experimental only. This crate is not yet a full node, consensus engine,
//! or production-ready ledger.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

pub mod block;
pub mod mempool;
pub mod mempool_store;
pub mod p2p;
pub mod runtime;
pub mod rpc;
pub mod signed_transaction;
pub use signed_transaction::{verify_signed_transaction, SignedTransaction, TransactionError};
pub use block::{block_hash, canonical_block_bytes, Block, BlockError, BlockHeader, BlockStoreError, ChainState};
pub use mempool::{Mempool, MempoolConfig, MempoolError};
pub use mempool_store::{load as load_mempool, save as save_mempool, MempoolStoreError};
pub use p2p::{Handshake, P2pError, P2pMessage, PeerConnection, PeerManager};
pub use runtime::{NodeRuntime, RuntimeError, MAX_BLOCKS_PER_BATCH};

pub type Amount = u128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateError {
    InvalidAddress,
    InvalidAmount,
    InvalidFee,
    InvalidNonce,
    InsufficientBalance,
    Overflow,
    DuplicateTransaction,
    SelfTransfer,
    InvalidSignedTransaction,
    EmptyBatch,
    PersistenceError(String),
    CorruptSnapshot,
    UnsupportedSnapshotVersion,
    WrongSnapshotChain,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Account {
    pub balance: Amount,
    pub nonce: u64,
}

impl Default for Account {
    fn default() -> Self { Self { balance: 0, nonce: 0 } }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub tx_id: String,
    pub sender: String,
    pub recipient: String,
    pub amount: Amount,
    pub fee: Amount,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeeSplit {
    pub producer: Amount,
    pub treasury: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ledger {
    accounts: BTreeMap<String, Account>,
    applied_transactions: Vec<String>,
    treasury_balance: Amount,
    producer_fee_percent: u8,
}

impl Ledger {
    pub fn new(producer_fee_percent: u8) -> Result<Self, StateError> {
        if producer_fee_percent > 100 { return Err(StateError::InvalidFee); }
        Ok(Self {
            accounts: BTreeMap::new(),
            applied_transactions: Vec::new(),
            treasury_balance: 0,
            producer_fee_percent,
        })
    }

    /// Explicit test/genesis allocation. This is not a public-chain premine policy.
    pub fn allocate_genesis(&mut self, address: &str, amount: Amount) -> Result<(), StateError> {
        validate_address(address)?;
        let account = self.accounts.entry(address.to_owned()).or_default();
        account.balance = account.balance.checked_add(amount).ok_or(StateError::Overflow)?;
        Ok(())
    }

    pub fn account(&self, address: &str) -> Account {
        self.accounts.get(address).cloned().unwrap_or_default()
    }

    pub fn treasury_balance(&self) -> Amount { self.treasury_balance }
    pub fn account_count(&self) -> usize { self.accounts.len() }
    pub fn producer_fee_percent(&self) -> u8 { self.producer_fee_percent }

    /// Persist a deterministic, checksummed snapshot using a temporary file + rename.
    /// This detects accidental corruption; it is not an authenticated database.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> Result<(), StateError> {
        self.validate_internal_state()?;
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| StateError::PersistenceError(e.to_string()))?;
            }
        }
        let payload = SnapshotPayload {
            format_version: SNAPSHOT_FORMAT_VERSION,
            chain_id: signed_transaction::CHAIN_ID.to_owned(),
            ledger: self.clone(),
        };
        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|e| StateError::PersistenceError(e.to_string()))?;
        let checksum = sha256_hex(&payload_bytes);
        let snapshot = SnapshotFile {
            format_version: SNAPSHOT_FORMAT_VERSION,
            chain_id: signed_transaction::CHAIN_ID.to_owned(),
            ledger: self.clone(),
            checksum,
        };
        let bytes = serde_json::to_vec_pretty(&snapshot)
            .map_err(|e| StateError::PersistenceError(e.to_string()))?;
        let mut temp = path.as_os_str().to_os_string();
        temp.push(format!(".tmp-{}", std::process::id()));
        let temp_path = std::path::PathBuf::from(temp);
        let write_result = (|| {
            let mut file = OpenOptions::new().write(true).create(true).truncate(true).open(&temp_path)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::rename(&temp_path, path)?;
            Ok::<(), std::io::Error>(())
        })();
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temp_path);
            return Err(StateError::PersistenceError(error.to_string()));
        }
        Ok(())
    }

    /// Load and validate a snapshot. The checksum protects against accidental
    /// damage, not malicious replacement by an attacker who can rewrite the file.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, StateError> {
        let mut file = File::open(path.as_ref())
            .map_err(|e| StateError::PersistenceError(e.to_string()))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)
            .map_err(|e| StateError::PersistenceError(e.to_string()))?;
        let snapshot: SnapshotFile = serde_json::from_slice(&bytes)
            .map_err(|_| StateError::CorruptSnapshot)?;
        if snapshot.format_version != SNAPSHOT_FORMAT_VERSION {
            return Err(StateError::UnsupportedSnapshotVersion);
        }
        if snapshot.chain_id != signed_transaction::CHAIN_ID {
            return Err(StateError::WrongSnapshotChain);
        }
        let payload = SnapshotPayload {
            format_version: snapshot.format_version,
            chain_id: snapshot.chain_id,
            ledger: snapshot.ledger.clone(),
        };
        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|_| StateError::CorruptSnapshot)?;
        if sha256_hex(&payload_bytes) != snapshot.checksum {
            return Err(StateError::CorruptSnapshot);
        }
        snapshot.ledger.validate_internal_state()?;
        Ok(snapshot.ledger)
    }

    fn validate_internal_state(&self) -> Result<(), StateError> {
        if self.producer_fee_percent > 100 {
            return Err(StateError::InvalidFee);
        }
        for address in self.accounts.keys() {
            validate_address(address)?;
        }
        let mut seen = std::collections::BTreeSet::new();
        for txid in &self.applied_transactions {
            if txid.is_empty() || !seen.insert(txid) {
                return Err(StateError::CorruptSnapshot);
            }
        }
        Ok(())
    }

    /// Verify a wallet-signed transaction before applying its state transition.
    pub fn apply_signed_transaction(
        &mut self,
        tx: &SignedTransaction,
        producer_address: &str,
    ) -> Result<FeeSplit, StateError> {
        verify_signed_transaction(tx).map_err(|_| StateError::InvalidSignedTransaction)?;
        let transfer = Transfer {
            tx_id: tx.txid.clone(),
            sender: tx.payload.sender.clone(),
            recipient: tx.payload.recipient.clone(),
            amount: tx.payload.amount,
            fee: tx.payload.fee,
            nonce: tx.payload.nonce,
        };
        self.apply_transfer(&transfer, producer_address)
    }

    /// Apply a non-empty ordered batch atomically. If any transaction fails,
    /// the original ledger remains unchanged. This is a state-execution primitive,
    /// not yet a complete block or consensus implementation.
    pub fn apply_signed_batch(
        &mut self,
        transactions: &[SignedTransaction],
        producer_address: &str,
    ) -> Result<Vec<FeeSplit>, StateError> {
        if transactions.is_empty() {
            return Err(StateError::EmptyBatch);
        }
        let mut staged = self.clone();
        let mut fee_splits = Vec::with_capacity(transactions.len());
        for transaction in transactions {
            fee_splits.push(staged.apply_signed_transaction(transaction, producer_address)?);
        }
        *self = staged;
        Ok(fee_splits)
    }

    pub fn apply_transfer(&mut self, tx: &Transfer, producer_address: &str) -> Result<FeeSplit, StateError> {
        validate_address(&tx.sender)?;
        validate_address(&tx.recipient)?;
        validate_address(producer_address)?;
        if tx.sender == tx.recipient { return Err(StateError::SelfTransfer); }
        if tx.tx_id.is_empty() || self.applied_transactions.iter().any(|id| id == &tx.tx_id) {
            return Err(StateError::DuplicateTransaction);
        }
        if tx.amount == 0 { return Err(StateError::InvalidAmount); }

        let sender = self.account(&tx.sender);
        if tx.nonce != sender.nonce { return Err(StateError::InvalidNonce); }
        let debit = tx.amount.checked_add(tx.fee).ok_or(StateError::Overflow)?;
        if sender.balance < debit { return Err(StateError::InsufficientBalance); }
        let next_sender_nonce = sender.nonce.checked_add(1).ok_or(StateError::Overflow)?;

        let producer_fee = tx.fee.checked_mul(self.producer_fee_percent as Amount)
            .ok_or(StateError::Overflow)? / 100;
        let treasury_fee = tx.fee.checked_sub(producer_fee).ok_or(StateError::Overflow)?;
        let new_treasury = self.treasury_balance.checked_add(treasury_fee).ok_or(StateError::Overflow)?;

        // Stage every account update on a private copy. Reading each account from
        // the staged map makes sender/recipient/producer aliases safe and atomic.
        let mut staged = self.accounts.clone();
        staged.insert(tx.sender.clone(), Account {
            balance: sender.balance - debit,
            nonce: next_sender_nonce,
        });

        let recipient = staged.get(&tx.recipient).cloned().unwrap_or_default();
        let recipient_balance = recipient.balance.checked_add(tx.amount).ok_or(StateError::Overflow)?;
        staged.insert(tx.recipient.clone(), Account {
            balance: recipient_balance,
            nonce: recipient.nonce,
        });

        let producer = staged.get(producer_address).cloned().unwrap_or_default();
        let producer_balance = producer.balance.checked_add(producer_fee).ok_or(StateError::Overflow)?;
        staged.insert(producer_address.to_owned(), Account {
            balance: producer_balance,
            nonce: producer.nonce,
        });

        self.accounts = staged;
        self.treasury_balance = new_treasury;
        self.applied_transactions.push(tx.tx_id.clone());
        Ok(FeeSplit { producer: producer_fee, treasury: treasury_fee })
    }
}


const SNAPSHOT_FORMAT_VERSION: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
struct SnapshotPayload {
    format_version: u32,
    chain_id: String,
    ledger: Ledger,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SnapshotFile {
    format_version: u32,
    chain_id: String,
    ledger: Ledger,
    checksum: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn validate_address(address: &str) -> Result<(), StateError> {
    if address.starts_with("ahm1") && address.len() > 4 && address.len() <= 128 && address.is_ascii() { Ok(()) }
    else { Err(StateError::InvalidAddress) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Digest;
    fn hex_for_test(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }
    fn addr(suffix: &str) -> String { format!("ahm1{suffix}") }

    #[test]
    fn transfer_is_applied_and_fee_is_split_deterministically() {
        let alice = addr("alice"); let bob = addr("bob"); let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 1_000).unwrap();
        let tx = Transfer { tx_id: "tx-1".into(), sender: alice.clone(), recipient: bob.clone(), amount: 100, fee: 10, nonce: 0 };
        let split = ledger.apply_transfer(&tx, &miner).unwrap();
        assert_eq!(ledger.account(&alice).balance, 890);
        assert_eq!(ledger.account(&alice).nonce, 1);
        assert_eq!(ledger.account(&bob).balance, 100);
        assert_eq!(ledger.account(&miner).balance, 7);
        assert_eq!(ledger.treasury_balance(), 3);
        assert_eq!(split, FeeSplit { producer: 7, treasury: 3 });
    }

    #[test]
    fn producer_equal_to_sender_preserves_nonce_and_combines_fee_credit() {
        let alice = addr("alice"); let bob = addr("bob");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 1_000).unwrap();
        let tx = Transfer { tx_id: "producer-sender".into(), sender: alice.clone(), recipient: bob, amount: 100, fee: 10, nonce: 0 };
        ledger.apply_transfer(&tx, &alice).unwrap();
        assert_eq!(ledger.account(&alice), Account { balance: 897, nonce: 1 });
        assert_eq!(ledger.treasury_balance(), 3);
    }

    #[test]
    fn producer_equal_to_recipient_combines_amount_and_fee_credit() {
        let alice = addr("alice"); let bob = addr("bob");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 1_000).unwrap();
        let tx = Transfer { tx_id: "producer-recipient".into(), sender: alice.clone(), recipient: bob.clone(), amount: 100, fee: 10, nonce: 0 };
        ledger.apply_transfer(&tx, &bob).unwrap();
        assert_eq!(ledger.account(&alice), Account { balance: 890, nonce: 1 });
        assert_eq!(ledger.account(&bob), Account { balance: 107, nonce: 0 });
        assert_eq!(ledger.treasury_balance(), 3);
    }

    #[test]
    fn rejects_non_ascii_and_oversized_addresses() {
        let alice = addr("alice");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 100).unwrap();
        let unicode = Transfer {
            tx_id: "unicode-recipient".into(),
            sender: alice.clone(),
            recipient: "ahm1é".into(),
            amount: 1,
            fee: 0,
            nonce: 0,
        };
        assert_eq!(ledger.apply_transfer(&unicode, &addr("miner")), Err(StateError::InvalidAddress));
        let oversized = Transfer {
            tx_id: "oversized-recipient".into(),
            sender: alice,
            recipient: format!("ahm1{}", "x".repeat(200)),
            amount: 1,
            fee: 0,
            nonce: 0,
        };
        assert_eq!(ledger.apply_transfer(&oversized, &addr("miner")), Err(StateError::InvalidAddress));
    }

    #[test]
    fn self_transfer_is_rejected_without_mutation() {
        let alice = addr("alice");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 1_000).unwrap();
        let before = ledger.clone();
        let tx = Transfer { tx_id: "self".into(), sender: alice.clone(), recipient: alice, amount: 10, fee: 1, nonce: 0 };
        assert_eq!(ledger.apply_transfer(&tx, &addr("miner")), Err(StateError::SelfTransfer));
        assert_eq!(ledger, before);
    }

    #[test]
    fn replay_and_wrong_nonce_are_rejected() {
        let alice = addr("alice"); let bob = addr("bob"); let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 500).unwrap();
        let tx = Transfer { tx_id: "same".into(), sender: alice.clone(), recipient: bob, amount: 1, fee: 0, nonce: 0 };
        ledger.apply_transfer(&tx, &miner).unwrap();
        assert_eq!(ledger.apply_transfer(&tx, &miner), Err(StateError::DuplicateTransaction));
        let wrong_nonce = Transfer { tx_id: "next".into(), sender: alice, recipient: addr("carol"), amount: 1, fee: 0, nonce: 0 };
        assert_eq!(ledger.apply_transfer(&wrong_nonce, &miner), Err(StateError::InvalidNonce));
    }

    #[test]
    fn failed_transfer_does_not_mutate_state() {
        let alice = addr("alice"); let bob = addr("bob"); let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 5).unwrap();
        let before = ledger.clone();
        let tx = Transfer { tx_id: "poor".into(), sender: alice, recipient: bob, amount: 10, fee: 1, nonce: 0 };
        assert_eq!(ledger.apply_transfer(&tx, &miner), Err(StateError::InsufficientBalance));
        assert_eq!(ledger, before);
    }


    #[test]
    fn snapshot_roundtrip_preserves_balances_nonce_fees_and_replay_guard() {
        let alice = addr("alice"); let bob = addr("bob"); let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 1_000).unwrap();
        let tx = Transfer { tx_id: "persisted-tx".into(), sender: alice.clone(), recipient: bob.clone(), amount: 100, fee: 10, nonce: 0 };
        ledger.apply_transfer(&tx, &miner).unwrap();
        let folder = std::env::temp_dir().join(format!("ahmcoin-ledger-test-{}", std::process::id()));
        let path = folder.join("state.json");
        let _ = std::fs::remove_dir_all(&folder);
        ledger.save_to_path(&path).unwrap();
        let mut restored = Ledger::load_from_path(&path).unwrap();
        assert_eq!(restored, ledger);
        assert_eq!(restored.apply_transfer(&tx, &miner), Err(StateError::DuplicateTransaction));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn signed_batch_is_atomic_when_a_later_transaction_is_invalid() {
        let json = include_str!("../../tests/vectors/signed_transaction_v1.json");
        let valid: SignedTransaction = serde_json::from_str(json).unwrap();
        let sender = valid.payload.sender.clone();
        let mut invalid = valid.clone();
        invalid.payload.amount += 1;

        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&sender, 1_000).unwrap();
        let before = ledger.clone();
        assert_eq!(
            ledger.apply_signed_batch(&[valid, invalid], &addr("producer")),
            Err(StateError::InvalidSignedTransaction)
        );
        assert_eq!(ledger, before);
    }

    #[test]
    fn empty_signed_batch_is_rejected_without_mutation() {
        let mut ledger = Ledger::new(70).unwrap();
        let before = ledger.clone();
        assert_eq!(
            ledger.apply_signed_batch(&[], &addr("producer")),
            Err(StateError::EmptyBatch)
        );
        assert_eq!(ledger, before);
    }

    #[test]
    fn corrupted_snapshot_is_rejected() {
        let folder = std::env::temp_dir().join(format!("ahmcoin-corrupt-test-{}", std::process::id()));
        let path = folder.join("state.json");
        let _ = std::fs::remove_dir_all(&folder);
        let ledger = Ledger::new(70).unwrap();
        ledger.save_to_path(&path).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        value["ledger"]["treasury_balance"] = serde_json::json!(123);
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(Ledger::load_from_path(&path), Err(StateError::CorruptSnapshot));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn invalid_fee_configuration_is_rejected() {
        assert_eq!(Ledger::new(101), Err(StateError::InvalidFee));
    }
}