# Rust Daily Arc Specification: The Authoritative World

- **Arc:** `authoritative-world` · architecture · standard library only
- **Placement:** 110–140, immediately after `intent-to-durable-outcome`
- **Schedule:** December 1–31, 2026 (arc day equals calendar day; not a release lock)
- **Entry:** Day 1 requires no prior Rust Daily lessons or concept progress.
  Learners can open it from the curriculum at any time or from the home banner
  during December 2026.
- **Audience:** experienced Rust developers; 5–10 minutes per lesson
- **Source:** [`lessons/authoritative-world/`](../lessons/authoritative-world/)
- **Brief:** [December Advent Arc](december-advent-arc.md)

## Final runtime contract

`World` uniquely owns admitted actors, assignments, simulation time and combat
rolls. Its `HashMap<ControllerId, ActorId>` binds one controller to one actor
for that lifetime. `submit(controller, intent)` resolves that assignment and
calls private mechanics. It does not know whether a human, bot, or creature
chose the intent. A `ControllerId` identifies a controller; it is not an
authentication credential. The trusted host must bind each caller or session
to the identity it is allowed to use.

The host owns policy targets in a separate `BTreeMap<ControllerId, ActorId>`.
An idle controller has no entry. Removing an actor removes its world
assignment, not any host entries. The host must retire removed controllers
and stale targets, especially before a numerical `ActorId` is reused.
Navigation separately validates actor lifetimes with generation stamps; the
policy roster does not carry those stamps.

Day 1 stores `NonZeroU16` health directly. Combat introduces
`ActorLife::Alive(NonZeroU16)` and `Dead`. When loot arrives, the variants become
`Alive { health, potential_drop }` and `Dead { loot }`. A surviving hit preserves
its potential drop. A lethal hit makes the drop available in the same
transition. A separate authorized collection request checks range and takes
that single item, and failed or repeated requests cannot consume it. A corpse
with no item uses `None`, regardless of whether it ever had one. The numeric
`World::health` query projects death to zero; gameplay never checks that number.

Positions are on an unobstructed integer grid. Melee and loot use Manhattan
reach one. Combat checks both participants, reach and the absolute readiness
deadline. Base damage minus armor (floor zero) is increased by half if exposed
(round down), then doubled on a critical roll. The final amount is capped at
living health. Prepare the deadline before drawing, since it does not depend
on the roll. Rejected attacks change neither gameplay state nor the stream;
a legal block preserves life but still consumes a roll and installs cooldown.
Eligibility extracts a `LivingTarget` before the draw. Its pure transition
takes positive damage and carries the potential drop into the resulting life;
there is no damage operation on `Dead`.
The seeded stream is deterministic, not cryptographic.

An attack returns `Err`, `Blocked`, or a private-field `AppliedAttack` with
source, target, positive actual damage, and `PostHitState::Survived(NonZeroU16)`
or `Defeated`. That state is historical, not a full actor or loot snapshot.
One mapping on the outcome derives opaque `CombatConsequence` values: no
facts for a block, one `DamageApplied` for a hit, and exactly one subsequent
`Defeated` for a lethal hit. Consumers can inspect `CombatFact`, but cannot
seal arbitrary facts as committed consequences. The client renders the event
sequence without reading World or inferring defeat from display health.

`OwnActor` contains detached `ObservedLife` and, when needed, an inventory
count. `VisibleActor` contains identity, position and `Liveness` only. Neither
contains authoritative loot state. `run_autonomous_pass` borrows the host
roster and iterates it in controller order. For each entry it calls
`World::observe`, invokes pure policy, and sends any proposal through
`World::submit` before looking at the next entry. It reports observation
rejections separately from attempted actions, including stale targets or
removed controller assignments. A policy that proposes nothing emits no report.

Direct movement and accepted route results use the same authority-owned
relocation. `Unchanged { actor }` preserves position and navigation revision;
`Moved { actor, from, to }` records the committed endpoints and invalidates
older work. Rejection does not change either position or revision. Route
requests pass owned origin, destination and stamp to a worker. The
one-slot deferred mailbox returns the original request on refusal. The world
checks lifetime, life, revision and route shape before applying a result.
Asking for a route to the current position is `AlreadyThere`: there is no work
to submit, even though a direct move to that position succeeds unchanged.
Routes are immediate relocations, not continuous travel or real pathfinding.

The final application turn takes the host roster explicitly. It advances time
once by a checked nonnegative duration, applies completed routes, submits
explicit inputs, and runs `run_autonomous_pass`.
It returns reports in those phase orders, not client messages. Clock overflow
stops the whole turn before work; individual rejections do not undo other
commits.

