//! Money with up to four decimals, kept exact.

use std::fmt;
use std::str::FromStr;

use rust_decimal::Decimal;
use thiserror::Error;

const MAX_DECIMALS: u32 = 4;

/// An exact amount of money. It can be negative, because a balance can be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(Decimal);

/// The reason why a text is not an amount.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum ParseAmountError {
    #[error("the amount is missing")]
    Missing,
    #[error("the amount `{0}` is unreadable or too long")]
    Unreadable(String),
    #[error("the amount `{0}` has more than four decimals")]
    TooManyDecimals(String),
}

impl Amount {
    /// Adds two amounts, or returns `None` on overflow.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    /// Subtracts `other`, or returns `None` on overflow.
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }
}

impl FromStr for Amount {
    type Err = ParseAmountError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() {
            return Err(ParseAmountError::Missing);
        }
        let unreadable = || ParseAmountError::Unreadable(text.to_owned());
        // `Decimal` reads `1_000` as 1000, but no export writes underscores, so the value is
        // more likely damaged.
        if text.contains('_') {
            return Err(unreadable());
        }
        // Plain `from_str` would silently round a number that is too long.
        let value = Decimal::from_str_exact(text).map_err(|_| unreadable())?;
        if value.scale() > MAX_DECIMALS {
            return Err(ParseAmountError::TooManyDecimals(text.to_owned()));
        }
        Ok(Self(value))
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.4}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(text: &str) -> Amount {
        text.parse().unwrap()
    }

    #[test]
    fn prints_four_decimals() {
        for (text, printed) in [
            ("0", "0.0000"),
            ("1", "1.0000"),
            ("1.5", "1.5000"),
            ("1.0000", "1.0000"),
            ("-80", "-80.0000"),
        ] {
            assert_eq!(amount(text).to_string(), printed);
        }
    }

    #[test]
    fn accepts_unusual_spellings() {
        for (text, printed) in [(".5", "0.5000"), ("5.", "5.0000"), ("+5", "5.0000")] {
            assert_eq!(amount(text).to_string(), printed);
        }
    }

    #[test]
    fn reports_a_missing_amount() {
        assert_eq!("".parse::<Amount>(), Err(ParseAmountError::Missing));
    }

    #[test]
    fn refuses_what_is_not_a_plain_number() {
        for text in ["abc", "1_000", "1 000", "1,5", "1e3", "NaN", ".", "-"] {
            let unreadable = ParseAmountError::Unreadable(text.to_owned());
            assert_eq!(text.parse::<Amount>(), Err(unreadable));
        }
    }

    #[test]
    fn counts_decimals_as_they_are_written() {
        for text in ["0.12345", "1.00000"] {
            let too_many = ParseAmountError::TooManyDecimals(text.to_owned());
            assert_eq!(text.parse::<Amount>(), Err(too_many));
        }
    }

    #[test]
    fn refuses_long_numbers_instead_of_rounding_them() {
        for text in [
            "1234567890123456789012345678.12345",
            "99999999999999999999999999999999",
        ] {
            let unreadable = ParseAmountError::Unreadable(text.to_owned());
            assert_eq!(text.parse::<Amount>(), Err(unreadable));
        }
    }

    #[test]
    fn adds_and_subtracts_exactly() {
        // With floats, 0.1 + 0.7 is less than 0.8.
        let sum = amount("0.1").checked_add(amount("0.7"));
        assert_eq!(sum, Some(amount("0.8")));
        assert_eq!(
            amount("0.8").checked_sub(amount("0.7")),
            Some(amount("0.1"))
        );
    }

    #[test]
    fn goes_below_zero() {
        assert_eq!(amount("20").checked_sub(amount("100")), Some(amount("-80")));
    }

    #[test]
    fn returns_none_on_overflow() {
        let largest = amount("79228162514264337593543950335");
        let smallest = amount("-79228162514264337593543950335");
        assert_eq!(largest.checked_add(amount("1")), None);
        assert_eq!(smallest.checked_sub(amount("1")), None);
    }
}
