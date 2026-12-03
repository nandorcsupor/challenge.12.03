//! Checks what must be true for every input, with random transactions and random files.
//!
//! Every test tries 256 cases. `PROPTEST_CASES=10000 cargo test --test properties` tries more.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::{Command, Output};
use std::{fs, io};

use payments_engine::account::Account;
use payments_engine::amount::Amount;
use payments_engine::engine::{Action, ClientId, Engine, Transaction, TxId};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{Index, select};

/// A transaction, and the account of its client before and after it.
#[derive(Debug)]
struct Step {
    transaction: Transaction,
    before: Account,
    after: Account,
}

fn amounts() -> impl Strategy<Value = Amount> {
    let odd = ["0", "-5", "1000000000000000", "1000000000000000.0001"];
    prop_oneof![
        9 => "[0-9]{1,2}\\.[0-9]{4}",
        1 => select(odd.map(str::to_owned).to_vec()),
    ]
    .prop_filter_map("not an amount", |text| text.parse().ok())
}

/// Random transactions that reach every state of a deposit. A dispute, resolve or chargeback
/// mostly names an earlier transaction of the same client. One transaction in ten is odd: it
/// repeats an ID, or names a transaction that can belong to another client.
fn transactions() -> impl Strategy<Value = Vec<Transaction>> {
    let action = prop_oneof![
        5 => amounts().prop_map(Action::Deposit),
        3 => amounts().prop_map(Action::Withdrawal),
        3 => Just(Action::Dispute),
        2 => Just(Action::Resolve),
        1 => Just(Action::Chargeback),
    ];
    let odd = prop::bool::weighted(0.1);
    vec((action, 1..=2_u16, any::<Index>(), odd), 0..200).prop_map(|choices| {
        let mut transactions = Vec::<Transaction>::new();
        for (tx, (action, client, index, odd)) in (1..).zip(choices) {
            let has_own_id = matches!(action, Action::Deposit(_) | Action::Withdrawal(_));
            let earlier = (!transactions.is_empty()).then(|| *index.get(&transactions));
            transactions.push(match earlier {
                Some(earlier) if odd => Transaction {
                    client,
                    tx: earlier.tx,
                    action,
                },
                Some(earlier) if !has_own_id => Transaction { action, ..earlier },
                _ => Transaction { client, tx, action },
            });
        }
        transactions
    })
}

/// Applies random transactions one by one, including those that the engine declines.
fn steps() -> impl Strategy<Value = Vec<Step>> {
    transactions().prop_map(|transactions| {
        let mut engine = Engine::default();
        let mut steps = Vec::new();
        for transaction in transactions {
            let before = account(&engine, transaction.client);
            let _ = engine.process(transaction);
            let after = account(&engine, transaction.client);
            steps.push(Step {
                transaction,
                before,
                after,
            });
        }
        steps
    })
}

fn account(engine: &Engine, client: ClientId) -> Account {
    let account = engine.accounts().get(&client);
    account.cloned().unwrap_or_default()
}

/// Random files. Eight of ten lines are valid rows, one is odd, and one is made of random bytes.
/// Most files start with the right header.
fn files() -> impl Strategy<Value = Vec<u8>> {
    let valid = concat!(
        "(deposit|withdrawal|dispute|resolve|chargeback),[12],[1-5],",
        "[1-9]{1,3}(\\.[0-9]{1,4})? ?\r?\n",
    );
    // `Decimal` can hold a number with 28 digits, but it would panic when it prints one.
    let odd = concat!(
        "(deposit|refund|dispute)(,[1-4])?(,[1-9])?",
        "(,([1-9][0-9]{27}|1\\.00000|\"5\"|1,5|x))?\n",
    );
    let line = prop_oneof![
        8 => valid.prop_map(String::into_bytes),
        1 => odd.prop_map(String::into_bytes),
        1 => any::<Vec<u8>>(),
    ];
    let header = prop_oneof![9 => Just("type,client,tx,amount\n"), 1 => Just("")];
    (header, vec(line, 0..40))
        .prop_map(|(header, lines)| [header.as_bytes(), &lines.concat()].concat())
}

/// Runs the program on a file. Every test needs its own name for it. The process ID keeps two test
/// runs at the same time from overwriting each other's file.
fn run(name: &str, file: &[u8]) -> io::Result<Output> {
    let name = format!("{name}-{}.csv", std::process::id());
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, file)?;
    let output = Command::new(env!("CARGO_BIN_EXE_payments-engine"))
        .arg(&path)
        .output()?;
    fs::remove_file(path)?;
    Ok(output)
}

