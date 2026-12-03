//! Turns CSV rows into transactions.

use std::io::Read;

use csv::{ErrorKind, StringRecord, Terminator};
use thiserror::Error;

use crate::Error;
use crate::amount::ParseAmountError;
use crate::engine::{Action, ClientId, Transaction, TxId};

const COLUMN_COUNT: usize = 4;

/// The reason why a row does not fit the input format.
// The messages print values from the file with `{:?}`, which escapes control characters.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum Malformed {
    #[error("the row is not valid UTF-8")]
    NotUtf8,
    #[error("the row has {0} values, but there are only four columns")]
    TooManyValues(usize),
    #[error("the type {0:?} is unknown")]
    Type(String),
    #[error("the client {0:?} is not a whole number from 0 to {max}", max = ClientId::MAX)]
    Client(String),
    #[error("the tx {0:?} is not a whole number from 0 to {max}", max = TxId::MAX)]
    Tx(String),
    #[error(transparent)]
    Amount(#[from] ParseAmountError),
}

/// Reads transactions from CSV, one row at a time.
pub struct Reader<R> {
    csv: csv::Reader<R>,
    columns: Columns,
    record: StringRecord,
}

impl<R: Read> Reader<R> {
    /// Reads the header and finds the four columns.
    ///
    /// # Errors
    ///
    /// Fails if the header is wrong or cannot be read.
    pub fn new(input: R) -> Result<Self, Error> {
        let mut csv = csv::ReaderBuilder::new()
            .has_headers(false)
            // A dispute, resolve or chargeback may leave out the last comma.
            .flexible(true)
            // With quoting on, an unclosed quote swallows every line after it. `clean` handles
            // quotes instead.
            .quoting(false)
            // By default a lone `\r` inside a value ends the row too. `clean` trims the `\r` of
            // Windows line endings.
            .terminator(Terminator::Any(b'\n'))
            .from_reader(input);
        let mut record = StringRecord::new();
        read_line(&mut csv, &mut record).map_err(Error::Read)?;
        let columns = find_columns(&record).ok_or(Error::WrongHeader)?;
        Ok(Self {
            csv,
            columns,
            record,
        })
    }
}

impl<R: Read> Iterator for Reader<R> {
    /// The outer error means that the run has to stop, the inner one that a row is skipped.
    type Item = Result<Result<Transaction, Malformed>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        match read_line(&mut self.csv, &mut self.record) {
            Ok(false) => None,
            Ok(true) => Some(Ok(parse_row(&self.record, &self.columns))),
            Err(error) if matches!(error.kind(), ErrorKind::Utf8 { .. }) => {
                Some(Ok(Err(Malformed::NotUtf8)))
            }
            Err(error) => Some(Err(Error::Read(error))),
        }
    }
}

/// The position of each column in a row.
struct Columns {
    kind: usize,
    client: usize,
    tx: usize,
    amount: usize,
}

/// Reads the next line that is not blank, and returns `false` at the end of the input.
fn read_line<R: Read>(csv: &mut csv::Reader<R>, record: &mut StringRecord) -> csv::Result<bool> {
    while csv.read_record(record)? {
        // The crate skips empty lines, but not lines with only spaces.
        let blank = record.len() == 1 && record.iter().all(|value| value.trim().is_empty());
        if !blank {
            return Ok(true);
        }
    }
    Ok(false)
}

fn find_columns(header: &StringRecord) -> Option<Columns> {
    // With exactly four names, finding all four also rules out a repeated one.
    if header.len() != COLUMN_COUNT {
        return None;
    }
    let position = |name| header.iter().position(|column| clean(column) == name);
    Some(Columns {
        kind: position("type")?,
        client: position("client")?,
        tx: position("tx")?,
        amount: position("amount")?,
    })
}

fn parse_row(record: &StringRecord, columns: &Columns) -> Result<Transaction, Malformed> {
    // Usually a comma inside the amount: `1,000.50` must not be read as 1.
    if record.len() > COLUMN_COUNT {
        return Err(Malformed::TooManyValues(record.len()));
    }
    let value = |column| clean(record.get(column).unwrap_or_default());
    let client = value(columns.client);
    let tx = value(columns.tx);
    let amount = value(columns.amount);
    Ok(Transaction {
        client: client
            .parse()
            .map_err(|_| Malformed::Client(client.to_owned()))?,
        tx: tx.parse().map_err(|_| Malformed::Tx(tx.to_owned()))?,
        action: match value(columns.kind) {
            "deposit" => Action::Deposit(amount.parse()?),
            "withdrawal" => Action::Withdrawal(amount.parse()?),
            "dispute" => Action::Dispute,
            "resolve" => Action::Resolve,
            "chargeback" => Action::Chargeback,
            unknown => return Err(Malformed::Type(unknown.to_owned())),
        },
    })
}

