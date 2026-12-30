use rust_daily_lesson::*;
#[test]
fn contract() {
    use application::*;
    use domain::*;
    let item = ItemId::new(3).unwrap();
    let r = ReservationReceipt::new(
        ReservationId::new(1).unwrap(),
        item,
        Quantity::new(2).unwrap(),
    );
    assert!(matches!(
        CommitOutcome::Committed(r),
        CommitOutcome::Committed(_)
    ));
    let _ = ReservationError::PolicyRejected(PolicyRejection::ObservationMismatch);
    let _ = ReservationError::Storage(StorageFailure::Database);
}

#[test]
fn repository_bounds_and_corrupt_data_are_part_of_the_contract() {
    use application::*;
    fn require_shared<T: Send + Sync>() {}
    fn check_repository<R: ReservationRepository>() {
        require_shared::<R>();
    }
    let failure = StorageFailure::InvalidStoredData;
    assert_ne!(failure, StorageFailure::Database);
    assert_ne!(failure, StorageFailure::CommitOutcomeUnknown);
    let _ = CommitOutcome::UnavailableAtCommit;
}
