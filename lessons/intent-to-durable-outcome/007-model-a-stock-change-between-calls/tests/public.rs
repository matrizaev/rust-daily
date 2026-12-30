use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use infrastructure::controlled_repository::ControlledRepository;
    let r = ControlledRepository::new(domain::ItemId::new(1).unwrap(), 12, 2);
    assert_eq!(r.current_available(), 2);
    assert_eq!(r.commit_calls(), 0);
}

#[test]
fn observations_keep_the_original_item_and_quantity() {
    use infrastructure::controlled_repository::ControlledRepository;
    fn shareable<T: Send + Sync>() {}
    shareable::<ControlledRepository>();
    for (id, seen, current) in [(7, 0, 8), (11, 4, 0)] {
        let item = domain::ItemId::new(id).unwrap();
        let repo = ControlledRepository::new(item, seen, current);
        assert_eq!(
            repo.observation(),
            domain::InventoryObservation::new(item, seen)
        );
        assert_eq!(repo.current_available(), current);
        assert_eq!(repo.commit_calls(), 0);
    }
}
