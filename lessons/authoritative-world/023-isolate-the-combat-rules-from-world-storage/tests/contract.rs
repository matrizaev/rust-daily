mod world {
    use rust_daily_lesson::*;

    const PLAYER: ActorId = ActorId(1);
    const PLAYER_CTL: ControllerId = ControllerId(10);
    const TARGET_CTL: ControllerId = ControllerId(20);
    const TARGET: ActorId = ActorId(2);
    const ORIGIN: Position = Position { x: 0, y: 0 };
    const NEAR: Position = Position { x: 1, y: 0 };
    const FAR: Position = Position { x: 5, y: 0 };

    fn actor(
        controller: ControllerId,
        health: u16,
        attack_power: u16,
        position: Position,
    ) -> ActorSetup {
        ActorSetup {
            controller,
            health: health.try_into().unwrap(),
            attack_power,
            position,
            armor: 0,
            exposed: false,
            potential_drop: None,
        }
    }
    fn attack(
        world: &mut World,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<ActionOutcome, ActionError> {
        world.submit(controller, Intent::Attack { target })
    }

    fn relocate(
        world: &mut World,
        controller: ControllerId,
        destination: Position,
    ) -> Result<ActionOutcome, ActionError> {
        world.submit(controller, Intent::Move { destination })
    }

    #[test]
    fn duplicate_admission_preserves_the_live_actor() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        assert_eq!(
            world.admit(PLAYER, actor(TARGET_CTL, 40, 15, FAR)),
            Err(AdmissionError::ActorAlreadyExists)
        );
        assert_eq!(world.health(PLAYER), Some(100));
        assert_eq!(world.position(PLAYER), Some(ORIGIN));
    }

    #[test]
    fn assigned_actor_powers_the_hit_and_unassigned_controller_cannot_attack() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
            .unwrap();
        assert_eq!(
            world.admit(ActorId(3), actor(TARGET_CTL, 30, 99, NEAR)),
            Err(AdmissionError::ControllerAlreadyAssigned)
        );
        assert_eq!(
            attack(&mut world, ControllerId(99), PLAYER),
            Err(ActionError::UnknownController)
        );
        assert_eq!(world.health(PLAYER), Some(100));
        assert!(attack(&mut world, TARGET_CTL, PLAYER).is_ok());
        assert_eq!(world.health(PLAYER), Some(87));
    }

    #[test]
    fn only_the_assigned_living_actor_can_move() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 20, 10, NEAR))
            .unwrap();
        assert_eq!(
            relocate(&mut world, ControllerId(99), FAR),
            Err(ActionError::UnknownController)
        );
        assert_eq!(
            relocate(&mut world, PLAYER_CTL, ORIGIN),
            Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
                actor: PLAYER
            }))
        );
        assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
        assert_eq!(
            relocate(&mut world, TARGET_CTL, FAR),
            Err(ActionError::ActorDefeated)
        );
        assert_eq!(world.position(TARGET), Some(NEAR));
        let first = relocate(&mut world, PLAYER_CTL, FAR);
        relocate(&mut world, PLAYER_CTL, ORIGIN).unwrap();
        assert_eq!(
            first,
            Ok(ActionOutcome::Movement(MovementOutcome::Moved {
                actor: PLAYER,
                from: ORIGIN,
                to: FAR
            }))
        );
        assert_eq!(world.position(PLAYER), Some(ORIGIN));
    }

    #[test]
    fn observation_is_owned_and_reports_current_facts_at_capture_time() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
            .unwrap();
        let mut snapshot = world.observe(PLAYER_CTL, TARGET).unwrap();
        assert_eq!(
            snapshot.own,
            OwnActor {
                id: PLAYER,
                position: ORIGIN,
                life: ObservedLife::Alive(100.try_into().unwrap())
            }
        );
        assert_eq!(
            snapshot.target,
            VisibleActor {
                id: TARGET,
                position: NEAR,
                liveness: Liveness::Alive
            }
        );
        assert!(relocate(&mut world, TARGET_CTL, FAR).is_ok());
        snapshot.target.liveness = Liveness::Dead;
        assert_eq!(snapshot.target.position, NEAR);
        assert_eq!(snapshot.target.liveness, Liveness::Dead);
        assert_eq!(world.health(TARGET), Some(80));
        assert_eq!(
            world.observe(PLAYER_CTL, TARGET).unwrap().target.position,
            FAR
        );
        assert_eq!(
            world.observe(ControllerId(99), TARGET),
            Err(ObservationError::UnknownController)
        );
        assert_eq!(
            world.observe(PLAYER_CTL, ActorId(99)),
            Err(ObservationError::UnknownActor(ActorId(99)))
        );
    }

    #[test]
    fn a_policy_intent_and_a_player_intent_use_the_same_operation() {
        let scenario = || {
            let mut world = World::default();
            world
                .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
                .unwrap();
            world
                .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
                .unwrap();
            world
        };
        let mut policy_world = scenario();
        let mut manual_world = scenario();
        let chosen = Intent::Attack { target: TARGET };
        let observation = policy_world.observe(PLAYER_CTL, TARGET).unwrap();
        let proposal = decide_attack(&observation).unwrap();
        assert_eq!(proposal, chosen);
        assert_eq!(policy_world.health(TARGET), Some(80)); // Policy has not committed a hit.
        assert_eq!(
            policy_world.submit(ControllerId(99), proposal),
            Err(ActionError::UnknownController)
        );
        assert_eq!(policy_world.health(TARGET), Some(80));
        let manual = manual_world.submit(PLAYER_CTL, chosen);
        assert!(manual.is_ok());
        assert_eq!(policy_world.submit(PLAYER_CTL, proposal), manual);
        assert_eq!(policy_world.health(TARGET), manual_world.health(TARGET));
        assert_eq!(policy_world.health(TARGET), Some(60));
    }

    #[test]
    fn loot_is_an_independent_authorized_transfer() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(
                TARGET,
                ActorSetup {
                    potential_drop: Some(Item::Hide),
                    ..actor(TARGET_CTL, 20, 13, NEAR)
                },
            )
            .unwrap();
        assert_eq!(
            world.collect_loot(PLAYER_CTL, TARGET),
            Err(LootError::TargetAlive)
        );
        assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
        assert_eq!(
            world.life_of(TARGET),
            Some(ActorLife::Dead {
                loot: Some(Item::Hide)
            })
        );
        assert_eq!(world.inventory(PLAYER), Some([].as_slice()));
        assert_eq!(
            world.collect_loot(ControllerId(99), TARGET),
            Err(LootError::UnknownController)
        );
        assert_eq!(
            world.collect_loot(TARGET_CTL, TARGET),
            Err(LootError::CollectorDefeated)
        );
        assert!(relocate(&mut world, PLAYER_CTL, FAR).is_ok());
        assert_eq!(
            world.collect_loot(PLAYER_CTL, TARGET),
            Err(LootError::OutOfRange)
        );
        assert_eq!(world.health(TARGET), Some(0));
        assert!(relocate(&mut world, PLAYER_CTL, ORIGIN).is_ok());
        assert_eq!(
            world.collect_loot(PLAYER_CTL, TARGET),
            Ok(LootCollected {
                collector: PLAYER,
                defeated: TARGET,
                item: Item::Hide
            })
        );
        assert_eq!(
            world.collect_loot(PLAYER_CTL, TARGET),
            Err(LootError::NoLoot)
        );
        assert_eq!(world.inventory(PLAYER), Some([Item::Hide].as_slice()));
    }

    #[test]
    fn defeated_participants_remain_observable() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 20, 13, NEAR))
            .unwrap();
        world
            .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
            .unwrap();
        assert_eq!(
            world.observe(PLAYER_CTL, TARGET).unwrap().target.liveness,
            Liveness::Dead
        );
        assert_eq!(
            world.observe(TARGET_CTL, PLAYER).unwrap().own.life,
            ObservedLife::Dead
        );
    }
}
mod combat {
    use rust_daily_lesson::*;
    use std::time::Duration;