/// Strips whitespace and a matching pair of quotes.
fn clean(value: &str) -> &str {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .map_or(value, str::trim)
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;
    use crate::amount::Amount;

    const HEADER: &str = "type,client,tx,amount\n";

    fn read(input: impl AsRef<[u8]>) -> Vec<Result<Transaction, Malformed>> {
        let reader = Reader::new(input.as_ref()).unwrap();
        reader.map(Result::unwrap).collect()
    }

    /// Reads a single row under the usual header.
    fn read_row(row: &str) -> Result<Transaction, Malformed> {
        let mut rows = read(format!("{HEADER}{row}\n"));
        assert_eq!(rows.len(), 1, "rows read from {row:?}");
        rows.remove(0)
    }

    fn deposit(client: ClientId, tx: TxId, amount: &str) -> Transaction {
        let action = Action::Deposit(amount.parse().unwrap());
        Transaction { client, tx, action }
    }

    #[test]
    fn reads_every_type() {
        let five = "5".parse().unwrap();
        for (row, action) in [
            ("deposit,1,2,5", Action::Deposit(five)),
            ("withdrawal,1,2,5", Action::Withdrawal(five)),
            ("dispute,1,2,", Action::Dispute),
            ("resolve,1,2,", Action::Resolve),
            ("chargeback,1,2,", Action::Chargeback),
        ] {
            let (client, tx) = (1, 2);
            assert_eq!(read_row(row), Ok(Transaction { client, tx, action }));
        }
    }

    #[test]
    fn accepts_the_largest_ids() {
        let row = read_row("deposit,65535,4294967295,5");
        assert_eq!(row, Ok(deposit(65_535, 4_294_967_295, "5")));
    }

    #[test]
    fn finds_the_columns_by_name() {
        for (layout, input) in [
            ("usual order", "type,client,tx,amount\ndeposit,1,2,5"),
            ("other order", "amount,tx,client,type\n5,2,1,deposit"),
            (
                "quotes and spaces",
                "\"type\", \"client\", \"tx\", \"amount\"\ndeposit,1,2,5",
            ),
            (
                "byte order mark",
                "\u{feff}type,client,tx,amount\ndeposit,1,2,5",
            ),
            (
                "blank lines first",
                "\n  \ntype,client,tx,amount\ndeposit,1,2,5",
            ),
        ] {
            assert_eq!(read(input), [Ok(deposit(1, 2, "5"))], "{layout}");
        }
    }

    #[test]
    fn refuses_a_wrong_header() {
        for (problem, header) in [
            ("empty file", ""),
            ("missing column", "type,client,tx"),
            ("misspelled column", "Type,client,tx,amount"),
            ("extra column", "type,client,tx,amount,note"),
            ("repeated column", "type,client,tx,tx,amount"),
            ("no header", "deposit,1,2,5"),
        ] {
            let result = Reader::new(header.as_bytes());
            assert!(matches!(result, Err(Error::WrongHeader)), "{problem}");
        }
    }

    #[test]
    fn strips_whitespace_and_quotes() {
        for row in [
            " deposit , 1 , 2 , 5 ",
            "\tdeposit\t,1,2,5\r",
            "\"deposit\",\"1\",\"2\",\"5\"",
            "\"deposit\", \" 1 \", \"2\", \"5\"",
        ] {
            assert_eq!(read_row(row), Ok(deposit(1, 2, "5")), "{row:?}");
        }
    }

    #[test]
    fn an_unclosed_quote_costs_only_its_own_row() {
        let rows = read(format!("{HEADER}deposit,1,1,\"5\ndeposit,1,2,5\n"));
        let unreadable = ParseAmountError::Unreadable("\"5".to_owned());
        assert_eq!(
            rows,
            [Err(Malformed::Amount(unreadable)), Ok(deposit(1, 2, "5"))]
        );
    }

    #[test]
    fn a_carriage_return_does_not_cut_a_row_in_two() {
        // The first half would be a deposit of 1.
        let row = read_row("deposit,1,2,1\r000");
        let unreadable = ParseAmountError::Unreadable("1\r000".to_owned());
        assert_eq!(row, Err(Malformed::Amount(unreadable)));
    }

    #[test]
    fn invalid_utf8_costs_only_its_own_row() {
        // The bad byte is in an amount that would be ignored.
        let rows = read([HEADER.as_bytes(), b"dispute,1,1,\xFF\ndeposit,1,2,5\n"].concat());
        assert_eq!(rows, [Err(Malformed::NotUtf8), Ok(deposit(1, 2, "5"))]);
    }

    #[test]
    fn skips_blank_lines() {
        let rows = read(format!("{HEADER}\n   \n\r\ndeposit,1,2,5\r\n\t\n\n"));
        assert_eq!(rows, [Ok(deposit(1, 2, "5"))]);
    }

    #[test]
    fn a_dispute_resolve_or_chargeback_needs_no_amount() {
        for (name, action) in [
            ("dispute", Action::Dispute),
            ("resolve", Action::Resolve),
            ("chargeback", Action::Chargeback),
        ] {
            let (client, tx) = (1, 2);
            for amount in ["", ",", ",5", ",abc", ",\"5"] {
                let row = read_row(&format!("{name},1,2{amount}"));
                assert_eq!(row, Ok(Transaction { client, tx, action }), "{amount:?}");
            }
        }
    }

    #[test]
    fn only_the_amount_may_be_missing_at_the_end_of_a_row() {
        let rows = read("type,client,amount,tx\ndispute,1,");
        assert_eq!(rows, [Err(Malformed::Tx(String::new()))]);
    }

    #[test]
    fn refuses_a_row_with_more_than_four_values() {
        // This must not become a deposit of 1.
        let row = read_row("deposit,1,2,1,000.50");
        assert_eq!(row, Err(Malformed::TooManyValues(5)));
    }

    #[test]
    fn refuses_an_unknown_type() {
        for kind in ["", "transfer", "Deposit"] {
            let row = read_row(&format!("{kind},1,2,5"));
            assert_eq!(row, Err(Malformed::Type(kind.to_owned())));
        }
    }

    #[test]
    fn refuses_a_client_that_is_not_an_id() {
        for client in ["", "abc", "-1", "1.0", "65536"] {
            let row = read_row(&format!("deposit,{client},2,5"));
            assert_eq!(row, Err(Malformed::Client(client.to_owned())));
        }
    }

    #[test]
    fn refuses_a_tx_that_is_not_an_id() {
        for tx in ["", "abc", "-1", "1.0", "4294967296"] {
            let row = read_row(&format!("deposit,1,{tx},5"));
            assert_eq!(row, Err(Malformed::Tx(tx.to_owned())));
        }
    }

    #[test]
    fn refuses_a_deposit_or_withdrawal_without_a_usable_amount() {
        for kind in ["deposit", "withdrawal"] {
            for amount in ["", "abc", "1_000", "1.00000"] {
                let row = read_row(&format!("{kind},1,2,{amount}"));
                let error = amount.parse::<Amount>().unwrap_err();
                assert_eq!(row, Err(Malformed::Amount(error)));
            }
        }
    }

    #[test]
    fn messages_escape_control_characters() {
        for row in [
            "\u{1b},1,2,5",
            "deposit,\u{1b},2,5",
            "deposit,1,\u{1b},5",
            "deposit,1,2,\u{1b}",
        ] {
            let message = read_row(row).unwrap_err().to_string();
            assert!(!message.contains('\u{1b}'), "{message:?}");
        }
    }

    #[test]
    fn a_failed_read_is_not_a_malformed_row() {
        struct BrokenDisk;
        impl Read for BrokenDisk {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("the disk is broken"))
            }
        }

        let file = format!("{HEADER}deposit,1,2,5\n");
        let mut reader = Reader::new(file.as_bytes().chain(BrokenDisk)).unwrap();
        assert!(matches!(reader.next(), Some(Ok(Ok(_)))));
        assert!(matches!(reader.next(), Some(Err(Error::Read(_)))));
    }
}
