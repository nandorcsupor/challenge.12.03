//! The transactions, the accounts and the rules that change them.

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