    const PLAYER: ActorId = ActorId(1);
    const PLAYER_CTL: ControllerId = ControllerId(10);
    const TARGET_CTL: ControllerId = ControllerId(20);
    const TARGET: ActorId = ActorId(2);
    const ORIGIN: Position = Position { x: 0, y: 0 };
    const NEAR: Position = Position { x: 1, y: 0 };
    const FAR: Position = Position { x: 5, y: 0 };

    fn actor(
        controller: ControllerId,
        health: u16,
        attack_power: u16,
        position: Position,
    ) -> ActorSetup {
        ActorSetup {
            controller,
            health: health.try_into().unwrap(),
            attack_power,
            position,
            armor: 0,
            exposed: false,
            potential_drop: None,
        }
    }
    fn attack(
        world: &mut World,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<ActionOutcome, ActionError> {
        world.submit(controller, Intent::Attack { target })
    }

    fn relocate(
        world: &mut World,
        controller: ControllerId,
        destination: Position,
    ) -> Result<ActionOutcome, ActionError> {
        world.submit(controller, Intent::Move { destination })
    }

    #[test]
    fn attack_eligibility_uses_current_living_participants_and_range() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world.admit(TARGET, actor(TARGET_CTL, 20, 13, FAR)).unwrap();
        assert_eq!(
            attack(&mut world, PLAYER_CTL, PLAYER),
            Err(ActionError::SelfTarget)
        );
        assert_eq!(
            attack(&mut world, PLAYER_CTL, TARGET),
            Err(ActionError::OutOfRange)
        );
        assert_eq!(world.health(TARGET), Some(20));
        assert!(relocate(&mut world, TARGET_CTL, NEAR).is_ok());
        assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
        assert_eq!(
            attack(&mut world, PLAYER_CTL, TARGET),
            Err(ActionError::TargetDefeated)
        );
        assert_eq!(
            attack(&mut world, TARGET_CTL, PLAYER),
            Err(ActionError::ActorDefeated)
        );
        assert_eq!(world.health(PLAYER), Some(100));
    }

