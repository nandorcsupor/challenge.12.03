//! The transactions and the rules for applying them to the accounts.

use std::collections::{BTreeMap, HashMap, HashSet};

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
    #[error("the account is locked")]
    AccountLocked,
    #[error("the withdrawal is more than the client has available")]
    NotEnoughAvailable,
    // `MAX_AMOUNT` rules this out, but the arithmetic is checked all the same.
    #[error("the balance would be too large")]
    BalanceTooLarge,
    #[error("there is no deposit with the transaction ID {0}")]
    UnknownDeposit(TxId),
    #[error("the deposit belongs to another client")]
    WrongClient,
    #[error("the deposit is already disputed")]
    AlreadyDisputed,
    #[error("the deposit is not disputed")]
    NotDisputed,
    #[error("the deposit was charged back")]
    ChargedBack,
}

/// A deposit that went through. A dispute, resolve or chargeback can refer to it later.
#[derive(Clone, Copy, Debug)]
struct Deposit {
    client: ClientId,
    amount: Amount,
    state: DepositState,
}

/// Where a deposit stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DepositState {
    Settled,
    Disputed,
    ChargedBack,
}

impl DepositState {
    /// Returns the state after a dispute, or the reason why there cannot be one.
    fn dispute(self) -> Result<Self, Declined> {
        match self {
            Self::Settled => Ok(Self::Disputed),
            Self::Disputed => Err(Declined::AlreadyDisputed),
            Self::ChargedBack => Err(Declined::ChargedBack),
        }
    }

    /// Returns the state after a resolve, or the reason why there cannot be one.
    fn resolve(self) -> Result<Self, Declined> {
        match self {
            Self::Settled => Err(Declined::NotDisputed),
            // Only a chargeback is final, so the deposit can be disputed again.
            Self::Disputed => Ok(Self::Settled),
            Self::ChargedBack => Err(Declined::ChargedBack),
        }
    }

    /// Returns the state after a chargeback, or the reason why there cannot be one.
    fn charge_back(self) -> Result<Self, Declined> {
        match self {
            Self::Settled => Err(Declined::NotDisputed),
            Self::Disputed => Ok(Self::ChargedBack),
            Self::ChargedBack => Err(Declined::ChargedBack),
        }
    }
}

/// Applies transactions to the accounts of all clients.
#[derive(Debug, Default)]
pub struct Engine {
    accounts: BTreeMap<ClientId, Account>,
    // The deposits that went through, because any of them can be disputed later.
    deposits: HashMap<TxId, Deposit>,
    // The IDs of withdrawals and declined deposits. They are only needed to notice a repeat.
    used_ids: HashSet<TxId>,
}

impl Engine {
    /// Applies a transaction. The client gets an account even if the transaction is declined.
    ///
    /// # Errors
    ///
    /// Returns the reason if the transaction is declined. No balance and no deposit has changed
    /// then.
    pub fn process(&mut self, transaction: Transaction) -> Result<(), Declined> {
        let Transaction { client, tx, action } = transaction;
        let account = self.accounts.entry(client).or_default();

        if let Action::Deposit(amount) | Action::Withdrawal(amount) = action {
            // The ID comes first: it is used up even if the transaction is declined, so that a
            // replay cannot go through later.
            if self.deposits.contains_key(&tx) || !self.used_ids.insert(tx) {
                return Err(Declined::RepeatedId(tx));
            }
            if amount <= Amount::default() || amount > Amount::from(MAX_AMOUNT) {
                return Err(Declined::AmountOutOfRange(amount));
            }
            // The lock stops the client from moving money. Disputes, resolves and chargebacks
            // still apply, or the account could show money that is gone.
            if account.locked() {
                return Err(Declined::AccountLocked);
            }
        }

        let (available, held, deposit) = match action {
            Action::Deposit(amount) => {
                let available = account.available().checked_add(amount);
                let deposit = Deposit {
                    client,
                    amount,
                    state: DepositState::Settled,
                };
                (available, Some(account.held()), Some(deposit))
            }
            Action::Withdrawal(amount) => {
                if amount > account.available() {
                    return Err(Declined::NotEnoughAvailable);
                }
                let available = account.available().checked_sub(amount);
                (available, Some(account.held()), None)
            }
            Action::Dispute => {
                let deposit = find_deposit(&self.deposits, client, tx)?;
                let state = deposit.state.dispute()?;
                // This goes below zero if the client has already withdrawn the money.
                let available = account.available().checked_sub(deposit.amount);
                let held = account.held().checked_add(deposit.amount);
                (available, held, Some(Deposit { state, ..deposit }))
            }
            Action::Resolve => {
                let deposit = find_deposit(&self.deposits, client, tx)?;
                let state = deposit.state.resolve()?;
                let available = account.available().checked_add(deposit.amount);
                let held = account.held().checked_sub(deposit.amount);
                (available, held, Some(Deposit { state, ..deposit }))
            }
            Action::Chargeback => {
                let deposit = find_deposit(&self.deposits, client, tx)?;
                let state = deposit.state.charge_back()?;
                let available = Some(account.available());
                let held = account.held().checked_sub(deposit.amount);
                (available, held, Some(Deposit { state, ..deposit }))
            }
        };
        available
            .zip(held)
            .and_then(|(available, held)| account.set_balances(available, held))
            .ok_or(Declined::BalanceTooLarge)?;

        // Nothing can fail from here on, so the deposit and the lock never change without the
        // balances.
        if let Some(deposit) = deposit {
            // From now on the deposit shows that its ID is used.
            self.used_ids.remove(&tx);
            self.deposits.insert(tx, deposit);
        }
        if action == Action::Chargeback {
            account.lock();
        }
        Ok(())
    }

