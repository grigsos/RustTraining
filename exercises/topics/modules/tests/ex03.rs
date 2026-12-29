use modules::ex03::*;

fn ada() -> bank::Account {
    bank::Account::open("Ada").expect("\"Ada\" is a valid owner name")
}

#[test]
fn new_account_is_empty() {
    let account = ada();
    assert_eq!(account.owner(), "Ada", "the owner is stored");
    assert_eq!(account.balance_cents(), 0, "a new account has no money");
}

#[test]
fn empty_name_is_refused() {
    assert!(bank::Account::open("").is_none(), "no owner, no account");
}

#[test]
fn deposits_add_up() {
    let mut account = ada();
    account.deposit(500);
    account.deposit(250);
    assert_eq!(account.balance_cents(), 750, "500 + 250");
}

#[test]
fn withdraw_everything() {
    let mut account = ada();
    account.deposit(500);
    assert!(account.withdraw(500), "taking the exact balance is allowed");
    assert_eq!(account.balance_cents(), 0, "nothing is left");
}

#[test]
fn overdraft_is_refused() {
    let mut account = ada();
    account.deposit(500);
    assert!(!account.withdraw(501), "501 is more than 500");
    assert_eq!(account.balance_cents(), 500, "the balance must not change");
}
