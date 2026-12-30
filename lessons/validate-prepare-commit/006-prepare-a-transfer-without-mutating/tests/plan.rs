// Inspect the internal plan without exposing its fields to library clients.
include!("../src/lib.rs");

#[test]
fn the_plan_debits_the_source_and_credits_the_destination() {
    let source = AccountId::new(2);
    let destination = AccountId::new(1);
    let ledger = Ledger::try_new([
        (destination, Money::from_cents(100)),
        (source, Money::from_cents(550)),
    ])
    .unwrap();
    let request = TransferRequest::new(source, destination, 250);
    let plan = ledger
        .prepare_transfer(TransferCommand::try_from(request).unwrap())
        .unwrap();

    assert_eq!(plan.source, source);
    assert_eq!(plan.destination, destination);
    assert_eq!(plan.amount, Money::from_cents(250));
    assert_eq!(plan.source_after, Money::from_cents(300));
    assert_eq!(plan.destination_after, Money::from_cents(350));
}
