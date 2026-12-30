use rust_daily_lesson::*;
#[test]
fn contract() {
    let id = ActorId(7);
    let _ = LootCollected {
        collector: id,
        defeated: ActorId(2),
        item: Item::Hide,
    };
    let _ = [
        LootError::UnknownController,
        LootError::UnknownCollector(id),
        LootError::UnknownTarget(id),
        LootError::CollectorDefeated,
        LootError::TargetAlive,
        LootError::OutOfRange,
        LootError::NoLoot,
    ];
    assert_eq!(World::default().inventory(id), None);
}
