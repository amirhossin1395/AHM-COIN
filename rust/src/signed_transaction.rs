//! Cross-language signed transaction verification for AHMCOIN.
//! The canonical JSON format is intentionally compatible with wallet/crypto.py.

use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

pub const CHAIN_ID: &str = "ahmcoin-local-testnet-v0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionError {
    InvalidFormat,
    WrongChain,
    InvalidAddress,
    InvalidSignature,
    InvalidTxId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct SignedPayload {
    pub chain_id: String,
    pub sender: String,
    pub recipient: String,
    pub amount: u128,
    pub nonce: u64,
    pub fee: u128,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct SignedTransaction {
    pub payload: SignedPayload,
    pub public_key: String,
    pub signature: String,
    pub txid: String,
}

fn hex_decode(input: &str) -> Result<Vec<u8>, TransactionError> {
    if input.len() % 2 != 0 || !input.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return Err(TransactionError::InvalidFormat); }
    (0..input.len()).step_by(2).map(|i| {
        u8::from_str_radix(&input[i..i + 2], 16).map_err(|_| TransactionError::InvalidFormat)
    }).collect()
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

pub fn address_from_public_key(public_key: &[u8]) -> Result<String, TransactionError> {
    if public_key.len() != 32 { return Err(TransactionError::InvalidFormat); }
    let digest = Sha256::digest(public_key);
    Ok(format!("ahm1{}", hex_encode(&digest[..20])))
}

#[derive(serde::Serialize)]
struct CanonicalPayload<'a> {
    amount: u128,
    chain_id: &'a str,
    fee: u128,
    nonce: u64,
    recipient: &'a str,
    sender: &'a str,
}

#[derive(serde::Serialize)]
struct CanonicalTransaction<'a> {
    payload: CanonicalPayload<'a>,
    public_key: &'a str,
    signature: &'a str,
}

pub(crate) fn canonical_payload(payload: &SignedPayload) -> Result<Vec<u8>, TransactionError> {
    let canonical = CanonicalPayload {
        amount: payload.amount,
        chain_id: &payload.chain_id,
        fee: payload.fee,
        nonce: payload.nonce,
        recipient: &payload.recipient,
        sender: &payload.sender,
    };
    serde_json::to_vec(&canonical).map_err(|_| TransactionError::InvalidFormat)
}

pub(crate) fn canonical_txid_body(tx: &SignedTransaction) -> Result<Vec<u8>, TransactionError> {
    let canonical = CanonicalTransaction {
        payload: CanonicalPayload {
            amount: tx.payload.amount,
            chain_id: &tx.payload.chain_id,
            fee: tx.payload.fee,
            nonce: tx.payload.nonce,
            recipient: &tx.payload.recipient,
            sender: &tx.payload.sender,
        },
        public_key: &tx.public_key,
        signature: &tx.signature,
    };
    serde_json::to_vec(&canonical).map_err(|_| TransactionError::InvalidFormat)
}

