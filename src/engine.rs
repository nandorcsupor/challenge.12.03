//! The transactions and the rules for applying them to the accounts.

use std::collections::BTreeMap;

use crate::account::Account;
use crate::amount::Amount;

/// The ID of a client.
pub type ClientId = u16;

/// The ID of a deposit or withdrawal. A dispute, resolve or chargeback refers to it.
pub type TxId = u32;

/// One row of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub client: ClientId,
    pub tx: TxId,
    pub action: Action,
}

/// What a transaction does. Only a deposit and a withdrawal have an amount of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Deposit(Amount),
    Withdrawal(Amount),
    Dispute,
    Resolve,
    Chargeback,
}

/// Applies transactions to the accounts of all clients.
#[derive(Debug, Default)]
pub struct Engine {
    accounts: BTreeMap<ClientId, Account>,
}

impl Engine {
    /// Opens an account for a new client. Nothing is booked yet.
    pub fn process(&mut self, transaction: Transaction) {
        self.accounts.entry(transaction.client).or_default();
    }

    /// Returns all accounts in the order of their client ID.
    #[must_use]
    pub fn accounts(&self) -> &BTreeMap<ClientId, Account> {
        &self.accounts
    }
}