    #[test]
    fn rejection_block_and_capped_damage_are_distinct() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(
                TARGET,
                ActorSetup {
                    armor: 20,
                    ..actor(TARGET_CTL, 12, 13, NEAR)
                },
            )
            .unwrap();
        assert_eq!(
            attack(&mut world, PLAYER_CTL, TARGET),
            Ok(ActionOutcome::Attack(AttackOutcome::Blocked))
        );
        assert_eq!(world.health(TARGET), Some(12));
        assert_eq!(
            attack(&mut world, PLAYER_CTL, PLAYER),
            Err(ActionError::SelfTarget)
        );
        world
            .admit(ActorId(3), actor(ControllerId(30), 12, 25, ORIGIN))
            .unwrap();
        for (amount, target_state) in [
            (5, PostHitState::Survived(7.try_into().unwrap())),
            (5, PostHitState::Survived(2.try_into().unwrap())),
            (2, PostHitState::Defeated),
        ] {
            let ActionOutcome::Attack(AttackOutcome::Applied(hit)) =
                attack(&mut world, ControllerId(30), TARGET).unwrap()
            else {
                panic!("expected an applied attack");
            };
            assert_eq!(hit.source(), ActorId(3));
            assert_eq!(hit.target(), TARGET);
            assert_eq!(hit.damage().get(), amount);
            assert_eq!(hit.target_state(), target_state);
            world.advance(ATTACK_COOLDOWN).unwrap();
        }
        assert_eq!(world.life_of(TARGET), Some(ActorLife::Dead { loot: None }));
    }

    #[test]
    fn exposure_adds_half_only_after_armor_and_cannot_wrap() {
        for (power, armor, expected) in [(21, 8, 19), (10, 20, 0), (u16::MAX, 0, u16::MAX)] {
            assert_eq!(
                damage_amount(DamageFacts {
                    power,
                    armor,
                    exposed: true
                }),
                expected
            );
        }
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 21, ORIGIN))
            .unwrap();
        world
            .admit(
                TARGET,
                ActorSetup {
                    armor: 8,
                    exposed: true,
                    ..actor(TARGET_CTL, 80, 13, NEAR)
                },
            )
            .unwrap();
        assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
        assert_eq!(world.health(TARGET), Some(61));
    }

    #[test]
    fn a_cooldown_is_ready_at_the_exact_deadline_but_not_one_nanosecond_before() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
            .unwrap();
        let start = Duration::from_nanos(67);
        let hit = Intent::Attack { target: TARGET };
        world.advance(start).unwrap();
        assert!(world.submit(PLAYER_CTL, hit).is_ok());
        world
            .advance(ATTACK_COOLDOWN - Duration::from_nanos(1))
            .unwrap();
        assert_eq!(world.submit(PLAYER_CTL, hit), Err(ActionError::CoolingDown));
        world.advance(Duration::from_nanos(1)).unwrap();
        assert!(world.submit(PLAYER_CTL, hit).is_ok());
    }

    #[test]
    fn elapsed_time_is_monotonic_and_clock_overflow_is_atomic() {
        let mut world = World::default();
        world.advance(Duration::from_secs(9)).unwrap();
        world.advance(Duration::ZERO).unwrap();
        world.advance(Duration::from_secs(1)).unwrap();
        assert_eq!(world.now(), Duration::from_secs(10));
        assert_eq!(world.advance(Duration::MAX), Err(ClockOverflow));
        assert_eq!(world.now(), Duration::from_secs(10));
    }
}
