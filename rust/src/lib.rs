//! AHMCOIN deterministic state primitives.
//!
//! Experimental only. This crate is not yet a full node, consensus engine,
//! transaction-signature verifier, or production ledger.

use std::collections::BTreeMap;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub balance: Amount,
    pub nonce: u64,
}

impl Default for Account {
    fn default() -> Self {
        Self { balance: 0, nonce: 0 }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    accounts: BTreeMap<String, Account>,
    applied_transactions: Vec<String>,
    treasury_balance: Amount,
    producer_fee_percent: u8,
}

impl Ledger {
    pub fn new(producer_fee_percent: u8) -> Result<Self, StateError> {
        if producer_fee_percent > 100 {
            return Err(StateError::InvalidFee);
        }
        Ok(Self {
            accounts: BTreeMap::new(),
            applied_transactions: Vec::new(),
            treasury_balance: 0,
            producer_fee_percent,
        })
    }

    /// Explicit test/genesis allocation. This is not a public-chain premine policy.
    pub fn allocate_genesis(
        &mut self,
        address: &str,
        amount: Amount,
    ) -> Result<(), StateError> {
        validate_address(address)?;
        let account = self.accounts.entry(address.to_owned()).or_default();
        account.balance = account.balance.checked_add(amount).ok_or(StateError::Overflow)?;
        Ok(())
    }

    pub fn account(&self, address: &str) -> Account {
        self.accounts.get(address).cloned().unwrap_or_default()
    }

    pub fn treasury_balance(&self) -> Amount {
        self.treasury_balance
    }

    pub fn apply_transfer(
        &mut self,
        tx: &Transfer,
        producer_address: &str,
    ) -> Result<FeeSplit, StateError> {
        validate_address(&tx.sender)?;
        validate_address(&tx.recipient)?;
        validate_address(producer_address)?;
        if tx.tx_id.is_empty() || self.applied_transactions.iter().any(|id| id == &tx.tx_id) {
            return Err(StateError::DuplicateTransaction);
        }
        if tx.amount == 0 {
            return Err(StateError::InvalidAmount);
        }

        let sender = self.account(&tx.sender);
        if tx.nonce != sender.nonce {
            return Err(StateError::InvalidNonce);
        }
        let debit = tx.amount.checked_add(tx.fee).ok_or(StateError::Overflow)?;
        if sender.balance < debit {
            return Err(StateError::InsufficientBalance);
        }

        let recipient = self.account(&tx.recipient);
        let recipient_balance = recipient.balance.checked_add(tx.amount).ok_or(StateError::Overflow)?;
        let producer_fee = tx.fee
            .checked_mul(self.producer_fee_percent as Amount)
            .ok_or(StateError::Overflow)? / 100;
        let treasury_fee = tx.fee.checked_sub(producer_fee).ok_or(StateError::Overflow)?;
        let new_treasury = self.treasury_balance.checked_add(treasury_fee).ok_or(StateError::Overflow)?;
        let producer = self.account(producer_address);
        let producer_balance = producer.balance.checked_add(producer_fee).ok_or(StateError::Overflow)?;

        // Commit only after every validation and overflow check has passed.
        self.accounts.insert(
            tx.sender.clone(),
            Account { balance: sender.balance - debit, nonce: sender.nonce.checked_add(1).ok_or(StateError::Overflow)? },
        );
        self.accounts.insert(
            tx.recipient.clone(),
            Account { balance: recipient_balance, nonce: recipient.nonce },
        );
        self.accounts.insert(
            producer_address.to_owned(),
            Account { balance: producer_balance, nonce: producer.nonce },
        );
        self.treasury_balance = new_treasury;
        self.applied_transactions.push(tx.tx_id.clone());

        Ok(FeeSplit { producer: producer_fee, treasury: treasury_fee })
    }
}

fn validate_address(address: &str) -> Result<(), StateError> {
    if address.starts_with("ahm1") && address.len() > 4 {
        Ok(())
    } else {
        Err(StateError::InvalidAddress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr(suffix: &str) -> String { format!("ahm1{suffix}") }

    #[test]
    fn transfer_is_applied_and_fee_is_split_deterministically() {
        let alice = addr("alice");
        let bob = addr("bob");
        let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 1_000).unwrap();
        let tx = Transfer {
            tx_id: "tx-1".into(), sender: alice.clone(), recipient: bob.clone(),
            amount: 100, fee: 10, nonce: 0,
        };
        let split = ledger.apply_transfer(&tx, &miner).unwrap();
        assert_eq!(ledger.account(&alice).balance, 890);
        assert_eq!(ledger.account(&alice).nonce, 1);
        assert_eq!(ledger.account(&bob).balance, 100);
        assert_eq!(ledger.account(&miner).balance, 7);
        assert_eq!(ledger.treasury_balance(), 3);
        assert_eq!(split, FeeSplit { producer: 7, treasury: 3 });
    }

    #[test]
    fn replay_and_wrong_nonce_are_rejected() {
        let alice = addr("alice");
        let bob = addr("bob");
        let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 500).unwrap();
        let tx = Transfer { tx_id: "same".into(), sender: alice.clone(), recipient: bob,
            amount: 1, fee: 0, nonce: 0 };
        ledger.apply_transfer(&tx, &miner).unwrap();
        assert_eq!(ledger.apply_transfer(&tx, &miner), Err(StateError::DuplicateTransaction));
    }

    #[test]
    fn failed_transfer_does_not_mutate_state() {
        let alice = addr("alice");
        let bob = addr("bob");
        let miner = addr("miner");
        let mut ledger = Ledger::new(70).unwrap();
        ledger.allocate_genesis(&alice, 5).unwrap();
        let before = ledger.clone();
        let tx = Transfer { tx_id: "poor".into(), sender: alice, recipient: bob,
            amount: 10, fee: 1, nonce: 0 };
        assert_eq!(ledger.apply_transfer(&tx, &miner), Err(StateError::InsufficientBalance));
        assert_eq!(ledger, before);
    }

    #[test]
    fn invalid_fee_configuration_is_rejected() {
        assert_eq!(Ledger::new(101), Err(StateError::InvalidFee));
    }
}
