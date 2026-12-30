// Compile the crate here so this test can exercise the internal ledger API.
include!("../src/lib.rs");

#[test]
fn pairs_follow_request_order_and_reject_unavailable_accounts() {
    let a = AccountId::new(7);
    let b = AccountId::new(2);
    let missing = AccountId::new(9);
    let mut ledger = Ledger::try_new([(a, Money::from_cents(11)), (b, Money::from_cents(22))]).unwrap();

    for (from, to) in [(a, b), (b, a)] {
        let (source, destination) = ledger.account_pair_mut(from, to).unwrap();
        assert_eq!((source.id, destination.id), (from, to));
    }
    for (from, to) in [(a, a), (missing, b), (a, missing)] {
        assert!(ledger.account_pair_mut(from, to).is_none());
    }
}