/// Verify chain domain, public-key/address binding, Ed25519 signature and txid.
pub fn verify_signed_transaction(tx: &SignedTransaction) -> Result<(), TransactionError> {
    if tx.payload.chain_id != CHAIN_ID { return Err(TransactionError::WrongChain); }
    if tx.payload.amount == 0 { return Err(TransactionError::InvalidFormat); }
    if !tx.payload.recipient.starts_with("ahm1")
        || tx.payload.recipient.len() <= 4
        || tx.payload.recipient.len() > 128
        || !tx.payload.recipient.is_ascii()
    {
        return Err(TransactionError::InvalidAddress);
    }
    let public_key_bytes = hex_decode(&tx.public_key)?;
    let public_key_array: [u8; 32] = public_key_bytes.try_into()
        .map_err(|_| TransactionError::InvalidFormat)?;
    let derived_address = address_from_public_key(&public_key_array)?;
    if derived_address != tx.payload.sender { return Err(TransactionError::InvalidAddress); }

    let signature_bytes = hex_decode(&tx.signature)?;
    let signature = Signature::from_slice(&signature_bytes)
        .map_err(|_| TransactionError::InvalidFormat)?;
    let verifying_key = VerifyingKey::from_bytes(&public_key_array)
        .map_err(|_| TransactionError::InvalidFormat)?;
    let message = canonical_payload(&tx.payload)?;
    verifying_key.verify_strict(&message, &signature)
        .map_err(|_| TransactionError::InvalidSignature)?;

    let digest = Sha256::digest(canonical_txid_body(tx)?);
    if hex_encode(&digest) != tx.txid { return Err(TransactionError::InvalidTxId); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use crate::{Ledger, StateError};

    fn make_signed() -> SignedTransaction {
        let signing = SigningKey::from_bytes(&[7u8; 32]);
        let public = signing.verifying_key().to_bytes();
        let payload = SignedPayload {
            chain_id: CHAIN_ID.into(),
            sender: address_from_public_key(&public).unwrap(),
            recipient: "ahm1recipient".into(),
            amount: 25,
            nonce: 0,
            fee: 1,
        };
        let message = canonical_payload(&payload).unwrap();
        let signature = signing.sign(&message);
        let mut tx = SignedTransaction {
            payload,
            public_key: hex_encode(&public),
            signature: hex_encode(&signature.to_bytes()),
            txid: String::new(),
        };
        tx.txid = hex_encode(&Sha256::digest(canonical_txid_body(&tx).unwrap()));
        tx
    }


    #[test]
    fn signed_transaction_is_verified_before_ledger_execution() {
        use ed25519_dalek::{Signer, SigningKey};
        use crate::signed_transaction::{address_from_public_key, SignedPayload};
        let signing = SigningKey::from_bytes(&[9u8; 32]);
        let public = signing.verifying_key().to_bytes();
        let sender = address_from_public_key(&public).unwrap();
        let recipient = "ahm1recipient".to_string();
        let payload = SignedPayload {
            chain_id: crate::signed_transaction::CHAIN_ID.into(),
            sender: sender.clone(),
            recipient: recipient.clone(),
            amount: 40,
            nonce: 0,
            fee: 10,
        };
        let message = canonical_payload(&payload).unwrap();
        let signature = signing.sign(&message);
        let mut tx = SignedTransaction {
            payload,
            public_key: hex_encode(&public),
            signature: hex_encode(&signature.to_bytes()),
            txid: String::new(),
        };
        tx.txid = hex_encode(&Sha256::digest(canonical_txid_body(&tx).unwrap()));

        let miner = "ahm1miner";
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&sender, 100).unwrap();
        ledger.apply_signed_transaction(&tx, miner).unwrap();
        assert_eq!(ledger.account(&sender).balance, 50);
        assert_eq!(ledger.account(&sender).nonce, 1);
        assert_eq!(ledger.account(&recipient).balance, 40);
        assert_eq!(ledger.account(miner).balance, 7);
        assert_eq!(ledger.treasury_balance(), 3);

        let before = ledger.clone();
        assert_eq!(ledger.apply_signed_transaction(&tx, miner), Err(StateError::DuplicateTransaction));
        assert_eq!(ledger, before);
    }

    #[test]
    fn verifies_python_wallet_golden_vector() {
        let json = include_str!("../../tests/vectors/signed_transaction_v1.json");
        let tx: SignedTransaction = serde_json::from_str(json).unwrap();
        assert_eq!(verify_signed_transaction(&tx), Ok(()));
    }

    #[test]
    fn accepts_valid_signed_transaction() {
        assert_eq!(verify_signed_transaction(&make_signed()), Ok(()));
    }

    #[test]
    fn rejects_tampered_amount() {
        let mut tx = make_signed();
        tx.payload.amount = 999;
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::InvalidSignature));
    }

    #[test]
    fn rejects_wrong_chain() {
        let mut tx = make_signed();
        tx.payload.chain_id = "ahmcoin-mainnet".into();
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::WrongChain));
    }

    #[test]
    fn rejects_sender_key_mismatch() {
        let mut tx = make_signed();
        tx.payload.sender = "ahm1wrong".into();
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::InvalidAddress));
    }

    #[test]
    fn rejects_modified_txid() {
        let mut tx = make_signed();
        tx.txid = "00".repeat(32);
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::InvalidTxId));
    }

    #[test]
    fn rejects_noncanonical_uppercase_hex_fields() {
        let mut tx = make_signed();
        tx.public_key = tx.public_key.to_uppercase();
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::InvalidFormat));
        let mut tx = make_signed();
        tx.signature = tx.signature.to_uppercase();
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::InvalidFormat));
    }

    #[test]
    fn rejects_non_ascii_recipient_address() {
        let mut tx = make_signed();
        tx.payload.recipient = "ahm1é".into();
        assert_eq!(verify_signed_transaction(&tx), Err(TransactionError::InvalidAddress));
    }
}
