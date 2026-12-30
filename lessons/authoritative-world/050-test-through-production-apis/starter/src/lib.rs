use std::num::NonZeroU16;

mod world {
    use std::collections::{HashMap, hash_map::Entry};
    use std::time::Duration;

    use crate::combat::RollStream;
    use crate::{ActorId, ActorLife, ActorSetup, ControllerId, Item, Position};

    pub use observation::*;

    pub use attack::{AppliedAttack, AttackOutcome};
    pub use consequences::{CombatConsequence, CombatFact};
    pub use control::{ActionError, ActionOutcome, Intent};
    pub use loot::{LootCollected, LootError};
    pub use navigation::*;
    pub use time::{ATTACK_COOLDOWN, ClockOverflow};

    use time::Cooldown;

    struct Actor {
        generation: u64,
        route_revision: u64,
        controller: ControllerId,
        life: ActorLife,
        position: Position,
        attack_power: u16,
        armor: u16,
        cooldown: Cooldown,
        exposed: bool,
        inventory: Vec<Item>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AdmissionError {
        ActorAlreadyExists,
        ControllerAlreadyAssigned,
        GenerationExhausted,
    }

    #[derive(Default)]
    pub struct World {
        actors: HashMap<ActorId, Actor>,
        controllers: HashMap<ControllerId, ActorId>,
        time: Duration,
        rolls: RollStream,
        generation: u64,
    }

    impl World {
        pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> Result<(), AdmissionError> {
            let Entry::Vacant(slot) = self.actors.entry(id) else {
                return Err(AdmissionError::ActorAlreadyExists);
            };
            let Entry::Vacant(controller_slot) = self.controllers.entry(setup.controller) else {
                return Err(AdmissionError::ControllerAlreadyAssigned);
            };
            let generation = self
                .generation
                .checked_add(1)
                .ok_or(AdmissionError::GenerationExhausted)?;
            slot.insert(Actor {
                generation,
                route_revision: 0,
                controller: setup.controller,
                life: ActorLife::Alive {
                    health: setup.health,
                    potential_drop: setup.potential_drop,
                },
                position: setup.position,
                attack_power: setup.attack_power,
                armor: setup.armor,
                cooldown: Cooldown::default(),
                exposed: setup.exposed,
                inventory: Vec::new(),
            });
            controller_slot.insert(id);
            self.generation = generation;
            Ok(())
        }

        pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
            self.actor(id).map(|actor| actor.life)
        }

        pub fn health(&self, id: ActorId) -> Option<u16> {
            self.life_of(id).map(ActorLife::projected_health)
        }

        pub fn position(&self, id: ActorId) -> Option<Position> {
            self.actor(id).map(|actor| actor.position)
        }

        fn actor(&self, id: ActorId) -> Option<&Actor> {
            self.actors.get(&id)
        }

