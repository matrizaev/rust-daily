use rust_daily_lesson::*;
use std::time::Duration;

const PLAYER: ActorId = ActorId(1);
const BOT: ActorId = ActorId(2);
const TARGET: ActorId = ActorId(3);
const PLAYER_CTL: ControllerId = ControllerId(1);
const BOT_CTL: ControllerId = ControllerId(2);
const TARGET_CTL: ControllerId = ControllerId(3);
const ORIGIN: Position = Position { x: 0, y: 0 };
const NEAR: Position = Position { x: 1, y: 0 };
const FAR: Position = Position { x: 5, y: 0 };

fn attack(controller: ControllerId, target: ActorId) -> TurnInput {
    TurnInput::Intent {
        controller,
        intent: Intent::Attack { target },
    }
}

fn fixture() -> World {
    let mut world = World::default();
    for (id, controller, position) in [
        (PLAYER, PLAYER_CTL, FAR),
        (BOT, BOT_CTL, ORIGIN),
        (TARGET, TARGET_CTL, ORIGIN),
    ] {
        assert!(world.admit(
            id,
            ActorSetup {
                controller,
                position,
                health: 40.try_into().unwrap(),
                attack_power: 20,
                armor: 0,
                exposed: false,
                drop: (id == TARGET).then_some(Item::Hide),
            }
        ));
    }
    world
}

#[test]
fn turn_applies_routes_then_explicit_inputs_then_autonomous_policy() {
    let mut world = fixture();
    world
        .submit(PLAYER_CTL, Intent::Move { destination: NEAR })
        .unwrap();
    world
        .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
        .unwrap();
    world
        .submit(PLAYER_CTL, Intent::Move { destination: FAR })
        .unwrap();
    world.set_autonomous_target(BOT_CTL, PLAYER).unwrap();
    let old = world
        .request_route(PLAYER_CTL, ORIGIN)
        .unwrap()
        .finish(vec![ORIGIN]);
    let next = world
        .request_route(PLAYER_CTL, NEAR)
        .unwrap()
        .finish(vec![NEAR]);
    let result = run_turn(
        &mut world,
        ATTACK_COOLDOWN,
        [old, next],
        [
            attack(ControllerId(99), TARGET),
            attack(PLAYER_CTL, TARGET),
            TurnInput::Loot {
                controller: PLAYER_CTL,
                defeated: TARGET,
            },
            TurnInput::Intent {
                controller: PLAYER_CTL,
                intent: Intent::Move { destination: FAR },
            },
        ],
    )
    .unwrap();
    assert_eq!(world.now(), ATTACK_COOLDOWN);
    assert_eq!(
        result.routes,
        [
            Err(RouteError::StaleRevision),
            Ok(RouteApplied {
                actor: PLAYER,
                destination: NEAR
            })
        ]
    );
    assert_eq!(
        result.inputs,
        [
            InputReport::Action(ActionReport {
                controller: ControllerId(99),
                outcome: Err(ActionError::UnknownController)
            }),
            InputReport::Action(ActionReport {
                controller: PLAYER_CTL,
                outcome: Ok(ActionOutcome::Attack(AttackOutcome::Applied(vec![
                    CombatEvent::DamageApplied {
                        source: PLAYER,
                        target: TARGET,
                        damage: 20,
                        remaining_health: 0
                    },
                    CombatEvent::Defeated { actor: TARGET },
                ])))
            }),
            InputReport::Loot {
                controller: PLAYER_CTL,
                outcome: Ok(LootCollected {
                    collector: PLAYER,
                    defeated: TARGET,
                    item: Item::Hide
                })
            },
            InputReport::Action(ActionReport {
                controller: PLAYER_CTL,
                outcome: Ok(ActionOutcome::Moved {
                    actor: PLAYER,
                    destination: FAR
                })
            }),
        ]
    );
    assert!(result.autonomous.is_empty()); // Observe after the player moves out of range.
    assert_eq!(world.health(PLAYER), Some(40));
    assert_eq!(world.inventory(PLAYER), Some([Item::Hide].as_slice()));

    let next = world
        .request_route(PLAYER_CTL, NEAR)
        .unwrap()
        .finish(vec![NEAR]);
    let turn = run_turn(&mut world, Duration::ZERO, [next], []).unwrap();
    assert_eq!(turn.autonomous.len(), 1);
    assert_eq!(turn.autonomous[0].controller, BOT_CTL);
    assert!(turn.autonomous[0].outcome.is_ok());
    assert_eq!(world.health(PLAYER), Some(0)); // The third default-seed attack is critical.
}

#[test]
fn overflow_stops_the_turn_before_routes_or_inputs_change_the_world() {
    let mut world = fixture();
    world.advance(Duration::MAX).unwrap();
    let route = world
        .request_route(PLAYER_CTL, NEAR)
        .unwrap()
        .finish(vec![NEAR]);
    let result = run_turn(
        &mut world,
        Duration::from_nanos(1),
        [route],
        [attack(PLAYER_CTL, TARGET)],
    );
    assert_eq!(result, Err(ClockOverflow));
    assert_eq!(world.now(), Duration::MAX);
    assert_eq!(world.position(PLAYER), Some(FAR));
    assert_eq!(world.health(TARGET), Some(40));
}
