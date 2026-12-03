//! The balances of one client.

use crate::amount::Amount;

/// The balances of one client. The total is always `available` plus `held`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    available: Amount,
    held: Amount,
    total: Amount,
    locked: bool,
}

impl Account {
    /// Sets the balances and works out the total. This is the only way to change them.
    ///
    /// Returns `None` and changes nothing if the total is too large.
    #[must_use]
    pub fn set_balances(&mut self, available: Amount, held: Amount) -> Option<()> {
        self.total = available.checked_add(held)?;
        self.available = available;
        self.held = held;
        Some(())
    }

    /// Locks the account for good.
    pub fn lock(&mut self) {
        self.locked = true;
    }

    /// The money the client can use. A dispute can make it negative.
    #[must_use]
    pub fn available(&self) -> Amount {
        self.available
    }

    /// The money in open disputes.
    #[must_use]
    pub fn held(&self) -> Amount {
        self.held
    }

    /// All money of the client, `available` plus `held`.
    #[must_use]
    pub fn total(&self) -> Amount {
        self.total
    }

    /// Whether a chargeback has locked the account.
    #[must_use]
    pub fn locked(&self) -> bool {
        self.locked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(text: &str) -> Amount {
        text.parse().unwrap()
    }

    fn assert_balances(account: &Account, available: &str, held: &str, total: &str) {
        assert_eq!(account.available(), amount(available));
        assert_eq!(account.held(), amount(held));
        assert_eq!(account.total(), amount(total));
    }

    #[test]
    fn works_out_the_total() {
        let mut account = Account::default();
        account.set_balances(amount("-80"), amount("100")).unwrap();
        assert_balances(&account, "-80", "100", "20");
    }

    #[test]
    fn changes_nothing_if_the_total_is_too_large() {
        let mut account = Account::default();
        account.set_balances(amount("1"), amount("2")).unwrap();
        let largest = amount("7922816251426433759354395.0335");
        assert_eq!(account.set_balances(largest, amount("0.0001")), None);
        assert_balances(&account, "1", "2", "3");
    }
}
