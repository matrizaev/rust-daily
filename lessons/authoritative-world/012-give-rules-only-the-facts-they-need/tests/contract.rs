use rust_daily_lesson::*;
#[test]
fn contract() {
    let mut w = World::default();
    for id in [1, 2] {
        w.admit(
            ActorId(id),
            ActorSetup {
                controller: ControllerId(id),
                health: 10.try_into().unwrap(),
                position: Position { x: 0, y: 0 },
                attack_power: 3,
                armor: 4,
            },
        )
        .unwrap();
    }
    w.submit(ControllerId(1), Intent::Attack { target: ActorId(2) })
        .unwrap();
    assert_eq!(w.health(ActorId(2)), Some(10));
}
