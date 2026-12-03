//! Reads client transactions and works out the balance of every account.

pub mod account;
pub mod amount;
pub mod engine;
pub mod reader;
pub mod writer;

use std::io::{self, Read, Write};

use crate::engine::Engine;
use crate::reader::{Malformed, Reader};

/// The reason why the whole run has to stop.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the header must have exactly the columns type, client, tx and amount, in any order")]
    WrongHeader,
    #[error("the input cannot be read")]
    Read(#[source] csv::Error),
    #[error("every row is malformed")]
    OnlyMalformedRows,
    #[error("the output cannot be written")]
    Write(#[source] csv::Error),
}

/// Reads all transactions from `input`, then writes the balances to `output`.
///
/// Reports every row that it skips on stderr.
///
/// # Errors
///
/// Fails if the input cannot be used, and then writes nothing. Also fails if `output` cannot be
/// written.
pub fn run(input: impl Read, output: impl Write) -> Result<(), Error> {
    let mut engine = Engine::default();
    let mut any_malformed = false;
    for (number, row) in (1..).zip(Reader::new(input)?) {
        match row? {
            Ok(transaction) => engine.process(transaction),
            Err(reason) => {
                any_malformed = true;
                report_skipped(number, &reason);
            }
        }
    }
    // Every other row opens an account, so without accounts there was no other row.
    if any_malformed && engine.accounts().is_empty() {
        return Err(Error::OnlyMalformedRows);
    }
    writer::write_accounts(output, engine.accounts()).map_err(Error::Write)
}

/// Reports a skipped row. The number does not count the header and blank lines.
fn report_skipped(number: u64, reason: &Malformed) {
    // `eprintln!` would panic if nobody reads stderr any more.
    let _ = writeln!(io::stderr(), "row {number} skipped: {reason}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "type,client,tx,amount\n";

    /// Returns the result of the run and everything it wrote.
    fn run_on(input: impl Read) -> (Result<(), Error>, String) {
        let mut output = Vec::new();
        let result = run(input, &mut output);
        (result, String::from_utf8(output).unwrap())
    }

    #[test]
    fn a_header_alone_gives_only_our_header() {
        for blank_lines in ["", "\n", "  \n\n"] {
            let (result, output) = run_on(format!("{HEADER}{blank_lines}").as_bytes());
            assert!(result.is_ok());
            assert_eq!(output, "client,available,held,total,locked\n");
        }
    }

    #[test]
    fn lists_every_client_in_the_order_of_their_id() {
        // Neither row can be applied, so both clients have nothing.
        let (result, output) =
            run_on(format!("{HEADER}withdrawal,2,1,5\ndispute,1,9,\n").as_bytes());
        assert!(result.is_ok());
        assert_eq!(
            output,
            "client,available,held,total,locked\n\
             1,0.0000,0.0000,0.0000,false\n\
             2,0.0000,0.0000,0.0000,false\n"
        );
    }

    #[test]
    fn writes_nothing_if_every_row_is_malformed() {
        let (result, output) = run_on(format!("{HEADER}deposit,1,1,100,5\n").as_bytes());
        assert!(matches!(result, Err(Error::OnlyMalformedRows)));
        assert_eq!(output, "");
    }

    #[test]
    fn writes_nothing_if_a_read_fails_halfway() {
        struct BrokenDisk;
        impl Read for BrokenDisk {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("the disk is broken"))
            }
        }

        let file = format!("{HEADER}withdrawal,1,1,5\n");
        let (result, output) = run_on(file.as_bytes().chain(BrokenDisk));
        assert!(matches!(result, Err(Error::Read(_))));
        assert_eq!(output, "");
    }

    #[test]
    fn a_failed_write_is_an_error() {
        struct FullDisk;
        impl Write for FullDisk {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::StorageFull.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        // The output is small enough to wait in a buffer until the very end.
        let result = run(HEADER.as_bytes(), FullDisk);
        assert!(matches!(result, Err(Error::Write(_))));
    }
}
