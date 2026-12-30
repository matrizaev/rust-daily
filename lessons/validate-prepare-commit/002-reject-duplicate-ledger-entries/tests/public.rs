use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let id=AccountId::new(1);
    let row=(id, Money::from_cents(72));
    assert_eq!(Ledger::try_new([row,row]).unwrap_err().id(),id);
    let ledger=Ledger::try_new([row]).unwrap();
    assert_eq!(ledger.balance(id),Some(row.1));
    assert_eq!(ledger.balance(AccountId::new(2)),None);
}
