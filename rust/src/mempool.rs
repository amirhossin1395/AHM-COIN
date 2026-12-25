//! Bounded, in-memory transaction pool.
//! Admission and ordering are local node policies, never consensus rules.
use crate::{verify_signed_transaction, Ledger, SignedTransaction};
use std::collections::{BTreeMap, BTreeSet};

const SIMULATION_PRODUCER: &str = "ahm1mempool_simulation_sink";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MempoolConfig {
    pub max_transactions: usize,
    pub max_transaction_bytes: usize,
}
impl Default for MempoolConfig {
    fn default() -> Self {
        Self { max_transactions: 5_000, max_transaction_bytes: 128 * 1024 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MempoolError {
    Duplicate,
    Capacity,
    TransactionTooLarge,
    InvalidSignature,
    StateRejected,
}

#[derive(Debug, Clone, Default)]
pub struct Mempool {
    config: MempoolConfig,
    transactions: BTreeMap<String, SignedTransaction>,
}

impl Mempool {
    pub fn new(config: MempoolConfig) -> Self {
        Self { config, transactions: BTreeMap::new() }
    }

    pub fn config(&self) -> MempoolConfig { self.config }
    pub fn len(&self) -> usize { self.transactions.len() }
    pub fn is_empty(&self) -> bool { self.transactions.is_empty() }
    pub fn transactions(&self) -> Vec<SignedTransaction> {
        self.transactions.values().cloned().collect()
    }

    /// Admit only a verifiable transaction that can execute after the current
    /// ledger state and the already-pending transactions. Contiguous future
    /// nonces are allowed; nonce gaps are not.
    pub fn admit(&mut self, ledger: &Ledger, tx: SignedTransaction) -> Result<(), MempoolError> {
        // Enforce cheap resource limits before hex decoding and signature verification.
        let encoded = serde_json::to_vec(&tx).map_err(|_| MempoolError::StateRejected)?;
        if encoded.len() > self.config.max_transaction_bytes {
            return Err(MempoolError::TransactionTooLarge);
        }
        if self.transactions.contains_key(&tx.txid) { return Err(MempoolError::Duplicate); }
        if self.transactions.len() >= self.config.max_transactions {
            return Err(MempoolError::Capacity);
        }
        verify_signed_transaction(&tx).map_err(|_| MempoolError::InvalidSignature)?;

        let mut candidates = self.transactions.values().cloned().collect::<Vec<_>>();
        candidates.push(tx.clone());
        let (accepted, unresolved) = rebuild(ledger, candidates);
        if !unresolved.is_empty() || !accepted.iter().any(|item| item.txid == tx.txid) {
            return Err(MempoolError::StateRejected);
        }
        self.transactions = accepted.into_iter().map(|item| (item.txid.clone(), item)).collect();
        Ok(())
    }

    /// Pick currently executable transactions by descending absolute fee.
    /// Sender nonce dependencies are enforced by trial execution after each pick.
    /// Ties are broken by txid, making selection deterministic for this node policy.
    pub fn select_for_block(
        &self,
        ledger: &Ledger,
        max_count: usize,
        max_bytes: usize,
    ) -> Vec<SignedTransaction> {
        let mut staged = ledger.clone();
        let mut remaining = self.transactions.values().cloned().collect::<Vec<_>>();
        let mut selected = Vec::new();
        let mut used_bytes = 0usize;

        while selected.len() < max_count {
            let mut eligible: Vec<(usize, u128, String, usize)> = Vec::new();
            for (index, tx) in remaining.iter().enumerate() {
                let Ok(size) = serde_json::to_vec(tx).map(|v| v.len()) else { continue; };
                if used_bytes.saturating_add(size) > max_bytes { continue; }
                let mut trial = staged.clone();
                if trial.apply_signed_transaction(tx, SIMULATION_PRODUCER).is_ok() {
                    eligible.push((index, tx.payload.fee, tx.txid.clone(), size));
                }
            }
            eligible.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));
            let Some((index, _, _, size)) = eligible.first().cloned() else { break; };
            let tx = remaining.remove(index);
            if staged.apply_signed_transaction(&tx, SIMULATION_PRODUCER).is_err() { break; }
            used_bytes = used_bytes.saturating_add(size);
            selected.push(tx);
        }
        selected
    }

    /// Remove transactions included in a confirmed block, then revalidate the
    /// remainder against the new ledger. Stale, conflicting, or unfundable
    /// transactions are dropped.
    pub fn reconcile(&mut self, ledger: &Ledger, included_txids: &[String]) {
        let included: BTreeSet<&str> = included_txids.iter().map(String::as_str).collect();
        let remaining = self.transactions.values()
            .filter(|tx| !included.contains(tx.txid.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        let (accepted, _) = rebuild(ledger, remaining);
        self.transactions = accepted.into_iter().map(|tx| (tx.txid.clone(), tx)).collect();
    }
}

fn rebuild(ledger: &Ledger, candidates: Vec<SignedTransaction>)
    -> (Vec<SignedTransaction>, Vec<SignedTransaction>)
{
    let mut staged = ledger.clone();
    let mut pending = candidates;
    let mut accepted = Vec::new();
    loop {
        let mut progress = false;
        let mut index = 0;
        while index < pending.len() {
            let tx = &pending[index];
            let mut trial = staged.clone();
            if trial.apply_signed_transaction(tx, SIMULATION_PRODUCER).is_ok() {
                staged = trial;
                accepted.push(pending.remove(index));
                progress = true;
            } else {
                index += 1;
            }
        }
        if !progress { break; }
    }
    (accepted, pending)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signed_transaction::{address_from_public_key, canonical_payload, canonical_txid_body, SignedPayload, CHAIN_ID};
    use ed25519_dalek::{Signer, SigningKey};
    use sha2::{Digest, Sha256};

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn signed(seed: u8, nonce: u64, fee: u128, amount: u128) -> SignedTransaction {
        let key = SigningKey::from_bytes(&[seed; 32]);
        let public = key.verifying_key().to_bytes();
        let payload = SignedPayload {
            chain_id: CHAIN_ID.into(),
            sender: address_from_public_key(&public).unwrap(),
            recipient: "ahm1recipient".into(),
            amount, nonce, fee,
        };
        let signature = key.sign(&canonical_payload(&payload).unwrap());
        let mut tx = SignedTransaction {
            payload, public_key: hex(&public), signature: hex(&signature.to_bytes()), txid: String::new(),
        };
        tx.txid = hex(&Sha256::digest(canonical_txid_body(&tx).unwrap()));
        tx
    }
    fn funded(tx: &SignedTransaction) -> Ledger {
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&tx.payload.sender, 10_000).unwrap();
        ledger
    }

    #[test]
    fn admits_valid_transaction_and_rejects_duplicate() {
        let tx = signed(1, 0, 3, 10);
        let ledger = funded(&tx);
        let mut pool = Mempool::default();
        assert_eq!(pool.admit(&ledger, tx.clone()), Ok(()));
        assert_eq!(pool.admit(&ledger, tx), Err(MempoolError::Duplicate));
    }

    #[test]
    fn rejects_nonce_gap_and_accepts_contiguous_nonce_chain() {
        let first = signed(2, 0, 1, 10);
        let second = signed(2, 1, 1, 10);
        let third = signed(2, 2, 1, 10);
        let ledger = funded(&first);
        let mut pool = Mempool::default();
        assert_eq!(pool.admit(&ledger, third), Err(MempoolError::StateRejected));
        assert_eq!(pool.admit(&ledger, second.clone()), Err(MempoolError::StateRejected));
        assert_eq!(pool.admit(&ledger, first), Ok(()));
        assert_eq!(pool.admit(&ledger, second), Ok(()));
        assert_eq!(pool.len(), 2);
    }

    #[test]
    fn rejects_bad_signature() {
        let mut tx = signed(3, 0, 1, 10);
        tx.payload.amount += 1;
        let ledger = Ledger::new(70).unwrap();
        let mut pool = Mempool::default();
        assert_eq!(pool.admit(&ledger, tx), Err(MempoolError::InvalidSignature));
    }

    #[test]
    fn oversized_malformed_transaction_is_rejected_before_signature_work() {
        let mut tx = signed(31, 0, 1, 10);
        tx.signature.push_str(&"00".repeat(4096));
        let ledger = Ledger::new(70).unwrap();
        let mut pool = Mempool::new(MempoolConfig {
            max_transactions: 10,
            max_transaction_bytes: 256,
        });
        assert_eq!(pool.admit(&ledger, tx), Err(MempoolError::TransactionTooLarge));
    }

    #[test]
    fn enforces_capacity_and_transaction_size() {
        let tx = signed(4, 0, 1, 10);
        let ledger = funded(&tx);
        let mut tiny = Mempool::new(MempoolConfig { max_transactions: 1, max_transaction_bytes: 1 });
        assert_eq!(tiny.admit(&ledger, tx.clone()), Err(MempoolError::TransactionTooLarge));
        let mut one = Mempool::new(MempoolConfig { max_transactions: 1, max_transaction_bytes: 4096 });
        assert_eq!(one.admit(&ledger, tx.clone()), Ok(()));
        assert_eq!(one.admit(&ledger, signed(5, 0, 1, 10)), Err(MempoolError::Capacity));
    }

    #[test]
    fn selects_sender_transactions_in_nonce_order_and_fee_priority() {
        let low = signed(6, 0, 1, 10);
        let high = signed(6, 1, 50, 10);
        let other = signed(7, 0, 10, 10);
        let mut ledger = funded(&low);
        ledger.allocate_genesis(&other.payload.sender, 10_000).unwrap();
        let mut pool = Mempool::default();
        pool.admit(&ledger, low.clone()).unwrap();
        pool.admit(&ledger, high.clone()).unwrap();
        pool.admit(&ledger, other.clone()).unwrap();
        let selected = pool.select_for_block(&ledger, 3, 100_000);
        assert_eq!(selected.len(), 3);
        assert_eq!(selected[0].txid, other.txid);
        assert_eq!(selected[1].txid, low.txid);
        assert_eq!(selected[2].txid, high.txid);
    }

    #[test]
    fn reconcile_removes_included_and_keeps_valid_pending() {
        let first = signed(8, 0, 2, 10);
        let second = signed(8, 1, 2, 10);
        let ledger = funded(&first);
        let mut pool = Mempool::default();
        pool.admit(&ledger, first.clone()).unwrap();
        pool.admit(&ledger, second.clone()).unwrap();
        let mut confirmed = ledger.clone();
        confirmed.apply_signed_transaction(&first, "ahm1blockproducer").unwrap();
        pool.reconcile(&confirmed, &[first.txid.clone()]);
        assert_eq!(pool.len(), 1);
        assert_eq!(pool.transactions()[0].txid, second.txid);
    }

    #[test]
    fn reconcile_drops_transactions_that_became_unfundable() {
        let tx = signed(9, 0, 1, 10);
        let ledger = funded(&tx);
        let mut pool = Mempool::default();
        pool.admit(&ledger, tx).unwrap();
        let empty = Ledger::new(70).unwrap();
        pool.reconcile(&empty, &[]);
        assert!(pool.is_empty());
    }
}
