// Check the account storage available to sibling modules.
include!("../src/lib.rs");

#[test]
fn ledger_stores_each_account_with_its_own_balance() {
    let rows = [
        (AccountId::new(8), Money::from_cents(45)),
        (AccountId::new(2), Money::from_cents(9)),
    ];
    let ledger = Ledger::try_new(rows).unwrap();
    let accounts: &Vec<account::Account> = &ledger.accounts;
    assert_eq!(accounts.len(), rows.len());
    for (id, balance) in rows {
        let entry = accounts.iter().find(|entry| entry.id == id).unwrap();
        assert_eq!(entry.balance, balance);
        assert_eq!(ledger.balance(id), Some(balance));
    }
    assert_eq!(
        Ledger::try_new([rows[0], rows[1], rows[0]])
            .unwrap_err()
            .id(),
        rows[0].0
    );
}
