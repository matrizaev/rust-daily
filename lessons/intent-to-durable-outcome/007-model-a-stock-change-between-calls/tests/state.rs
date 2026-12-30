pub use rust_daily_lesson::domain;

mod controlled_repository {
    include!("../src/infrastructure/controlled_repository.rs");
    #[test]
    fn stock_and_receipt_sequence_start_under_one_lock() {
        let repo = ControlledRepository::new(crate::domain::ItemId::new(1).unwrap(), 8, 4);
        {
            let state: &std::sync::Mutex<State> = &repo.state;
            let mut state = state.lock().unwrap();
            assert_eq!(
                (
                    state.available,
                    state.next_reservation_id,
                    state.commit_calls
                ),
                (4u32, 1i64, 0usize)
            );
            state.available = 2;
            state.commit_calls = 1;
        }
        assert_eq!(repo.current_available(), 2);
        assert_eq!(repo.commit_calls(), 1);
        assert_eq!(repo.observation().available(), 8);
    }
}
