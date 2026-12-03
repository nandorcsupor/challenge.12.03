//! The transactions and the rules for applying them to the accounts.

use std::collections::{BTreeMap, HashSet};

use thiserror::Error;

use crate::account::Account;
use crate::amount::Amount;

/// The largest amount of a single deposit or withdrawal.
// Even 2^32 deposits of this size add up to less than the largest exact `Amount`.
const MAX_AMOUNT: u64 = 1_000_000_000_000_000;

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

/// The reason why a transaction is not applied, although it fits the input format.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum Declined {
    #[error("the transaction ID {0} was used before")]
    RepeatedId(TxId),
    #[error("the amount {0} must be above 0 and at most {max}", max = MAX_AMOUNT)]
    AmountOutOfRange(Amount),
    #[error("the withdrawal is more than the client has available")]
    NotEnoughAvailable,
    // `MAX_AMOUNT` rules this out, but the arithmetic is checked all the same.
    #[error("the balance would be too large")]
    BalanceTooLarge,
    #[error("there is no deposit with the transaction ID {0}")]
    UnknownDeposit(TxId),
}

/// Applies transactions to the accounts of all clients.
#[derive(Debug, Default)]
pub struct Engine {
    accounts: BTreeMap<ClientId, Account>,
    used_ids: HashSet<TxId>,
}

impl Engine {
    /// Applies a transaction. The client gets an account even if the transaction is declined.
    ///
    /// # Errors
    ///
    /// Returns the reason if the transaction is declined. No balance has changed then.
    pub fn process(&mut self, transaction: Transaction) -> Result<(), Declined> {
        let Transaction { client, tx, action } = transaction;
        let account = self.accounts.entry(client).or_default();
        let available = match action {
            Action::Deposit(amount) => {
                use_id_and_check_amount(&mut self.used_ids, tx, amount)?;
                account.available().checked_add(amount)
            }
            Action::Withdrawal(amount) => {
                use_id_and_check_amount(&mut self.used_ids, tx, amount)?;
                if amount > account.available() {
                    return Err(Declined::NotEnoughAvailable);
                }
                account.available().checked_sub(amount)
            }
            // Deposits are not stored yet, so none of these can find one.
            Action::Dispute | Action::Resolve | Action::Chargeback => {
                return Err(Declined::UnknownDeposit(tx));
            }
        };
        let held = account.held();
        available
            .and_then(|available| account.set_balances(available, held))
            .ok_or(Declined::BalanceTooLarge)
    }

    /// Returns all accounts in the order of their client ID.
    #[must_use]
    pub fn accounts(&self) -> &BTreeMap<ClientId, Account> {
        &self.accounts
    }
}

/// Uses up the ID of a deposit or withdrawal and checks its amount.
fn use_id_and_check_amount(
    used_ids: &mut HashSet<TxId>,
    tx: TxId,
    amount: Amount,
) -> Result<(), Declined> {
    // The ID comes first: it is used up even if the transaction is declined, so that a replay
    // cannot go through later.
    if !used_ids.insert(tx) {
        return Err(Declined::RepeatedId(tx));
    }
    if amount <= Amount::default() || amount > Amount::from(MAX_AMOUNT) {
        return Err(Declined::AmountOutOfRange(amount));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIENT: ClientId = 1;

    fn amount(text: &str) -> Amount {
        text.parse().unwrap()
    }

    fn transaction(tx: TxId, action: Action) -> Transaction {
        let client = CLIENT;
        Transaction { client, tx, action }
    }

    fn deposit(tx: TxId, value: &str) -> Transaction {
        transaction(tx, Action::Deposit(amount(value)))
    }

    fn withdrawal(tx: TxId, value: &str) -> Transaction {
        transaction(tx, Action::Withdrawal(amount(value)))
    }

    fn available(engine: &Engine) -> Amount {
        engine.accounts()[&CLIENT].available()
    }

    #[test]
    fn books_deposits_and_withdrawals() {
        let mut engine = Engine::default();
        assert_eq!(engine.process(deposit(1, "5.5")), Ok(()));
        assert_eq!(engine.process(withdrawal(2, "2")), Ok(()));
        assert_eq!(available(&engine), amount("3.5"));
    }

    #[test]
    fn books_the_largest_amount() {
        let mut engine = Engine::default();
        let largest = MAX_AMOUNT.to_string();
        assert_eq!(engine.process(deposit(1, &largest)), Ok(()));
        assert_eq!(available(&engine), amount(&largest));
        assert_eq!(engine.process(withdrawal(2, &largest)), Ok(()));
        assert_eq!(available(&engine), amount("0"));
    }

    #[test]
    fn declines_a_withdrawal_above_the_available_funds() {
        let mut engine = Engine::default();
        engine.process(deposit(1, "5")).unwrap();
        let result = engine.process(withdrawal(2, "5.0001"));
        assert_eq!(result, Err(Declined::NotEnoughAvailable));
        assert_eq!(available(&engine), amount("5"));
    }

    #[test]
    fn declines_an_amount_that_is_zero_negative_or_above_the_limit() {
        // Booking a zero would leave the same balance, so no fixture can show that it is declined.
        for value in ["0", "-5", "1000000000000000.0001"] {
            let mut engine = Engine::default();
            let declined = Err(Declined::AmountOutOfRange(amount(value)));
            assert_eq!(engine.process(deposit(1, value)), declined);
            assert_eq!(engine.process(withdrawal(2, value)), declined);
            assert_eq!(available(&engine), amount("0"));
        }
    }

    #[test]
    fn a_declined_transaction_uses_up_its_id() {
        let mut engine = Engine::default();
        let result = engine.process(withdrawal(1, "5"));
        assert_eq!(result, Err(Declined::NotEnoughAvailable));
        let result = engine.process(deposit(1, "5"));
        assert_eq!(result, Err(Declined::RepeatedId(1)));
        assert_eq!(available(&engine), amount("0"));
    }

    #[test]
    fn a_dispute_resolve_or_chargeback_needs_a_deposit() {
        for action in [Action::Dispute, Action::Resolve, Action::Chargeback] {
            let mut engine = Engine::default();
            let result = engine.process(transaction(1, action));
            assert_eq!(result, Err(Declined::UnknownDeposit(1)));
            // It opened the account, but the ID is still free.
            assert_eq!(available(&engine), amount("0"));
            assert_eq!(engine.process(deposit(1, "5")), Ok(()));
        }
    }
}