    /// Returns all accounts in the order of their client ID.
    #[must_use]
    pub fn accounts(&self) -> &BTreeMap<ClientId, Account> {
        &self.accounts
    }
}

/// Finds the deposit that a dispute, resolve or chargeback refers to.
fn find_deposit(
    deposits: &HashMap<TxId, Deposit>,
    client: ClientId,
    tx: TxId,
) -> Result<Deposit, Declined> {
    let deposit = deposits.get(&tx).ok_or(Declined::UnknownDeposit(tx))?;
    // One client must not be able to hold or reverse the money of another.
    if deposit.client != client {
        return Err(Declined::WrongClient);
    }
    Ok(*deposit)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIENT: ClientId = 1;
    const OTHER_CLIENT: ClientId = 2;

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

    /// Returns an engine with a deposit of 5 in the given state. Its ID is 1.
    fn engine_with_deposit(state: DepositState) -> Engine {
        let steps: &[Action] = match state {
            DepositState::Settled => &[],
            DepositState::Disputed => &[Action::Dispute],
            DepositState::ChargedBack => &[Action::Dispute, Action::Chargeback],
        };
        let mut engine = Engine::default();
        engine.process(deposit(1, "5")).unwrap();
        for &action in steps {
            engine.process(transaction(1, action)).unwrap();
        }
        assert_eq!(engine.deposits[&1].state, state);
        engine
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
        // Withdrawing zero would leave the same balance, so no fixture can show that it is declined.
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

    #[test]
    fn follows_the_state_table() {
        use Action::{Chargeback, Dispute, Resolve};
        use DepositState::{ChargedBack, Disputed, Settled};
        // The table in the README, with the reason for every action that is declined.
        for (before, action, expected) in [
            (Settled, Dispute, Ok(Disputed)),
            (Settled, Resolve, Err(Declined::NotDisputed)),
            (Settled, Chargeback, Err(Declined::NotDisputed)),
            (Disputed, Dispute, Err(Declined::AlreadyDisputed)),
            (Disputed, Resolve, Ok(Settled)),
            (Disputed, Chargeback, Ok(ChargedBack)),
            (ChargedBack, Dispute, Err(Declined::ChargedBack)),
            (ChargedBack, Resolve, Err(Declined::ChargedBack)),
            (ChargedBack, Chargeback, Err(Declined::ChargedBack)),
        ] {
            let mut engine = engine_with_deposit(before);
            let result = engine.process(transaction(1, action));
            let after = engine.deposits[&1].state;
            match expected {
                Ok(state) => assert_eq!((result, after), (Ok(()), state)),
                // A declined action leaves the state as it was.
                Err(reason) => assert_eq!((result, after), (Err(reason), before)),
            }
        }
    }

    #[test]
    fn leaves_the_deposit_of_another_client_alone() {
        use DepositState::{Disputed, Settled};
        for (state, action) in [
            (Settled, Action::Dispute),
            (Disputed, Action::Resolve),
            (Disputed, Action::Chargeback),
        ] {
            let mut engine = engine_with_deposit(state);
            let mut transaction = transaction(1, action);
            transaction.client = OTHER_CLIENT;
            assert_eq!(engine.process(transaction), Err(Declined::WrongClient));
            assert_eq!(engine.deposits[&1].state, state);
        }
    }

    #[test]
    fn a_locked_account_declines_deposits_and_withdrawals_and_uses_up_their_ids() {
        let mut engine = engine_with_deposit(DepositState::ChargedBack);
        for transaction in [deposit(2, "5"), withdrawal(3, "5")] {
            let result = engine.process(transaction);
            assert_eq!(result, Err(Declined::AccountLocked));
            let result = engine.process(transaction);
            assert_eq!(result, Err(Declined::RepeatedId(transaction.tx)));
        }
    }

    #[test]
    fn stores_the_id_of_an_accepted_deposit_only_once() {
        // Only the memory would show a second one, so no fixture can.
        let mut engine = Engine::default();
        engine.process(deposit(1, "5")).unwrap();
        engine.process(withdrawal(2, "3")).unwrap();
        assert!(engine.deposits.contains_key(&1));
        assert_eq!(engine.used_ids, HashSet::from([2]));
    }

    #[test]
    fn neither_changes_a_deposit_nor_locks_if_a_balance_would_be_too_large() {
        // `MAX_AMOUNT` keeps every input far away from this limit, so the test starts at it.
        let mut engine = engine_with_deposit(DepositState::Disputed);
        let account = engine.accounts.entry(CLIENT).or_default();
        let limit = amount("-7922816251426433759354395.0335");
        account.set_balances(amount("0"), limit).unwrap();
        let result = engine.process(transaction(1, Action::Chargeback));
        assert_eq!(result, Err(Declined::BalanceTooLarge));
        assert_eq!(engine.deposits[&1].state, DepositState::Disputed);
        assert!(!engine.accounts()[&CLIENT].locked());
    }
}