| Host entry point | Contract |
| --- | --- |
| `World::admit`, `World::remove` | `AdmissionError` and `RemovalError` report strict command rejections. Admission prepares vacant entries and, when applicable, a checked generation before committing either registry write. |
| `World::submit`, `World::collect_loot` | Resolve the same controller assignment for any caller and report a missing assignment through `ActionError` or `LootError`; commit independently. |
| `World::observe`, `run_autonomous_pass` | Read scoped facts via `ObservationError`; schedule host-owned targets and submit each proposed intent through the public API. |
| `World::create_route_request`, `dispatch_route`, `World::apply_route` | Capture owned work and advance its revision, offer it to a worker, and validate and apply the result, respectively. `RequestRejected` carries the creation error; `WorkerRejected` carries the original request. |
| `World::advance`, `run_turn` | Drive monotonic gameplay time and coordinate a full turn. |
| `AttackOutcome::consequences`, `project_combat` | Derive ordered facts and project them without access to the world. |

## Relationship to earlier arcs and Rustshire

Unlike Asteroids, the question here is who may issue an intent and what survives
an authority boundary. Unlike the transfer and SQLite arcs, the final authority
is an in-memory simulation; deferred work is only a proposal when it returns.
The arc borrows Rustshire's single writer, policy/mechanics split, rule facts,
monotonic driver time, preservation of randomness on rejection, actor stamps
and post-commit semantic publication. Unlike Rustshire's more involved combat
preparation, this attack can run its last fallible check before drawing; it
does not need a staged copy of the stream. The arc leaves out Rustshire's
threads, native protocols, terrain, geometry lifetime management, persistence,
egress queues and recovery systems. The only worker port is for genuinely
different composition choices.

## Snapshot and validation conventions

Day 1 starts with an empty runtime: the crate root declares the world module,
and the editable module contains only a comment. Learners build actor admission
and a health query first, then add controller-bound attacks, movement,
observations, and autonomous policy. Day 31 composes the completed turn; it
does not supply a separate finished project.

Each day ships one editable Rust file, supporting modules and public tests.
The [learner complexity audit](authoritative-world-learner-complexity-audit.md)
records the edit size and minimum reading path for each lesson.
Lessons 111 and 112 introduce `submit_attack` and `submit_move`. Lesson 115
replaces attack-specific submission with `submit`, lesson 117 preserves the
separate movement entry point while making attack submission return committed
facts, and lesson 118 folds movement into `submit`. The world supplies the
attack-only `Intent` in lesson 114 and moves it to `world/control.rs` beside
submission in lesson 115. Policy imports the public vocabulary; lesson 118
adds `Intent::Move`. Every controller uses `submit`; only its private
`execute_intent` dispatches to actor-addressed `attack` and `move_actor`.
Lesson 115 moves the
observation implementation under `world` so it can borrow stored actor state
without exposing internal lookup methods to application code. Lesson 127 adds
ordered scheduling to `src/policy.rs`; lesson 140 places the supplied
scheduler next to turn composition in `src/turn.rs`.

The lifecycle transition is supplied context. It starts in `world/life.rs`,
expands to include loot in lesson 120, and moves to pure `combat.rs` in lesson
125. Movement and scoped observations enter at their first use (lessons 112
and 113). Lesson 117 introduces the structured attack result and lesson 118
unifies movement and attack submission. In lesson 134 the learner captures the public history from the same
lifecycle transition the attack commits. In lesson 136 the learner removes the
client's legacy defeat inference so only the combat-derived consequence can
produce that notification.
As the runtime grows, `world.rs` keeps the actor registry and lifecycle;
controller execution, attacks, committed consequence mapping, loot, time, and
navigation use separate world modules. Pure combat math, observations, worker
composition, publication, and the final turn also stay in their own files.
The starter and solution have the
same module layout, so the reference hint reveals only the edited file.

Public tests are grouped by responsibility once the initial suite grows.
Each snapshot keeps tests for the current exercise and relevant earlier
contracts rather than carrying forward every introductory example. The final
snapshot has separate gameplay, navigation, and turn suites and stays within
the existing 16-file runner limit. The turn suite varies actor and target-roster
insertion order independently, compares complete reports against explicit
submissions, and checks that the third controller does not act on a defeated
target.

When supplied mechanics or an API change between snapshots, the scenario or
task names the change and the supporting entry point. Day 138 edits a
unit-test module under `src/`
(the runner reserves `tests/` for read-only tests); a focused structural rule
rejects the legacy direct actor-state setup. Type-level restrictions use
compile-fail cases where appropriate; ownership of work is also tested positively
by keeping a request across world mutation and drop.

## Lesson sequence

### I · Ownership and authority

