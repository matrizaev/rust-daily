use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world = World::default();
    let ctl = ControllerId(1);
    let actor = ActorId(1);
    let p = Position { x: 0, y: 0 };
    let setup = ActorSetup {
        controller: ctl,
        position: p,
        health: 20.try_into().unwrap(),
        attack_power: 20,
        armor: 0,
        exposed: false,
        potential_drop: Some(Item::Hide),
    };
    world.admit(actor, setup).unwrap();
    let ids = std::collections::BTreeSet::from([ActorId(2), actor]);
    assert_eq!(ids.first(), Some(&actor));
    let _ = World::with_roll_seed(42);
}

#[test]
fn replay_uses_the_seed_for_the_entire_sequence() {
    for (seed, health) in [(0, 80), (1, 70)] {
        let mut world = World::with_roll_seed(seed);
        for id in [1, 2] {
            let setup = ActorSetup {
                controller: ControllerId(id),
                position: Position { x: id as i16, y: 0 },
                health: 100.try_into().unwrap(),
                attack_power: 10,
                armor: 0,
                exposed: false,
                potential_drop: None,
            };
            world.admit(ActorId(id), setup).unwrap();
        }
        for _ in 0..2 {
            world.advance(ATTACK_COOLDOWN).unwrap();
            world
                .submit(ControllerId(1), Intent::Attack { target: ActorId(2) })
                .unwrap();
        }
        assert_eq!(world.health(ActorId(2)), Some(health));
    }
}
