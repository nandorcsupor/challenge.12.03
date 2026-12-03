//! Prints the accounts as CSV.

use std::collections::BTreeMap;
use std::io::Write;

use crate::account::Account;
use crate::engine::ClientId;

/// Writes a header and one line per account.
///
/// # Errors
///
/// Fails if `output` cannot be written.
pub fn write_accounts(
    output: impl Write,
    accounts: &BTreeMap<ClientId, Account>,
) -> csv::Result<()> {
    let mut csv = csv::Writer::from_writer(output);
    csv.write_record(["client", "available", "held", "total", "locked"])?;
    for (client, account) in accounts {
        csv.write_record([
            client.to_string(),
            account.available().to_string(),
            account.held().to_string(),
            account.total().to_string(),
            account.locked().to_string(),
        ])?;
    }
    // Dropping the writer flushes it too, but then a full disk goes unnoticed.
    csv.flush()?;
    Ok(())
}
