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

`World` uniquely owns active actors, assignments, game time and combat rolls.
Admission and removal are trusted host operations. The host supplies the
controller identity; a gameplay intent specifies a target or destination, never
its source. One controller is admitted with one actor. Human and autonomous
intents use the same `World::submit` path. The autonomous policy sees copied
facts, not an actor, inventory of another actor, or world reference.

Positions are on a small unobstructed integer grid. Attack and loot range use
Manhattan distance of at most one. Combat checks living participants, target
identity, reach and cooldown. Calculate base damage minus armor (floor zero),
then increase by half if exposed (round down), then double on a critical roll.
Nominal damage saturates at `u16::MAX`; actual damage is capped at current
health. A blocked attack is successful but changes no health; it still spends
the attack opportunity (cooldown and roll).
A rejected attack changes neither gameplay state nor the roll stream. Loot is a
separate action against a defeated actor and moves its item to one eligible
collector at most once. No output operation changes gameplay authority.

The host advances a monotonic `Duration` by elapsed time, using checked
arithmetic. A cooldown is ready at its deadline. The supplied seeded stream is
for deterministic gameplay, not cryptography. Automatically controlled actors
act in controller ID order, taking a fresh observation for each decision.

Navigation hands an owned origin, destination and stamp to a worker. A local
implementation returns a simple orthogonal route; a deferred one offers a
single slot for an external planner. Queue refusal returns the same owned
request. The host routes requests and results for each world separately; stamps
are world-local. Results can only be admitted by the world: active lifetime, living
actor, current navigation revision and route shape must still match. A direct
move, applied route, or newly requested destination supersedes older work;
nonlethal combat and unrelated loot do not. Routes are applied as a single
relocation; there is no terrain, collision, timed traversal or real pathfinding.

An attack returns ordered, owned semantic events with actual health loss and
remaining health captured at commit. A lethal attack produces `DamageApplied`
then `Defeated`; projection maps each event once without a world reference. The
final turn advances time once, admits completed routes in input order, submits
explicit actions in input order, then runs autonomous decisions. Failure to
advance time stops the turn before gameplay; individual action and route
rejections do not roll back other operations. Outputs are returned to the host,
not delivered by the runtime. A telemetry consumer can retain the semantic
events directly; a client consumer receives the narrower projected updates.

| Host entry point | Contract |
| --- | --- |
| `World::admit`, `World::remove` | Manage active lifetimes and their assignments. |
| `World::submit`, `World::collect_loot` | Authorize and commit independent actions. |
| `World::observe`, `World::set_autonomous_target` | Capture scoped facts and configure policy targets. |
| `World::request_route`, `queue_route`, `World::apply_route` | Capture work, offer it to a worker, and readmit a result. |
| `World::advance`, `run_turn` | Drive monotonic gameplay time and coordinate a full turn. |
| `project_combat` | Map committed combat events without access to the world. |

## Relationship to earlier arcs and Rustshire

Unlike Asteroids, the question here is who may issue an intent and what survives
an authority boundary. Unlike the transfer and SQLite arcs, the final authority
is an in-memory simulation; deferred work is only a proposal when it returns.
The arc borrows Rustshire's single writer, policy/mechanics split, rule facts,
monotonic driver time, staged randomness, actor stamps and post-commit semantic
publication. It deliberately leaves out Rustshire's threads, native protocols,
terrain, geometry lifetime management, persistence, egress queues and recovery
systems. The only worker port is for genuinely different composition choices.

## Snapshot and validation conventions

Day 1 starts with an empty runtime: the crate root declares the world module,
and the editable module contains only a comment. Learners build actor admission
and a health query first, then add controller-bound attacks, movement,
observations, and autonomous policy. Day 31 composes the completed turn; it
does not supply a separate finished project.

Each day ships one editable Rust file, supporting modules and public tests.
As the runtime grows, `world.rs` keeps the actor registry and lifecycle;
controller execution, attacks, loot, time, and navigation use separate world
modules. Pure combat math, observations, worker composition, publication, and
the final turn also stay in their own files. The starter and solution have the
same module layout, so the reference hint reveals only the edited file.

Public tests are grouped by responsibility once the initial suite grows.
Each snapshot keeps tests for the current exercise and relevant earlier
contracts rather than carrying forward every introductory example. The final
snapshot has separate gameplay, navigation, and turn suites and stays within
the existing 16-file runner limit.

When a new requirement changes an existing API, the task or author notes
explain that migration. Day 138 edits a unit-test module under `src/`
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
| 8 | 117 | Separate calculation from application | `pure-damage-calculation` | `src/world/attack.rs` | easy | 6 |
| 9 | 118 | Distinguish rejection from no change | `semantic-no-change` | `src/world/attack.rs` | medium | 7 |
| 10 | 119 | Compose independent modifiers | `ordered-damage-modifiers` | `src/world/attack.rs` | medium | 7 |
| 11 | 120 | Keep independent operations independent | `independent-gameplay-operations` | `src/world/control.rs` | medium | 7 |
| 12 | 121 | Express consequences as values | `world-semantic-consequences` | `src/world/attack.rs` | medium | 8 |

### III · Time and determinism

| Dec | Order | Lesson | Primary concept | Editable artifact | Level | Min |
| --: | --: | --- | --- | --- | --- | --: |
| 13 | 122 | Time is an input | `explicit-simulation-time` | `src/world/time.rs` | easy | 6 |
| 14 | 123 | Model deadlines rather than counters | `cooldown-deadline` | `src/world/time.rs` | easy | 6 |
| 15 | 124 | Monotonic versus wall-clock time | `monotonic-simulation-clock` | `src/world/time.rs` | medium | 7 |
| 16 | 125 | Randomness is a dependency | `injected-gameplay-randomness` | `src/combat.rs` | medium | 7 |
| 17 | 126 | Stage random state | `staged-gameplay-randomness` | `src/world/attack.rs` | advanced | 9 |
| 18 | 127 | Deterministic processing order | `deterministic-actor-order` | `src/world/autonomous.rs` | medium | 7 |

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
| 26 | 135 | Scope observations to their consumers | `consumer-scoped-observation` | `src/observation.rs` | medium | 8 |
| 27 | 136 | One owner per consequence | `semantic-consequence-ownership` | `src/publication.rs` | medium | 6 |
| 28 | 137 | Preserve semantic output order | `ordered-semantic-consequences` | `src/world/attack.rs` | easy | 5 |
| 29 | 138 | Test through production APIs | `production-api-regression` | `src/world/combat_regression.rs` | medium | 7 |
| 30 | 139 | Remove speculative abstractions | `concrete-over-speculative` | `src/publication.rs` | medium | 7 |
| 31 | 140 | Compose the simulation turn | `simulation-turn-composition` | `src/turn.rs` | advanced | 9 |
