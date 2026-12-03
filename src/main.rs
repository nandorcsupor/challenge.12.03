//! The command line: `payments-engine input.csv > output.csv`.

use std::env;
use std::fs::File;
use std::io;
use std::path::PathBuf;

use anyhow::{Context, bail};

fn main() -> anyhow::Result<()> {
    // `args` would panic on a path that is not valid UTF-8.
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [path] = args.as_slice() else {
        bail!("usage: payments-engine <input.csv>");
    };
    let input = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    payments_engine::run(input, io::stdout().lock())?;
    Ok(())
}