| Dec | Order | Lesson | Primary concept | Editable artifact | Level | Min |
| --: | --: | --- | --- | --- | --- | --: |
| 1 | 110 | One authoritative owner | `world-state-ownership` | `src/world.rs` | easy | 7 |
| 2 | 111 | Commands without self-appointed authority | `controller-assignment-authority` | `src/world.rs` | medium | 9 |
| 3 | 112 | Expose capabilities, not internals | `world-mutation-capabilities` | `src/world.rs` | easy | 7 |
| 4 | 113 | Read-only observations | `controller-observation` | `src/observation.rs` | easy | 6 |
| 5 | 114 | Separate policy from mechanics | `intent-pure-policy` | `src/policy.rs` | medium | 7 |
| 6 | 115 | Unify actor execution | `shared-intent-execution` | `src/world/control.rs` | medium | 8 |

### II · Mechanics and composition

| Dec | Order | Lesson | Primary concept | Editable artifact | Level | Min |
| --: | --: | --- | --- | --- | --- | --: |
| 7 | 116 | Give rules only the facts they need | `rule-fact-boundaries` | `src/world/attack.rs` | medium | 7 |
| 8 | 117 | Model committed attack outcomes | `pure-damage-calculation` | `src/world/attack.rs` | medium | 8 |
| 9 | 118 | Unify action submission | `semantic-no-change` | `src/world/control.rs` | medium | 8 |
| 10 | 119 | Compose independent modifiers | `ordered-damage-modifiers` | `src/world/attack.rs` | medium | 7 |
| 11 | 120 | Keep independent operations independent | `independent-gameplay-operations` | `src/world/control.rs` | medium | 7 |
| 12 | 121 | Express consequences as values | `world-semantic-consequences` | `src/world/consequences.rs` | medium | 8 |

### III · Time and determinism

| Dec | Order | Lesson | Primary concept | Editable artifact | Level | Min |
| --: | --: | --- | --- | --- | --- | --: |
| 13 | 122 | Time is an input | `explicit-simulation-time` | `src/world/time.rs` | easy | 6 |
| 14 | 123 | Model deadlines rather than counters | `cooldown-deadline` | `src/world/time.rs` | easy | 6 |
| 15 | 124 | Monotonic versus wall-clock time | `monotonic-simulation-clock` | `src/world/time.rs` | medium | 7 |
| 16 | 125 | Randomness is a dependency | `injected-gameplay-randomness` | `src/combat.rs` | medium | 7 |
| 17 | 126 | Validate before spending randomness | `staged-gameplay-randomness` | `src/world/attack.rs` | advanced | 9 |
| 18 | 127 | Deterministic processing order | `deterministic-actor-order` | `src/policy.rs` | medium | 7 |

### IV · Workers and ownership boundaries

| Dec | Order | Lesson | Primary concept | Editable artifact | Level | Min |
| --: | --: | --- | --- | --- | --- | --: |
| 19 | 128 | Owned work requests | `detached-worker-request` | `src/world/navigation.rs` | medium | 7 |
| 20 | 129 | Narrow capability ports | `register-repository-port` | `src/worker.rs` | medium | 7 |
| 21 | 130 | Static versus dynamic dispatch | `navigation-dispatch-choice` | `src/worker.rs` | advanced | 9 |
| 22 | 131 | Identity versus lifetime | `actor-lifetime-generation` | `src/world/navigation.rs` | medium | 8 |
| 23 | 132 | Reject stale decisions | `navigation-context-revision` | `src/world/navigation.rs` | advanced | 9 |
| 24 | 133 | Failure without lost ownership | `return-owned-worker-request` | `src/worker.rs` | medium | 7 |

### V · Observation, testing, and simplicity

| Dec | Order | Lesson | Primary concept | Editable artifact | Level | Min |
| --: | --: | --- | --- | --- | --- | --: |
| 25 | 134 | Capture committed facts | `historical-combat-facts` | `src/world/attack.rs` | medium | 7 |
| 26 | 135 | Scope observations to their consumers | `consumer-scoped-observation` | `src/world/observation.rs` | medium | 8 |
| 27 | 136 | One owner per consequence | `semantic-consequence-ownership` | `src/publication.rs` | medium | 6 |
| 28 | 137 | Preserve semantic output order | `ordered-semantic-consequences` | `src/world/consequences.rs` | easy | 5 |
| 29 | 138 | Test through production APIs | `production-api-regression` | `src/world/combat_regression.rs` | medium | 7 |
| 30 | 139 | Remove speculative abstractions | `concrete-over-speculative` | `src/publication.rs` | medium | 7 |
| 31 | 140 | Compose the simulation turn | `simulation-turn-composition` | `src/turn.rs` | advanced | 9 |
