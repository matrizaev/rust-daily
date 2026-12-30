use rust_daily_lesson::*;

#[test]
fn inventory_count_tracks_multiple_collections() {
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
    for id in [2, 3] {
        let target = ActorId(id);
        world
            .admit(
                target,
                ActorSetup {
                    controller: ControllerId(id),
                    ..setup
                },
            )
            .unwrap();
        world.advance(ATTACK_COOLDOWN).unwrap();
        world.submit(ctl, Intent::Attack { target }).unwrap();
        world.collect_loot(ctl, target).unwrap();
    }
    assert_eq!(
        world.observe(ctl, ActorId(2)).unwrap().own.inventory_items,
        2
    );
}
