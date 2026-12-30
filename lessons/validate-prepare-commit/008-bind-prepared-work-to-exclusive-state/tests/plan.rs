include!("../src/lib.rs");

#[test]
fn borrowed_accounts_match_the_requested_direction_and_balances() {
    let a = AccountId::new(1);
    let b = AccountId::new(2);
    let mut ledger =
        Ledger::try_new([(a, Money::from_cents(100)), (b, Money::from_cents(550))]).unwrap();
    let command = TransferCommand::try_from(TransferRequest::new(b, a, 250)).unwrap();
    let plan = ledger.prepare_transfer(command).unwrap();
    assert_eq!((plan.source.id, plan.destination.id), (b, a));
    assert_eq!(plan.amount, Money::from_cents(250));
    assert_eq!(plan.source_after, Money::from_cents(300));
    assert_eq!(plan.destination_after, Money::from_cents(350));
    assert_eq!(plan.source.balance, Money::from_cents(550));
    assert_eq!(plan.destination.balance, Money::from_cents(100));
}