proptest! {
    #[test]
    fn available_plus_held_is_always_the_total(steps in steps()) {
        for Step { after, .. } in steps {
            let sum = after.available().checked_add(after.held());
            prop_assert_eq!(sum, Some(after.total()));
        }
    }

    #[test]
    fn held_never_goes_negative(steps in steps()) {
        for Step { after, .. } in steps {
            prop_assert!(after.held() >= Amount::default());
        }
    }

    #[test]
    fn a_dispute_or_resolve_never_changes_the_total(steps in steps()) {
        for Step { transaction, before, after } in steps {
            if matches!(transaction.action, Action::Dispute | Action::Resolve) {
                prop_assert_eq!(after.total(), before.total());
            }
        }
    }

    #[test]
    fn a_locked_account_does_not_change_on_a_deposit_or_withdrawal(steps in steps()) {
        for Step { transaction, before, after } in steps {
            let books = matches!(transaction.action, Action::Deposit(_) | Action::Withdrawal(_));
            if before.locked() && books {
                prop_assert_eq!(after, before);
            }
        }
    }

    #[test]
    fn decisions_and_balances_match_a_simple_model(transactions in transactions()) {
        // In ten-thousandths, so that the model does not use the arithmetic of the program.
        let units = |amount: Amount| amount.to_string().replace('.', "").parse::<i128>().unwrap();
        let in_range = |amount| (1..=10_i128.pow(19)).contains(&units(amount));
        let mut engine = Engine::default();
        let mut used_ids = HashSet::new();
        // Every accepted deposit and withdrawal, with the last accepted action on it. That action
        // says where the money is now.
        let mut booked = HashMap::<TxId, (ClientId, i128, Action)>::new();
        for transaction in transactions {
            let Transaction { client, tx, action } = transaction;
            let before = account(&engine, client);
            let last = match booked.get(&tx) {
                Some((owner, _, last)) if *owner == client => Some(*last),
                _ => None,
            };
            // The model decides for itself. Otherwise a wrong refusal would go unnoticed.
            let goes_through = match action {
                Action::Deposit(amount) => {
                    used_ids.insert(tx) && in_range(amount) && !before.locked()
                }
                Action::Withdrawal(amount) => {
                    let funds = amount <= before.available();
                    used_ids.insert(tx) && in_range(amount) && !before.locked() && funds
                }
                Action::Dispute => matches!(last, Some(Action::Deposit(_) | Action::Resolve)),
                Action::Resolve | Action::Chargeback => last == Some(Action::Dispute),
            };
            prop_assert_eq!(engine.process(transaction).is_ok(), goes_through, "{:?}", transaction);
            if goes_through {
                match action {
                    Action::Deposit(amount) | Action::Withdrawal(amount) => {
                        booked.insert(tx, (client, units(amount), action));
                    }
                    Action::Dispute | Action::Resolve | Action::Chargeback => {
                        let (_, _, last) = booked.get_mut(&tx).unwrap();
                        *last = action;
                    }
                }
            }
        }
        for (&client, account) in engine.accounts() {
            let sum = |counts: fn(Action) -> bool| -> i128 {
                let own = booked.values().filter(|(owner, ..)| *owner == client);
                own.filter(|(.., last)| counts(*last)).map(|(_, units, _)| units).sum()
            };
            let withdrawn = sum(|last| matches!(last, Action::Withdrawal(_)));
            let settled = sum(|last| matches!(last, Action::Deposit(_) | Action::Resolve));
            let disputed = sum(|last| last == Action::Dispute);
            let charged_back = sum(|last| last == Action::Chargeback);
            prop_assert_eq!(Some(units(account.available())), settled.checked_sub(withdrawn));
            prop_assert_eq!(units(account.held()), disputed);
            prop_assert_eq!(account.locked(), charged_back > 0);
        }
    }

    #[test]
    fn the_same_file_always_gives_the_same_output(file in files()) {
        let first = run("same_file", &file)?;
        prop_assert_eq!(run("same_file", &file)?, first);
    }

    #[test]
    fn no_file_crashes_the_program(file in files()) {
        let output = run("any_file", &file)?;
        let code = output.status.code();
        prop_assert!(matches!(code, Some(0 | 1)), "{output:?}");
        // There is at least the header, or nothing at all if the run failed.
        prop_assert_eq!(output.stdout.is_empty(), code == Some(1));
    }
}
