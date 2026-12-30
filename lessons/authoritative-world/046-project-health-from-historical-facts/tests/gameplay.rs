mod world {
    use rust_daily_lesson::*;
    use std::collections::BTreeMap;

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
    fn autonomous_actions_are_ordered_and_use_fresh_observations() {
        const TARGET_ID: ActorId = ActorId(9);

        fn scenario(admission: [u32; 4]) -> World {
            let mut world = World::default();
            for id in admission {
                // Actor order differs from controller order; the third controller must not act.
                let (controller, health) = if id == 9 { (9, 35) } else { (4 - id, 100) };
                world
                    .admit(
                        ActorId(id),
                        actor(ControllerId(controller), health, 20, ORIGIN),
                    )
                    .unwrap();
            }
            world
        }

        let mut manual = scenario([1, 2, 3, 9]);
        let expected: Vec<_> = [ControllerId(1), ControllerId(2)]
            .into_iter()
            .map(|controller| {
                let outcome = manual.submit(controller, Intent::Attack { target: TARGET_ID });
                assert!(outcome.is_ok());
                AutonomousReport::Action(ActionReport {
                    controller,
                    outcome,
                })
            })
            .collect();
        assert_eq!(manual.health(TARGET_ID), Some(0));

        for admission in [[1, 2, 3, 9], [9, 3, 2, 1], [3, 9, 1, 2]] {
            for insertion in [[3, 1, 2], [2, 3, 1], [1, 2, 3]] {
                let mut world = scenario(admission);
                let mut roster = BTreeMap::new();
                for id in insertion {
                    roster.insert(ControllerId(id), TARGET_ID);
                }
                assert_eq!(run_autonomous_pass(&mut world, &roster), expected);
                assert_eq!(world.health(TARGET_ID), manual.health(TARGET_ID));
            }
        }
    }

    #[test]
    fn removal_invalidates_submissions_but_does_not_edit_the_host_roster() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
            .unwrap();
        let mut roster = BTreeMap::from([(PLAYER_CTL, TARGET), (TARGET_CTL, PLAYER)]);
        world.remove(TARGET).unwrap();
        assert_eq!(
            world.submit(TARGET_CTL, Intent::Attack { target: PLAYER }),
            Err(ActionError::UnknownController)
        );
        assert_eq!(world.health(PLAYER), Some(100));
        assert_eq!(
            run_autonomous_pass(&mut world, &roster),
            [
                AutonomousReport::ObservationRejected {
                    controller: PLAYER_CTL,
                    error: ObservationError::UnknownActor(TARGET)
                },
                AutonomousReport::ObservationRejected {
                    controller: TARGET_CTL,
                    error: ObservationError::UnknownController
                },
            ]
        );
        // The host retires both the old target and the removed controller's scheduling entry.
        assert_eq!(roster.remove(&PLAYER_CTL), Some(TARGET));
        assert_eq!(roster.remove(&TARGET_CTL), Some(PLAYER));
        world
            .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
            .unwrap();
        assert!(run_autonomous_pass(&mut world, &roster).is_empty());
    }

    #[test]
    fn the_pass_reports_observation_and_submission_rejections_in_controller_order() {
        let mut world = World::default();
        let missing_target = ActorId(99);
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
            .unwrap();
        let unknown_controller = ControllerId(0);

        assert!(run_autonomous_pass(&mut world, &BTreeMap::new()).is_empty());
        world
            .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
            .unwrap();
        let roster = BTreeMap::from([
            (unknown_controller, TARGET),
            (TARGET_CTL, missing_target),
            (PLAYER_CTL, TARGET),
        ]);
        assert_eq!(
            run_autonomous_pass(&mut world, &roster),
            [
                AutonomousReport::ObservationRejected {
                    controller: unknown_controller,
                    error: ObservationError::UnknownController
                },
                AutonomousReport::Action(ActionReport {
                    controller: PLAYER_CTL,
                    outcome: Err(ActionError::CoolingDown)
                }),
                AutonomousReport::ObservationRejected {
                    controller: TARGET_CTL,
                    error: ObservationError::UnknownActor(missing_target)
                },
            ]
        );
        assert_eq!(world.health(TARGET), Some(60));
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
    fn elapsed_time_is_monotonic_and_clock_overflow_is_atomic() {
        let mut world = World::default();
        world.advance(Duration::from_secs(9)).unwrap();
        world.advance(Duration::ZERO).unwrap();
        world.advance(Duration::from_secs(1)).unwrap();
        assert_eq!(world.now(), Duration::from_secs(10));
        assert_eq!(world.advance(Duration::MAX), Err(ClockOverflow));
        assert_eq!(world.now(), Duration::from_secs(10));
    }

    #[test]
    fn critical_rolls_are_explicit_and_reproducible() {
        let facts = DamageFacts {
            power: 21,
            armor: 8,
            exposed: true,
        };
        assert_eq!(damage_amount(facts, AttackRoll::Normal), 19);
        assert_eq!(damage_amount(facts, AttackRoll::Critical), 38);
        assert_eq!(
            damage_amount(
                DamageFacts {
                    power: 3,
                    armor: 4,
                    exposed: true
                },
                AttackRoll::Critical
            ),
            0
        );
        assert_eq!(
            damage_amount(
                DamageFacts {
                    power: u16::MAX,
                    armor: 0,
                    exposed: false
                },
                AttackRoll::Critical
            ),
            u16::MAX
        );
        fn first_attack(seed: u64) -> (ActionOutcome, u16) {
            let mut world = World::with_roll_seed(seed);
            world
                .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
                .unwrap();
            world
                .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
                .unwrap();
            let hit = attack(&mut world, PLAYER_CTL, TARGET).unwrap();
            (hit, world.health(TARGET).unwrap())
        }
        assert_eq!(first_attack(0).1, 60);
        let first = first_attack(8);
        assert_eq!(first.1, 40);
        assert_eq!(first, first_attack(8));
    }

    #[test]
    fn a_legal_blocked_attack_spends_a_roll_and_starts_the_cooldown() {
        let mut world = World::with_roll_seed(1); // Normal, then critical.
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
            .unwrap();
        world
            .admit(
                TARGET,
                ActorSetup {
                    armor: 20,
                    ..actor(TARGET_CTL, 100, 10, NEAR)
                },
            )
            .unwrap();
        let other = ActorId(3);
        world
            .admit(other, actor(ControllerId(30), 100, 10, NEAR))
            .unwrap();
        assert_eq!(
            attack(&mut world, PLAYER_CTL, TARGET),
            Ok(ActionOutcome::Attack(AttackOutcome::Blocked))
        );
        let follow_up = Intent::Attack { target: other };
        assert_eq!(
            world.submit(PLAYER_CTL, follow_up),
            Err(ActionError::CoolingDown)
        );
        world.advance(ATTACK_COOLDOWN).unwrap();
        assert!(world.submit(PLAYER_CTL, follow_up).is_ok());
        assert_eq!(world.health(other), Some(60));
        assert_eq!(
            world.life_of(TARGET),
            Some(ActorLife::Alive {
                health: 100.try_into().unwrap(),
                potential_drop: None
            })
        );
    }

    #[test]
    fn each_committed_attack_owns_its_history() {
        let mut world = World::default();
        world
            .admit(PLAYER, actor(PLAYER_CTL, 100, 30, ORIGIN))
            .unwrap();
        world
            .admit(TARGET, actor(TARGET_CTL, 100, 20, NEAR))
            .unwrap();
        let hit = Intent::Attack { target: TARGET };
        let ActionOutcome::Attack(first) = world.submit(PLAYER_CTL, hit).unwrap() else {
            panic!("expected combat");
        };
        world.advance(ATTACK_COOLDOWN).unwrap();
        let ActionOutcome::Attack(second) = world.submit(PLAYER_CTL, hit).unwrap() else {
            panic!("expected combat");
        };
        assert_eq!(world.health(TARGET), Some(40));
        world.remove(TARGET).unwrap();
        assert_eq!(world.health(TARGET), None);
        for (outcome, health) in [(first, 70), (second, 40)] {
            let AttackOutcome::Applied(hit) = outcome else {
                panic!("expected a committed hit");
            };
            assert_eq!(hit.source(), PLAYER);
            assert_eq!(hit.target(), TARGET);
            assert_eq!(hit.damage().get(), 30);
            assert_eq!(
                hit.target_state(),
                PostHitState::Survived(health.try_into().unwrap())
            );
        }
        let events: Vec<_> = [first, second]
            .into_iter()
            .flat_map(AttackOutcome::damage_consequence)
            .collect();
        let mut rendered = Vec::new();
        for event in &events {
            CombatProjection::render(&ClientProjection, event, &mut rendered);
        }
        assert_eq!(rendered, project_combat(&events));
        assert_eq!(
            project_combat(&events),
            [
                ClientUpdate::Health {
                    actor: TARGET,
                    remaining: 70
                },
                ClientUpdate::Health {
                    actor: TARGET,
                    remaining: 40
                },
            ]
        );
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
}
