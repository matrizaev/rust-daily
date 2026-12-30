use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world = World::default();
    let ctl = ControllerId(10);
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
    let target = ActorId(2);
    world
        .admit(
            target,
            ActorSetup {
                controller: ControllerId(20),
                ..setup
            },
        )
        .unwrap();
    let input = TurnInput::Intent {
        controller: ctl,
        intent: Intent::Move { destination: p },
    };
    assert!(matches!(
        input.submit_to(&mut world),
        InputReport::Action(ActionReport { outcome: Ok(_), .. })
    ));
    let loot = TurnInput::Loot {
        controller: ctl,
        defeated: actor,
    };
    assert_eq!(
        loot.submit_to(&mut world),
        InputReport::Loot {
            controller: ctl,
            outcome: Err(LootError::TargetAlive)
        }
    );
    let unknown = ControllerId(99);
    let rejected = TurnInput::Intent {
        controller: unknown,
        intent: Intent::Attack { target },
    };
    assert_eq!(
        rejected.submit_to(&mut world),
        InputReport::Action(ActionReport {
            controller: unknown,
            outcome: Err(ActionError::UnknownController)
        })
    );
    let attack = TurnInput::Intent {
        controller: ctl,
        intent: Intent::Attack { target },
    };
    let InputReport::Action(report) = attack.submit_to(&mut world) else {
        panic!("missing action report")
    };
    assert_eq!(report.controller, ctl);
    assert!(matches!(
        report.outcome,
        Ok(ActionOutcome::Attack(AttackOutcome::Applied(_)))
    ));
    let loot = TurnInput::Loot {
        controller: ctl,
        defeated: target,
    };
    assert_eq!(
        loot.submit_to(&mut world),
        InputReport::Loot {
            controller: ctl,
            outcome: Ok(LootCollected {
                collector: actor,
                defeated: target,
                item: Item::Hide
            })
        }
    );
    assert_eq!(world.inventory(actor), Some([Item::Hide].as_slice()));
}
