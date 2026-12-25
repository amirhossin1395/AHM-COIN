//! Versioned, checksummed persistence for the transaction mempool.
//! Snapshots are untrusted input: every transaction is revalidated against the
//! supplied ledger before it is admitted. A checksum detects accidental damage,
//! but does not authenticate a file against malicious replacement.
use crate::{Ledger, Mempool, MempoolConfig, MempoolError, SignedTransaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MempoolStoreError {
    Io(String),
    Corrupt,
    UnsupportedVersion,
    WrongChain,
    InvalidConfiguration,
    InvalidTransaction(MempoolError),
}

#[derive(Debug, Serialize, Deserialize)]
struct Payload {
    format_version: u32,
    chain_id: String,
    config: StoredConfig,
    transactions: Vec<SignedTransaction>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredConfig {
    max_transactions: usize,
    max_transaction_bytes: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct Snapshot {
    payload: Payload,
    checksum: String,
}

fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Save a deterministic snapshot using a temporary file, fsync, and rename.
pub fn save(path: impl AsRef<Path>, pool: &Mempool) -> Result<(), MempoolStoreError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| MempoolStoreError::Io(e.to_string()))?;
        }
    }
    let transactions = pool.transactions();
    let config = pool.config();
    let payload = Payload {
        format_version: FORMAT_VERSION,
        chain_id: crate::signed_transaction::CHAIN_ID.to_owned(),
        config: StoredConfig {
            max_transactions: config.max_transactions,
            max_transaction_bytes: config.max_transaction_bytes,
        },
        transactions,
    };
    let bytes = serde_json::to_vec(&payload).map_err(|_| MempoolStoreError::Corrupt)?;
    let snapshot = Snapshot { payload, checksum: checksum(&bytes) };
    let encoded = serde_json::to_vec_pretty(&snapshot)
        .map_err(|_| MempoolStoreError::Corrupt)?;

    let mut temp = path.as_os_str().to_os_string();
    temp.push(format!(".tmp-{}", std::process::id()));
    let temp_path = std::path::PathBuf::from(temp);
    let result = (|| {
        let mut file = OpenOptions::new().write(true).create(true).truncate(true).open(&temp_path)?;
        file.write_all(&encoded)?;
        file.sync_all()?;
        fs::rename(&temp_path, path)?;
        Ok::<(), std::io::Error>(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temp_path);
        return Err(MempoolStoreError::Io(error.to_string()));
    }
    Ok(())
}

/// Load a snapshot and revalidate every transaction against the current ledger.
/// Invalid, duplicate, stale, wrong-chain, or checksum-mismatched data is rejected.
pub fn load(
    path: impl AsRef<Path>,
    ledger: &Ledger,
) -> Result<Mempool, MempoolStoreError> {
    let mut file = File::open(path.as_ref()).map_err(|e| MempoolStoreError::Io(e.to_string()))?;
    let mut encoded = Vec::new();
    file.read_to_end(&mut encoded).map_err(|e| MempoolStoreError::Io(e.to_string()))?;
    let snapshot: Snapshot = serde_json::from_slice(&encoded).map_err(|_| MempoolStoreError::Corrupt)?;
    if snapshot.payload.format_version != FORMAT_VERSION {
        return Err(MempoolStoreError::UnsupportedVersion);
    }
    if snapshot.payload.chain_id != crate::signed_transaction::CHAIN_ID {
        return Err(MempoolStoreError::WrongChain);
    }
    let payload_bytes = serde_json::to_vec(&snapshot.payload).map_err(|_| MempoolStoreError::Corrupt)?;
    if checksum(&payload_bytes) != snapshot.checksum {
        return Err(MempoolStoreError::Corrupt);
    }
    let stored = snapshot.payload.config;
    if stored.max_transactions == 0 || stored.max_transaction_bytes == 0 {
        return Err(MempoolStoreError::InvalidConfiguration);
    }
    if snapshot.payload.transactions.len() > stored.max_transactions {
        return Err(MempoolStoreError::InvalidConfiguration);
    }
    let mut pool = Mempool::new(MempoolConfig {
        max_transactions: stored.max_transactions,
        max_transaction_bytes: stored.max_transaction_bytes,
    });
    // Snapshot order is not trusted. Rebuild nonce dependencies iteratively,
    // allowing a higher-nonce transaction to wait for its predecessor.
    let mut pending = snapshot.payload.transactions;
    loop {
        if pending.is_empty() { break; }
        let mut deferred = Vec::new();
        let mut progress = false;
        for transaction in pending {
            match pool.admit(ledger, transaction.clone()) {
                Ok(()) => progress = true,
                Err(MempoolError::StateRejected) => deferred.push(transaction),
                Err(error) => return Err(MempoolStoreError::InvalidTransaction(error)),
            }
        }
        if !progress {
            return Err(MempoolStoreError::InvalidTransaction(MempoolError::StateRejected));
        }
        pending = deferred;
    }
    Ok(pool)
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(label: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("ahmcoin-{label}-{}-{nonce}.json", std::process::id()))
    }

    #[test]
    fn empty_pool_round_trips_with_configured_limits() {
        let path = temp_path("mempool-roundtrip");
        let config = MempoolConfig { max_transactions: 17, max_transaction_bytes: 4096 };
        let pool = Mempool::new(config);
        save(&path, &pool).unwrap();
        let loaded = load(&path, &Ledger::new(70).unwrap()).unwrap();
        assert!(loaded.is_empty());
        let raw: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(raw["payload"]["config"]["max_transactions"], 17);
        assert_eq!(raw["payload"]["config"]["max_transaction_bytes"], 4096);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_modified_snapshot_checksum() {
        let path = temp_path("mempool-corrupt");
        let config = MempoolConfig::default();
        save(&path, &Mempool::new(config)).unwrap();
        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        snapshot["payload"]["config"]["max_transactions"] = serde_json::json!(5001);
        std::fs::write(&path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
        assert_eq!(load(&path, &Ledger::new(70).unwrap()).unwrap_err(), MempoolStoreError::Corrupt);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_snapshot_for_another_chain() {
        let path = temp_path("mempool-chain");
        let config = MempoolConfig::default();
        save(&path, &Mempool::new(config), config).unwrap();
        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        snapshot["payload"]["chain_id"] = serde_json::Value::String("AHMCOIN-OTHER-CHAIN".into());
        let payload = serde_json::to_vec(&snapshot["payload"]).unwrap();
        snapshot["checksum"] = serde_json::Value::String(checksum(&payload));
        std::fs::write(&path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
        assert_eq!(load(&path, &Ledger::new(70).unwrap()).unwrap_err(), MempoolStoreError::WrongChain);
        let _ = std::fs::remove_file(path);
    }
}