        fn actor_for(&self, controller: ControllerId) -> Option<ActorId> {
            self.controllers.get(&controller).copied()
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RemovalError {
        UnknownActor,
    }

    impl World {
        pub fn remove(&mut self, id: ActorId) -> Result<(), RemovalError> {
            let actor = self.actors.remove(&id).ok_or(RemovalError::UnknownActor)?;
            self.controllers.remove(&actor.controller);
            Ok(())
        }
    }

    impl Actor {
        fn bump_route_revision(&mut self) -> Option<u64> {
            let next = self.route_revision.checked_add(1)?;
            self.route_revision = next;
            Some(next)
        }

        fn relocate(&mut self, actor: ActorId, to: Position) -> Option<MovementOutcome> {
            let from = self.position;
            if to == from {
                return Some(MovementOutcome::Unchanged { actor });
            }
            self.bump_route_revision()?;
            self.position = to;
            Some(MovementOutcome::Moved { actor, from, to })
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MovementOutcome {
        Unchanged {
            actor: ActorId,
        },
        Moved {
            actor: ActorId,
            from: Position,
            to: Position,
        },
    }

    #[cfg(test)]
    mod domain_regression {
        use super::*;

        fn setup(id: u32) -> ActorSetup {
            ActorSetup {
                controller: ControllerId(id),
                health: 20.try_into().unwrap(),
                position: Position { x: 0, y: 0 },
                attack_power: 5,
                armor: 0,
                exposed: false,
                potential_drop: None,
            }
        }

        #[test]
        fn rejected_admissions_never_consume_a_generation_or_install_an_assignment() {
            let mut world = World {
                generation: u64::MAX - 2,
                ..World::default()
            };
            let actor = ActorId(1);
            let fresh = ActorId(2);
            world.admit(actor, setup(1)).unwrap();
            assert_eq!(world.actors[&actor].generation, u64::MAX - 1);
            assert_eq!(
                world.admit(actor, setup(2)),
                Err(AdmissionError::ActorAlreadyExists)
            );
            assert_eq!(
                world.admit(fresh, setup(1)),
                Err(AdmissionError::ControllerAlreadyAssigned)
            );
            assert_eq!(world.generation, u64::MAX - 1);
            assert_eq!(world.life_of(fresh), None);
            assert_eq!(world.actor_for(ControllerId(1)), Some(actor));
            assert_eq!(world.actor_for(ControllerId(2)), None);
            world.admit(fresh, setup(2)).unwrap();
            assert_eq!(world.actors[&fresh].generation, u64::MAX);
            assert_eq!(
                world.admit(ActorId(3), setup(3)),
                Err(AdmissionError::GenerationExhausted)
            );
            assert_eq!(world.generation, u64::MAX);
            assert_eq!(world.life_of(ActorId(3)), None);
            assert_eq!(world.actor_for(ControllerId(3)), None);
        }

        #[test]
        fn exhausted_revision_rejects_request_apply_and_move_without_mutating_the_actor() {
            let id = ActorId(1);
            let controller = ControllerId(1);
            let from = Position { x: 0, y: 0 };
            let mut world = World::default();
            world.admit(id, setup(1)).unwrap();
            let destination = Position { x: 1, y: 0 };
            world.actors.get_mut(&id).unwrap().route_revision = u64::MAX - 1;
            let result = world
                .create_route_request(controller, destination)
                .unwrap()
                .finish(vec![destination]);
            assert_eq!(
                world.create_route_request(controller, destination),
                Err(RouteRequestError::RevisionExhausted)
            );
            assert_eq!(
                world.apply_route(result),
                Err(RouteApplyError::RevisionExhausted)
            );
            assert_eq!(
                world.submit(
                    controller,
                    crate::Intent::Move {
                        destination: Position { x: 1, y: 0 }
                    }
                ),
                Err(ActionError::RevisionExhausted)
            );
            assert_eq!(world.position(id), Some(from));
            assert_eq!(world.actors[&id].route_revision, u64::MAX);
        }
    }

    #[cfg(test)]
    mod combat_regression {
        use std::num::NonZeroU16;
        use std::time::Duration;

        use super::{ActionError, World};
        use crate::{ActorId, ActorSetup, ControllerId, Intent, Position};

        #[test]
        fn rejected_preparation_preserves_installed_random_state() {
            let mut world = World::with_roll_seed(8);
            for id in [1, 2] {
                world
                    .admit(
                        ActorId(id),
                        ActorSetup {
                            controller: ControllerId(id),
                            position: Position { x: if id == 1 { 0 } else { 1 }, y: 0 },
                            health: NonZeroU16::new(100).unwrap(),
                            attack_power: 20,
                            armor: 0,
                            exposed: false,
                            potential_drop: None,
                        },
                    )
                    .unwrap();
            }
            world.advance(Duration::MAX).unwrap();
            let before = world.rolls.0;
            let intent = Intent::Attack { target: ActorId(2) };
            assert_eq!(
                world.submit(ControllerId(1), intent),
                Err(ActionError::ClockOverflow)
            );
            assert_eq!(world.health(ActorId(2)), Some(100));
            assert_eq!(world.rolls.0, before);
        }
    }

    mod attack {
        use std::num::NonZeroU16;

        use super::{ActionError, World};
        use crate::combat::LivingTarget;
        use crate::combat::RollStream;
        use crate::{ActorId, ActorLife, DamageFacts, Position, PostHitState, damage_amount};

        struct AttackFacts {
            source_alive: bool,
            target_life: Option<LivingTarget>,
            source_position: Position,
            target_position: Position,
        }

        impl World {
            pub(super) fn attack(
                &mut self,
                source: ActorId,
                target: ActorId,
            ) -> Result<AttackOutcome, ActionError> {
                if source == target {
                    return Err(ActionError::SelfTarget);
                }
                let now = self.now();
                let [attacker, defender] = self.actors.get_disjoint_mut([&source, &target]);
                let attacker = attacker.ok_or(ActionError::UnknownActor(source))?;
                let defender = defender.ok_or(ActionError::UnknownActor(target))?;
                let target_life = check_attack(AttackFacts {
                    source_alive: attacker.life.is_alive(),
                    target_life: defender.life.living_target(),
                    source_position: attacker.position,
                    target_position: defender.position,
                })?;
                if !attacker.cooldown.is_ready(now) {
                    return Err(ActionError::CoolingDown);
                }
                let power = attacker.attack_power;
                let facts = DamageFacts {
                    power,
                    armor: defender.armor,
                    exposed: defender.exposed,
                };
                let cooldown = super::Cooldown::after_attack(now).ok_or(ActionError::ClockOverflow)?;
                let damage = damage_amount(facts, self.rolls.next()).min(target_life.health().get());
                attacker.cooldown = cooldown;
                let Some(damage) = NonZeroU16::new(damage) else {
                    return Ok(AttackOutcome::Blocked);
                };
                let life_after = target_life.after_damage(damage);
                let target_state = match life_after {
                    ActorLife::Alive { health, .. } => PostHitState::Survived(health),
                    ActorLife::Dead { .. } => PostHitState::Defeated,
                };
                defender.life = life_after;
                Ok(AttackOutcome::Applied(AppliedAttack {
                    source,
                    target,
                    damage,
                    target_state,
                }))
            }
        }

        fn check_attack(facts: AttackFacts) -> Result<LivingTarget, ActionError> {
            if !facts.source_alive {
                return Err(ActionError::ActorDefeated);
            }
            let target_life = facts.target_life.ok_or(ActionError::TargetDefeated)?;
            if facts
                .source_position
                .manhattan_distance(facts.target_position)
                > 1
            {
                return Err(ActionError::OutOfRange);
            }
            Ok(target_life)
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum AttackOutcome {
            Blocked,
            Applied(AppliedAttack),
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct AppliedAttack {
            source: ActorId,
            target: ActorId,
            damage: NonZeroU16,
            target_state: PostHitState,
        }

        impl AppliedAttack {
            pub fn source(&self) -> ActorId {
                self.source
            }
            pub fn target(&self) -> ActorId {
                self.target
            }
            pub fn damage(&self) -> NonZeroU16 {
                self.damage
            }
            pub fn target_state(&self) -> PostHitState {
                self.target_state
            }
        }

        impl World {
            pub fn with_roll_seed(seed: u64) -> Self {
                Self {
                    rolls: RollStream(seed),
                    ..Self::default()
                }
            }
        }
    }

    mod consequences {
        use super::{AppliedAttack, AttackOutcome};
        use crate::{ActorId, PostHitState};

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct CombatConsequence(CombatFact);

        impl CombatConsequence {
            pub fn fact(self) -> CombatFact {
                self.0
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum CombatFact {
            DamageApplied { attack: AppliedAttack },
            Defeated { actor: ActorId },
        }

        impl AttackOutcome {
            fn damage_consequence(self) -> Option<CombatConsequence> {
                match self {
                    Self::Blocked => None,
                    Self::Applied(attack) => Some(CombatConsequence(CombatFact::DamageApplied { attack })),
                }
            }
        }

        impl AttackOutcome {
            fn defeat_consequence(self) -> Option<CombatConsequence> {
                match self {
                    Self::Applied(attack) if attack.target_state() == PostHitState::Defeated => {
                        Some(CombatConsequence(CombatFact::Defeated {
                            actor: attack.target(),
                        }))
                    }
                    _ => None,
                }
            }
        }

        impl AttackOutcome {
            pub fn consequences(self) -> impl Iterator<Item = CombatConsequence> {
                self.damage_consequence()
                    .into_iter()
                    .chain(self.defeat_consequence())
            }
        }
    }

    mod control {
        use super::{AttackOutcome, MovementOutcome, World};
        use crate::{ActorId, ControllerId, Position};

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Intent {
            Attack { target: ActorId },
            Move { destination: Position },
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum ActionError {
            UnknownActor(ActorId),
            UnknownController,
            ActorDefeated,
            TargetDefeated,
            SelfTarget,
            OutOfRange,
            CoolingDown,
            ClockOverflow,
            RevisionExhausted,
        }

        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum ActionOutcome {
            Attack(AttackOutcome),
            Movement(MovementOutcome),
        }

        impl World {
            fn move_actor(
                &mut self,
                id: ActorId,
                destination: Position,
            ) -> Result<MovementOutcome, ActionError> {
                let actor = self
                    .actors
                    .get_mut(&id)
                    .ok_or(ActionError::UnknownActor(id))?;
                if !actor.life.is_alive() {
                    return Err(ActionError::ActorDefeated);
                }
                actor
                    .relocate(id, destination)
                    .ok_or(ActionError::RevisionExhausted)
            }

            pub fn submit(
                &mut self,
                controller: ControllerId,
                intent: Intent,
            ) -> Result<ActionOutcome, ActionError> {
                let source = self
                    .actor_for(controller)
                    .ok_or(ActionError::UnknownController)?;
                self.execute_intent(source, intent)
            }

            fn execute_intent(
                &mut self,
                source: ActorId,
                intent: Intent,
            ) -> Result<ActionOutcome, ActionError> {
                match intent {
                    Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
                    Intent::Move { destination } => self
                        .move_actor(source, destination)
                        .map(ActionOutcome::Movement),
                }
            }
        }
    }

    mod loot {
        use super::World;
        use crate::{ActorId, ActorLife, ControllerId, Item};

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum LootError {
            UnknownController,
            UnknownCollector(ActorId),
            UnknownTarget(ActorId),
            CollectorDefeated,
            TargetAlive,
            OutOfRange,
            NoLoot,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct LootCollected {
            pub collector: ActorId,
            pub defeated: ActorId,
            pub item: Item,
        }

        impl World {
            pub fn inventory(&self, actor: ActorId) -> Option<&[Item]> {
                self.actors
                    .get(&actor)
                    .map(|actor| actor.inventory.as_slice())
            }

            fn claim_loot(
                &mut self,
                collector: ActorId,
                defeated: ActorId,
            ) -> Result<LootCollected, LootError> {
                // A living collector cannot also be the defeated target.
                if collector == defeated {
                    return match self.actors.get(&collector) {
                        Some(actor) if !actor.life.is_alive() => Err(LootError::CollectorDefeated),
                        Some(_) => Err(LootError::TargetAlive),
                        None => Err(LootError::UnknownCollector(collector)),
                    };
                }
                let [collector_actor, corpse] = self.actors.get_disjoint_mut([&collector, &defeated]);
                let collector_actor = collector_actor.ok_or(LootError::UnknownCollector(collector))?;
                if !collector_actor.life.is_alive() {
                    return Err(LootError::CollectorDefeated);
                }
                let corpse = corpse.ok_or(LootError::UnknownTarget(defeated))?;
                let ActorLife::Dead { loot } = &mut corpse.life else {
                    return Err(LootError::TargetAlive);
                };
                if collector_actor.position.manhattan_distance(corpse.position) > 1 {
                    return Err(LootError::OutOfRange);
                }
                let item = loot.take().ok_or(LootError::NoLoot)?;
                collector_actor.inventory.push(item);
                Ok(LootCollected {
                    collector,
                    defeated,
                    item,
                })
            }
        }

        impl World {
            pub fn collect_loot(
                &mut self,
                controller: ControllerId,
                defeated: ActorId,
            ) -> Result<LootCollected, LootError> {
                let collector = self
                    .actor_for(controller)
                    .ok_or(LootError::UnknownController)?;
                self.claim_loot(collector, defeated)
            }
        }
    }

    mod navigation {
        use super::World;
        use crate::{ActorId, ControllerId, MovementOutcome, Position};

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum RouteRequestError {
            UnknownController,
            UnknownActor,
            ActorDefeated,
            AlreadyThere,
            RevisionExhausted,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum RouteApplyError {
            UnknownActor,
            ActorDefeated,
            StaleLifetime,
            StaleRevision,
            InvalidPath,
            RevisionExhausted,
        }

        #[derive(Debug, PartialEq, Eq)]
        pub struct RouteRequest {
            actor: ActorId,
            generation: u64,
            revision: u64,
            origin: Position,
            destination: Position,
        }

        impl RouteRequest {
            pub fn actor(&self) -> ActorId {
                self.actor
            }
            pub fn origin(&self) -> Position {
                self.origin
            }
            pub fn destination(&self) -> Position {
                self.destination
            }

            pub fn finish(self, waypoints: Vec<Position>) -> RouteResult {
                RouteResult {
                    actor: self.actor,
                    generation: self.generation,
                    revision: self.revision,
                    origin: self.origin,
                    destination: self.destination,
                    waypoints,
                }
            }
        }

        #[derive(Debug, PartialEq, Eq)]
        pub struct RouteResult {
            actor: ActorId,
            generation: u64,
            revision: u64,
            origin: Position,
            destination: Position,
            waypoints: Vec<Position>,
        }

        impl World {
            pub fn create_route_request(
                &mut self,
                controller: ControllerId,
                destination: Position,
            ) -> Result<RouteRequest, RouteRequestError> {
                let id = self
                    .actor_for(controller)
                    .ok_or(RouteRequestError::UnknownController)?;
                let actor = self
                    .actors
                    .get_mut(&id)
                    .ok_or(RouteRequestError::UnknownActor)?;
                if !actor.life.is_alive() {
                    return Err(RouteRequestError::ActorDefeated);
                }
                if actor.position == destination {
                    return Err(RouteRequestError::AlreadyThere);
                }
                let revision = actor
                    .bump_route_revision()
                    .ok_or(RouteRequestError::RevisionExhausted)?;
                Ok(RouteRequest {
                    actor: id,
                    generation: actor.generation,
                    revision,
                    origin: actor.position,
                    destination,
                })
            }

            pub fn apply_route(&mut self, result: RouteResult) -> Result<MovementOutcome, RouteApplyError> {
                let actor = self
                    .actors
                    .get_mut(&result.actor)
                    .ok_or(RouteApplyError::UnknownActor)?;
                if actor.generation != result.generation {
                    return Err(RouteApplyError::StaleLifetime);
                }
                if !actor.life.is_alive() {
                    return Err(RouteApplyError::ActorDefeated);
                }
                if actor.route_revision != result.revision {
                    return Err(RouteApplyError::StaleRevision);
                }
                if !is_valid_route(result.origin, result.destination, &result.waypoints) {
                    return Err(RouteApplyError::InvalidPath);
                }
                actor
                    .relocate(result.actor, result.destination)
                    .ok_or(RouteApplyError::RevisionExhausted)
            }
        }

        fn is_valid_route(origin: Position, destination: Position, waypoints: &[Position]) -> bool {
            let mut previous = origin;
            for &point in waypoints {
                if previous == point || (previous.x != point.x && previous.y != point.y) {
                    return false;
                }
                previous = point;
            }
            previous == destination
        }
    }

    mod observation {
        use std::num::NonZeroU16;

        use crate::{ActorId, ActorLife, ControllerId, Position, World};

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum ObservationError {
            UnknownController,
            UnknownActor(ActorId),
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum ObservedLife {
            Alive(NonZeroU16),
            Dead,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Liveness {
            Alive,
            Dead,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct OwnActor {
            pub id: ActorId,
            pub position: Position,
            pub life: ObservedLife,
            pub inventory_items: usize,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct VisibleActor {
            pub id: ActorId,
            pub position: Position,
            pub liveness: Liveness,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Observation {
            pub own: OwnActor,
            pub target: VisibleActor,
        }

        impl World {
            pub fn observe(
                &self,
                controller: ControllerId,
                target: ActorId,
            ) -> Result<Observation, ObservationError> {
                let source = self
                    .actor_for(controller)
                    .ok_or(ObservationError::UnknownController)?;
                let own = self
                    .actor(source)
                    .ok_or(ObservationError::UnknownActor(source))?;
                let seen = self
                    .actor(target)
                    .ok_or(ObservationError::UnknownActor(target))?;
                Ok(Observation {
                    own: OwnActor {
                        id: source,
                        position: own.position,
                        inventory_items: own.inventory.len(),
                        life: match own.life {
                            ActorLife::Alive { health, .. } => ObservedLife::Alive(health),
                            ActorLife::Dead { .. } => ObservedLife::Dead,
                        },
                    },
                    target: VisibleActor {
                        id: target,
                        position: seen.position,
                        liveness: if seen.life.is_alive() {
                            Liveness::Alive
                        } else {
                            Liveness::Dead
                        },
                    },
                })
            }
        }
    }

    mod time {
        use std::time::Duration;

        use super::World;

        pub const ATTACK_COOLDOWN: Duration = Duration::from_secs(2);

        #[derive(Default)]
        pub(super) struct Cooldown {
            ready_at: Duration,
        }

        impl Cooldown {
            pub(super) fn is_ready(&self, now: Duration) -> bool {
                now >= self.ready_at
            }

            pub(super) fn after_attack(now: Duration) -> Option<Self> {
                let ready_at = now.checked_add(ATTACK_COOLDOWN)?;
                Some(Self { ready_at })
            }
        }

        impl World {
            pub fn advance(&mut self, elapsed: Duration) -> Result<(), ClockOverflow> {
                let next = self.now().checked_add(elapsed).ok_or(ClockOverflow)?;
                self.time = next;
                Ok(())
            }

            pub fn now(&self) -> Duration {
                self.time
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct ClockOverflow;
    }
}
pub use world::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActorId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ControllerId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

impl Position {
    pub fn manhattan_distance(self, other: Self) -> u32 {
        u32::from(self.x.abs_diff(other.x)) + u32::from(self.y.abs_diff(other.y))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActorSetup {
    pub controller: ControllerId,
    pub position: Position,
    pub health: NonZeroU16,
    pub attack_power: u16,
    pub armor: u16,
    pub exposed: bool,
    pub potential_drop: Option<Item>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    IronOre,
    Hide,
}

mod combat {
    use std::num::NonZeroU16;

    use crate::Item;

    #[derive(Debug, Clone, Copy)]
    pub struct DamageFacts {
        pub power: u16,
        pub armor: u16,
        pub exposed: bool,
    }

    /// Compute nominal damage before clamping at the target's remaining health.
    pub fn damage_amount(facts: DamageFacts, roll: AttackRoll) -> u16 {
        let after_armor = facts.power.saturating_sub(facts.armor);
        let modified = if facts.exposed {
            after_armor.saturating_add(after_armor / 2)
        } else {
            after_armor
        };
        match roll {
            AttackRoll::Normal => modified,
            AttackRoll::Critical => modified.saturating_mul(2),
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AttackRoll {
        Normal,
        Critical,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ActorLife {
        Alive {
            health: NonZeroU16,
            potential_drop: Option<Item>,
        },
        Dead {
            loot: Option<Item>,
        },
    }

    /// Historical state following an applied attack; it contains no loot data.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PostHitState {
        Survived(NonZeroU16),
        Defeated,
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) struct LivingTarget {
        health: NonZeroU16,
        potential_drop: Option<Item>,
    }

    impl LivingTarget {
        pub(crate) fn health(self) -> NonZeroU16 {
            self.health
        }

        pub(crate) fn after_damage(self, damage: NonZeroU16) -> ActorLife {
            let Self {
                health,
                potential_drop,
            } = self;
            match NonZeroU16::new(health.get().saturating_sub(damage.get())) {
                Some(health) => ActorLife::Alive {
                    health,
                    potential_drop,
                },
                None => ActorLife::Dead {
                    loot: potential_drop,
                },
            }
        }
    }

    impl ActorLife {
        pub(crate) fn living_target(self) -> Option<LivingTarget> {
            match self {
                Self::Alive {
                    health,
                    potential_drop,
                } => Some(LivingTarget {
                    health,
                    potential_drop,
                }),
                Self::Dead { .. } => None,
            }
        }

        pub fn is_alive(self) -> bool {
            matches!(self, Self::Alive { .. })
        }

        /// Numeric health for readers of the compatibility query or client view.
        pub fn projected_health(self) -> u16 {
            match self {
                Self::Alive { health, .. } => health.get(),
                Self::Dead { .. } => 0,
            }
        }
    }

    #[derive(Default)]
    pub(crate) struct RollStream(pub(crate) u64);

    impl RollStream {
        // Fixed generator for reproducible gameplay; not for security-sensitive randomness.
        pub(crate) fn next(&mut self) -> AttackRoll {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            if self.0 >> 62 == 3 {
                AttackRoll::Critical
            } else {
                AttackRoll::Normal
            }
        }
    }
}
pub use combat::*;

mod worker;
pub use worker::*;

mod publication {
    use crate::{ActorId, CombatConsequence, CombatFact, PostHitState};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ClientUpdate {
        Health { actor: ActorId, remaining: u16 },
        Defeated { actor: ActorId },
    }

    pub trait CombatProjection {
        fn render(&self, event: &CombatConsequence, output: &mut Vec<ClientUpdate>);
    }

    pub struct ClientProjection;

    impl CombatProjection for ClientProjection {
        fn render(&self, event: &CombatConsequence, output: &mut Vec<ClientUpdate>) {
            output.push(match event.fact() {
                CombatFact::DamageApplied { attack } => ClientUpdate::Health {
                    actor: attack.target(),
                    remaining: match attack.target_state() {
                        PostHitState::Survived(health) => health.get(),
                        PostHitState::Defeated => 0,
                    },
                },
                CombatFact::Defeated { actor } => ClientUpdate::Defeated { actor },
            });
        }
    }

    fn project_with<P: CombatProjection>(
        events: &[CombatConsequence],
        projection: P,
    ) -> Vec<ClientUpdate> {
        let mut output = Vec::with_capacity(events.len());
        for event in events {
            projection.render(event, &mut output);
        }
        output
    }

    pub fn project_combat(events: &[CombatConsequence]) -> Vec<ClientUpdate> {
        project_with(events, ClientProjection)
    }
}
pub use publication::*;

mod policy;
pub use policy::*;

#[cfg(test)]
mod replay {
    use super::*;

    fn run(seed: u64) -> Vec<ActionOutcome> {
        let mut world = World::with_roll_seed(seed);
        for id in [1, 2] {
            let setup = ActorSetup {
                controller: ControllerId(id),
                position: Position { x: if id == 1 { 0 } else { 1 }, y: 0 },
                health: 100.try_into().unwrap(),
                attack_power: 10,
                armor: 0,
                exposed: false,
                potential_drop: None,
            };
            world.admit(ActorId(id), setup).unwrap();
        }
        let attack = Intent::Attack { target: ActorId(2) };
        (0..2)
            .map(|_| {
                world.advance(ATTACK_COOLDOWN).unwrap();
                world.submit(ControllerId(1), attack).unwrap()
            })
            .collect()
    }

    #[test]
    fn replay_matches() {
        assert_eq!(run(1), run(1));
        assert_ne!(run(1), run(0));
    }
}

#[cfg(test)]
mod route_tests {
    use super::*;

    #[test]
    fn route_round_trip() {
        let mut world=World::default();
        let ctl=ControllerId(1);
        let actor=ActorId(1);
        let p=Position{x:0,y:0};
        let setup=ActorSetup{controller:ctl,position:p,health:20.try_into().unwrap(),attack_power:20,armor:0,exposed:false,potential_drop:Some(Item::Hide)};
        world.admit(actor,setup).unwrap();
        let to=Position{x:4,y:0};
        let invalid = world.create_route_request(ctl, to).unwrap().finish(vec![]);
        assert_eq!(world.apply_route(invalid).unwrap_err(), RouteApplyError::InvalidPath);
        assert_eq!(world.position(actor), Some(p));
        let request=world.create_route_request(ctl,to).unwrap();
        world.apply_route(request.finish(vec![to])).unwrap();
        assert_eq!(world.position(actor),Some(to));
    }
}

#[cfg(test)]
mod history {
    use super::*;

    #[test]
    fn hit_survives_removal() {
        let mut world=World::default();
        let ctl=ControllerId(1);
        let actor=ActorId(1);
        let p=Position{x:0,y:0};
        let setup=ActorSetup{controller:ctl,position:p,health:20.try_into().unwrap(),attack_power:20,armor:0,exposed:false,potential_drop:Some(Item::Hide)};
        world.admit(actor,setup).unwrap();
        world.admit(ActorId(2), ActorSetup{controller:ControllerId(2),..setup}).unwrap();
        let Ok(ActionOutcome::Attack(AttackOutcome::Applied(hit)))=world.submit(ctl,Intent::Attack{target:ActorId(2)}) else { panic!("expected hit") };
        world.remove(ActorId(2)).unwrap();
        assert_eq!(hit.damage().get(),20);
        assert_eq!(hit.target_state(),PostHitState::Defeated);
    }
}

#[cfg(test)]
mod privacy {
    use super::*;

    #[test]
    fn captured_count_is_detached() {
        let mut world=World::default();
        let ctl=ControllerId(1);
        let actor=ActorId(1);
        let p=Position{x:0,y:0};
        let setup=ActorSetup{controller:ctl,position:p,health:20.try_into().unwrap(),attack_power:20,armor:0,exposed:false,potential_drop:Some(Item::Hide)};
        world.admit(actor,setup).unwrap();
        world.admit(ActorId(2),ActorSetup{controller:ControllerId(2),..setup}).unwrap();
        let before=world.observe(ctl,ActorId(2)).unwrap();
        world.submit(ctl,Intent::Attack{target:ActorId(2)}).unwrap();
        world.collect_loot(ctl,ActorId(2)).unwrap();
        assert_eq!(before.own.inventory_items,0);
        assert_eq!(world.observe(ctl,ActorId(2)).unwrap().own.inventory_items,1);
    }
}

#[cfg(test)]
mod regression;
mod turn;
pub use turn::*;
