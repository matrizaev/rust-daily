use rust_daily_lesson::*;
#[test]
fn contract() {
    let a = AccountId::new(1);
    let b = AccountId::new(2);
    let check = |to, v| TransferRequest::new(a, to, v).validate();
    assert_eq!(check(a, 0), Err(TransferRequestError::SameAccount));
    assert_eq!(check(b, 0), Err(TransferRequestError::ZeroAmount));
    assert_eq!(check(b, 2).unwrap().get(), 2);
}

#[test]
fn rejects_self_transfers_even_for_a_positive_amount() {
    let a = AccountId::new(3);
    let b = AccountId::new(4);
    assert_eq!(
        TransferRequest::new(a, a, 1).validate(),
        Err(TransferRequestError::SameAccount)
    );
    assert_eq!(
        TransferRequest::new(a, b, u64::MAX)
            .validate()
            .unwrap()
            .get(),
        u64::MAX
    );
}
