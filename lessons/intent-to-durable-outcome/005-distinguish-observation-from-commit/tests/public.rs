use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use application::*;
    use domain::*;
    fn contract<R:ReservationRepository>(r:&R,id:ItemId,intent:ReservationIntent) {
        fn future<T>(_:impl std::future::Future<Output=Result<T,StorageFailure>>+Send){}
        future::<Option<InventoryObservation>>(r.observe(id));
        future::<CommitOutcome>(r.commit(intent));
    }
    assert_ne!(ReservationError::ItemNotFound, ReservationError::UnavailableAtCommit);
    assert_ne!(StorageFailure::Database,StorageFailure::CommitOutcomeUnknown);
}
