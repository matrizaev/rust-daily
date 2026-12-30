use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world = World::with_roll_seed(0);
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
    assert_eq!(world.now(), std::time::Duration::ZERO);
    assert_eq!(
        world.submit(ctl, Intent::Move { destination: p }),
        Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
            actor
        }))
    );
    let defeated = ActorId(9);
    world
        .admit(
            defeated,
            ActorSetup {
                controller: ControllerId(5),
                ..setup
            },
        )
        .unwrap();
    let attack = Intent::Attack { target: defeated };
    assert_eq!(
        world.submit(ControllerId(90), attack),
        Err(ActionError::UnknownController)
    );
    assert!(matches!(
        world.submit(ctl, attack),
        Ok(ActionOutcome::Attack(AttackOutcome::Applied(_)))
    ));
    assert_eq!(
        world.collect_loot(ctl, defeated),
        Ok(LootCollected {
            collector: actor,
            defeated,
            item: Item::Hide
        })
    );
    assert_eq!(world.inventory(actor), Some([Item::Hide].as_slice()));
    let to = Position { x: 1, y: 0 };
    assert_eq!(
        world.submit(ctl, Intent::Move { destination: to }),
        Ok(ActionOutcome::Movement(MovementOutcome::Moved {
            actor,
            from: p,
            to
        }))
    );
}
