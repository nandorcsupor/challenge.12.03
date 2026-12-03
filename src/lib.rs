//! Reads client transactions and works out the balance of every account.

pub mod amount;
pub mod engine;
pub mod reader;

/// The reason why the whole run has to stop.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the header must have exactly the columns type, client, tx and amount, in any order")]
    WrongHeader,
    #[error("the input cannot be read")]
    Read(#[source] csv::Error),
}
