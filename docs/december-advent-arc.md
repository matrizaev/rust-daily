# Implementation Task: The Authoritative World — December 2026 Rust Daily Arc

## 1. Objective

Design and implement a new cumulative Rust Daily curriculum arc titled **The Authoritative World**, consisting of exactly 31 daily lessons, intended to be completed from December 1 through December 31, 2026.

The arc teaches practical Rust architecture through the incremental implementation of a small, deterministic, server-side game simulation runtime inspired by Rustshire.

The primary objective is to develop architectural judgment and the ability to express sound engineering decisions through idiomatic Rust.

The intended learner is an experienced Rust developer already familiar with ownership, borrowing, lifetimes, standard traits, strong domain types, error handling, hexagonal architecture, and transactional state transitions.

Follow these priorities:

1. Correctness and architectural integrity are fundamental requirements.
2. Prefer idiomatic Rust.
3. Prefer efficient implementations.
4. Prefer simplicity and comprehensibility.

Never introduce complexity merely to demonstrate an architectural pattern.

## 2. Arc Scenario

### Project: Game Simulation Runtime

We are developing the server-side simulation runtime for a small RPG.

The runtime manages player-controlled characters and autonomous creatures inhabiting a shared world. Actors can move, attack other actors, receive damage, die, collect loot, and request navigation assistance.

The runtime is responsible for maintaining authoritative gameplay state and ensuring that every operation respects the current state of the world.

Player input and autonomous controllers provide action requests. They must not independently modify authoritative gameplay state.

Every controller submits intents through the same public `World::submit`
operation. The world resolves the controller's actor assignment; it never
runs controller policy. `ControllerId` is an identity, not a credential. A
trusted host must bind each caller or session to its permitted identity before
invoking the runtime.

The runtime determines whether requested actions are legal, applies their mechanics, and produces semantic outcomes describing what actually happened.

As the project evolves, additional requirements emerge:

- Multiple actors need to coexist and interact.
- Human-controlled and autonomous actors need consistent gameplay mechanics.
- Controllers require observations without acquiring mutation authority.
- Combat requires composable calculations and independent state transitions.
- Gameplay becomes dependent on time and randomness.
- Navigation computations must execute independently of authoritative state mutation.
- Deferred results may become stale before they are applied.
- Different consumers require different representations of committed gameplay outcomes.

Each lesson addresses one concrete requirement or engineering problem arising from this evolving runtime.

### Why this project exists

The runtime must provide a reliable foundation upon which a game server can be built.

Without clear ownership and execution boundaries, independently implemented controllers, gameplay systems, and output consumers can introduce inconsistent state, duplicated mechanics, unauthorized mutations, nondeterministic behavior, and incorrect handling of deferred operations.

The project demonstrates how these problems can be prevented through deliberate architecture and Rust's ownership and type systems, without relying on elaborate frameworks or defensive machinery.

### Scenario presentation

Follow the engineering-oriented scenario style of existing Rust Daily arcs, particularly:

- Asteroids game domain.
- Validate, prepare, then commit.
- Intent to durable outcome.
- Register user use case boundaries.

Do not introduce fantasy narratives, named fictional characters, quests, storytelling, or gamified dialogue.

The scenario is the software being implemented, its functional requirements, and the engineering problems encountered while evolving it.

Each lesson's scenario must explain:

- What part of the runtime is being implemented or changed.
- Why the requirement exists.
- What problem the current implementation has.
- What observable behavior is expected after the change.

## 3. Reference Repositories

### Rust Daily

https://github.com/matrizaev/rust-daily

Inspect the current repository before implementing the arc.

Read and follow:

- `AGENTS.md`
- `README.md`
- `ARCHITECTURE.md`
- `lessons/arcs.json`
- `lessons/concepts.json`
- `docs/CURRICULUM_REVIEW_RUBRIC.md`
- `docs/FULL_CURRICULUM.md`
- `docs/FUTURE_ADVANCED_CONCEPTS_IMPLEMENTATION_PLAN.md`
- `docs/rust-daily-validate-prepare-commit-arc-spec.md`
- `docs/rust-daily-intent-to-durable-outcome-arc-spec.md`

Inspect representative lesson directories, the curriculum scaffolder, source validation, content generation, and solution-testing tools.

Pay particular attention to the existing lesson scenario style, cumulative project snapshots, concept registrations, validation contracts, and authoring requirements.

Current repository contracts take precedence over historical specifications.

### Rustshire

https://github.com/matrizaev/rustshire

Use Rustshire as the primary source of architectural principles and realistic engineering problems.

Read:

- `AGENTS.md`
- `docs/architecture.md`
- `docs/world-runtime-architecture.md`
- `docs/combat-resolution-architecture.md`
- `docs/ai-runtime-architecture.md`
- `docs/ground-navigation-architecture.md`
- `docs/transaction-publication.md`
- `crates/rustshire/src/domain/AGENTS.md`
- `crates/rustshire/src/application/AGENTS.md`

Selectively inspect relevant implementation modules for each lesson.

Rustshire is an architectural reference, not an implementation template.

Do not reproduce its production complexity or blindly copy its abstractions. Extract the underlying engineering principles and express them through small, coherent, realistic exercises.

Do not modify Rustshire.

## 4. Curriculum Placement

At the time of planning, Rust Daily contains 109 registered lessons across 18 arcs.

The immediately preceding arcs are:

| Lessons | Arc |
|---|---|
| 91–97 | Asteroids game domain |
| 98–102 | Validate, prepare, then commit |
| 103–109 | Intent to durable outcome |

Register the new arc immediately after `intent-to-durable-outcome`, occupying lessons 110–140, provided those positions remain available in the current curriculum.

Proposed registration:

```json
{
  "id": "authoritative-world",
  "title": "The Authoritative World",
  "pillar": "architecture",
  "orderStart": 110,
  "targetLessonCount": 31,
  "description": "Build a deterministic game simulation runtime with explicit state ownership, controller authority, composable mechanics, worker boundaries, and immutable committed outcomes."
}
```

Register the necessary concepts using existing curriculum conventions.

Reuse existing concept definitions when their semantics fit. Do not create redundant concept registrations merely to give each lesson a unique identifier.

The 31-day length is an intentional exception to the curriculum's normal recommendation of 5–8 lessons per arc.

Organize the arc pedagogically into five internal chapters without introducing new runtime curriculum structures or modifying Rust Daily to support chapters.

## 5. Functional Scope

The completed project must be a small, functional, headless Rust library.

### Core responsibilities

| Component | Responsibility |
|---|---|
| World | Own active actors and authoritative gameplay state. |
| Actor | Represent identity, lifecycle, position, and combat capabilities. |
| Controller | Decide which actions its assigned actor should perform. |
| Combat | Determine attack eligibility, calculate damage, and apply consequences. |
| Loot | Allow actors to collect available items from defeated enemies. |
| Simulation clock | Drive cooldowns and time-dependent mechanics. |
| Random source | Provide reproducible gameplay randomness. |
| Navigation | Compute movement routes independently of world mutation. |
| Observation | Expose relevant immutable facts to controllers and other consumers. |
| Publication | Represent and project committed gameplay outcomes. |

These are conceptual responsibilities, not mandatory types, traits, services, or modules.

Introduce each abstraction only when a concrete requirement justifies it.

### Representative runtime interaction

Consider a world containing three actors:

| Actor | Controller | Health | Base attack damage |
|---|---|---:|---:|
| Character 1 | Human | 100 | 20 |
| Character 2 | Bot | 80 | 15 |
| Creature 3 | Autonomous policy | 50 | 10 |

Character 1 requests an attack against Creature 3.

The runtime must:

1. Resolve the requesting controller's authorized actor.
2. Establish whether the requested operation is legal.
3. Check relevant combat requirements, such as range and cooldown.
4. Calculate damage from the relevant domain facts.
5. Apply the authoritative lifecycle transition.
6. Produce an immutable semantic outcome.

Assuming no modifiers, the attack returns an `AppliedAttack` capturing the
source, target, positive actual damage of 20, and `Survived` with 30 health.
The outcome is constructed by the authoritative operation. Its semantic
mapping, not the client, decides what to publish:

```rust
let ActionOutcome::Attack(hit) = world.submit(controller, Intent::Attack {
    target: creature_3,
})? else { unreachable!("the input was an attack") };
let consequences: Vec<_> = hit.consequences().collect();
let updates = project_combat(&consequences);
```

A lethal attack produces a damage consequence followed by one defeat. A
client may display `Defeated` as zero health alongside the damage, but cannot
turn a display value into a new authoritative consequence.

### Target public API

The runtime exposes separate command, observation, and route boundaries:

```rust
impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> Result<(), AdmissionError>;
    pub fn remove(&mut self, id: ActorId) -> Result<(), RemovalError>;

    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError>;

    pub fn observe(
        &self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<Observation, ObservationError>;

    pub fn create_route_request(
        &mut self,
        controller: ControllerId,
        destination: Position,
    ) -> Result<RouteRequest, RouteRequestError>;

    pub fn apply_route(
        &mut self,
        result: RouteResult,
    ) -> Result<MovementOutcome, RouteApplyError>;
}
```

An absent health value or policy proposal is normal and uses `Option`. A
rejected command uses a typed error. Moving directly to the current position
returns `Unchanged`; asking for a route there returns `AlreadyThere` because
there is no work to submit. `create_route_request` captures owned work and
advances its revision; `dispatch_route` offers it to a worker. A worker can
complete it inline or retain it. If the worker refuses, `WorkerRejected`
contains the original request; `RequestRejected` means no request was created.

The application driver passes its own `BTreeMap<ControllerId, ActorId>` roster
to `run_turn`. The pass observes, decides, and submits for each entry in
controller order; an idle controller has no entry. World removal deletes the
actor's assignment, not the host's roster entries. The host must retire stale
targets before reusing a numerical `ActorId`; navigation's generation stamps
do not validate policy targets.

The driver uses `run_turn` to coordinate these phases and receive a `TurnReport`.
Each report retains its operation-specific outcome or rejection. Projection is
separate from the simulation turn.

## 6. Target Architecture

The project should gradually evolve toward the following conceptual architecture:

```mermaid
flowchart TD
    Player[Player input]
    Controller[Autonomous controller]
    Admission[Authorized intent boundary]
    World[Authoritative world simulation]
    Rules[Domain rules]
    Time[Explicit time]
    Random[Explicit randomness]
    Worker[Navigation worker]
    Outcomes[Immutable semantic outcomes]
    Projection[Client projection]
    Observation[Controller observation]

    Player --> Admission
    Controller --> Admission
    Admission --> World

    Rules --> World
    Time --> World
    Random --> World

    World -->|Owned request| Worker
    Worker -->|Computed result| World

    World --> Outcomes
    Outcomes --> Projection
    World --> Observation
    Observation --> Controller
```

The arrows describe conceptual interaction and data flow, not Rust module dependencies.

Where explicit layers are useful, maintain inward dependencies:

- Domain owns gameplay rules and semantic types.
- The world owns authoritative simulation state and validates and executes commands.
- The application owns orchestration, controller policy and rosters, and required capability ports.
- Adapters translate external input and project semantic outputs.
- Composition wires concrete implementations together.

Do not implement layers, ports, repositories, or services merely to satisfy an architectural diagram.

## 7. Architectural Principles

### 7.1. Single authoritative owner

The world simulation owns mutable gameplay state.

Controllers, projections, and workers must not acquire independent authority over that state.

Avoid:

- Global mutable state.
- Unrestricted mutable references to authoritative actors.
- Duplicated authoritative representations.
- Controllers directly modifying gameplay state.
- Shared mutable state used as a substitute for deliberate ownership.

Prefer unique ownership and borrowing. Introduce shared ownership only when the actual lifetime requirements justify it.

### 7.2. Policy versus mechanics

Controllers decide what an actor wants to do.

The simulation determines whether the requested operation is permitted and applies its mechanics.

A controller may propose an attack but must not directly modify another actor's health.

Controllers may own private behavioral state when it serves a real policy requirement.

Do not confuse private controller state with authoritative gameplay state.

### 7.3. Authority and identity

An actor identifier identifies an actor. It does not independently authorize an operation.

Bind controller requests to authoritative assignments rather than trusting a source actor ID supplied by a controller.

Distinguish logical actor identity from actor lifetime when deferred results can outlive actor removal and readmission.

Introduce revisions only when changes to authoritative facts can invalidate outstanding work.

### 7.4. Narrow capabilities

Expose behavior rather than representation.

Define capability ports where the application genuinely requires an external operation or implementation substitution.

Do not introduce a repository, trait, interface, or service for every type.

Prefer concrete implementations and local static dispatch until a real requirement justifies polymorphism.

### 7.5. Semantic modeling

Use strong types when they protect actual invariants or prevent meaningful mistakes.

Prefer:

- Private fields when mutation must preserve invariants.
- Enums for mutually exclusive states and outcomes.
- Standard traits and conversions.
- Explicit ownership relationships.
- Exhaustive matching where new variants require reconsideration of behavior.
- Narrow, meaningful public APIs.

Avoid ceremonial newtypes, redundant wrappers, speculative generic frameworks, and unnecessary typestate machinery.

Validate external facts at the appropriate boundary. Do not repeatedly validate invariants already guaranteed by trusted types.

### 7.6. Independent operations

Operations that are independently initiated and committed must retain independent transaction boundaries.

Do not combine unrelated actions into one authoritative commit merely because they commonly occur in succession.

For example, defeating an enemy and collecting its loot are separate operations.

A failed loot acquisition must not undo a successfully committed combat outcome.

Conversely, consequences that are intrinsic to one operation must remain coherent with that operation's authoritative state transition.

### 7.7. Determinism

Equivalent initial state and equivalent ordered inputs should produce equivalent observable outcomes.

Make time, randomness, and processing order explicit where they affect behavior.

Do not accidentally depend on hash-map iteration order, wall-clock adjustments, thread scheduling, or uncontrolled random-number generation.

Determinism is a runtime correctness property, not merely a testing convenience.

### 7.8. Worker boundaries

Workers receive the facts they need and return proposals or computed results.

They do not directly mutate authoritative state.

The simulation determines whether a returned result remains applicable.

Where a result can outlive its requesting actor or relevant facts, introduce the minimum lifecycle or revision information necessary to reject stale work.

Do not introduce identity hierarchies, proof systems, admission ledgers, or complex scheduling machinery without a concrete requirement.

### 7.9. Committed consequences

Capture complete semantic consequences at the authoritative operation boundary.

Consumers must not reconstruct historical outcomes by rereading mutable current state.

Publication does not acquire gameplay authority.

Do not use notification success as proof that a gameplay operation committed.

Do not undo a committed gameplay operation merely because subsequent output processing fails.

### 7.10. Simplicity

Prefer removing unnecessary work, duplication, and representations over introducing machinery to manage their complexity.

Use ordinary collections, local mutation, standard traits, and concrete types unless a more sophisticated approach solves an actual problem.

Do not mechanically apply Rustshire's production patterns when the simplified project does not need them.

## 8. Lesson Sequence

Implement exactly 31 lessons, preserving the following pedagogical progression.

Minor adjustments to titles, implementation details, and editable artifact paths are permitted to maintain project coherence.

Do not silently remove or replace primary learning objectives.

### Chapter I — Ownership and Authority

**December 1–6 — Lessons 110–115**

#### Engineering scenario

Start from an empty runtime. Establish authoritative ownership, bind command
submission to controller assignments, and expose narrow movement and observation
APIs. Lesson 115 replaces `submit_attack` with `submit` for both manually
chosen and policy-generated intents. Only submission calls private
`execute_intent`. Lesson 118 folds
`submit_move` into `submit` as well. These are synchronous commands, not
queued work.

#### Lessons

| Date | Order | Title | Primary task |
|---|---:|---|---|
| Dec 1 | 110 | One authoritative owner | Build a world-owned actor registry with typed admission rejection and an optional health query. |
| Dec 2 | 111 | Commands without self-appointed authority | Prepare both registry entries before committing an assignment; resolve the attacker from that assignment. |
| Dec 3 | 112 | Expose capabilities, not internals | Introduce controller-bound movement without exposing mutable actor access. |
| Dec 4 | 113 | Read-only observations | Introduce a focused observation containing only facts required by a controller. |
| Dec 5 | 114 | Separate policy from mechanics | Implement a policy that returns an intent instead of applying damage. |
| Dec 6 | 115 | Unify actor execution | Route both input sources through a common authoritative operation. |

#### Rustshire references

- `crates/rustshire/src/application/actor_input.rs`
- `crates/rustshire/src/application/actor_control/assignment/mod.rs`
- `crates/rustshire/src/application/actor_observation/character.rs`
- `docs/architecture.md#runtime-ownership`
- `docs/combat-resolution-architecture.md`

#### Chapter acceptance criteria

- One world owner controls authoritative actor mutation.
- Controllers are associated with authorized actors.
- Controllers cannot directly mutate observed actors.
- Human-controlled and autonomous actors execute shared gameplay mechanics.
- The ownership model is enforced by ordinary Rust APIs rather than repeated defensive checks.

### Chapter II — Mechanics and Composition

**December 7–12 — Lessons 116–121**

#### Engineering scenario

The initial combat implementation applies fixed damage.

The runtime now needs to account for attack eligibility, weapon damage,
defensive modifiers, actor health, death, committed operation facts, and loot
availability.

These requirements must be implemented without allowing individual gameplay features to introduce their own conflicting combat models.

Loot collection is independently initiated and must remain independent of combat commitment.

#### Lessons

| Date | Order | Title | Primary task |
|---|---:|---|---|
| Dec 7 | 116 | Give rules only the facts they need | Replace a rule accepting the entire world with one accepting relevant combat facts. |
| Dec 8 | 117 | Model committed attack outcomes | Return rejection, blocked success, or private committed-hit facts from attack execution. |
| Dec 9 | 118 | Unify action submission | Route attack and movement intents through one controller-resolving submission boundary. |
| Dec 10 | 119 | Compose independent modifiers | Combine damage modifiers in an explicitly defined calculation order. |
| Dec 11 | 120 | Keep independent operations independent | Separate defeating an enemy from collecting its loot, preserving independent failure and commit boundaries. |
| Dec 12 | 121 | Express consequences as values | Return semantic combat outcomes rather than invoking notification callbacks from domain code. |

#### Rustshire references

- `crates/rustshire/src/application/actor_input.rs`
- `crates/rustshire/src/application/world_simulation/output_causes.rs`
- `docs/combat-resolution-architecture.md`
- `docs/architecture.md#validate-prepare-commit`

#### Chapter acceptance criteria

- Combat calculations can be tested independently of mutation.
- Gameplay rules receive only the facts they require.
- Damage modifiers compose according to explicit rules.
- Rejection and successful no-op outcomes are distinguishable.
- A failed loot operation does not undo a previously committed combat operation.
- Combat produces semantic consequences independently of output mechanisms.

### Chapter III — Time and Determinism

**December 13–18 — Lessons 122–127**

#### Engineering scenario

Actors currently perform operations immediately without meaningful time constraints.

The runtime introduces attack cooldowns, simulation ticks, and randomized combat outcomes.

Using uncontrolled clocks and random-number generation makes behavior difficult to reproduce. Failed operations may also unintentionally advance the authoritative random stream.

The simulation must become deterministic without introducing unnecessary time or randomness abstractions.

#### Lessons

| Date | Order | Title | Primary task |
|---|---:|---|---|
| Dec 13 | 122 | Time is an input | Remove internal clock access from gameplay logic by accepting simulation time explicitly. |
| Dec 14 | 123 | Model deadlines rather than counters | Implement cooldown expiry using a deadline rather than repeatedly decrementing a mutable counter. |
| Dec 15 | 124 | Monotonic versus wall-clock time | Prevent backwards wall-clock adjustments from reversing gameplay time. |
| Dec 16 | 125 | Randomness is a dependency | Make combat calculations reproducible by supplying controlled random samples. |
| Dec 17 | 126 | Validate before spending randomness | Finish independent fallible preparation before drawing so rejection does not consume a roll. |
| Dec 18 | 127 | Deterministic processing order | Traverse the host's ordered roster and observe, decide, and submit before moving to the next controller. |

#### Rustshire references

- `crates/rustshire/src/application/world_simulation/recovery_clock/mod.rs`
- `crates/rustshire/src/application/random.rs`
- `crates/rustshire/src/application/world_simulation/step.rs`
- `docs/architecture.md#runtime-ownership`

#### Chapter acceptance criteria

- Gameplay timing is independent of uncontrolled wall-clock reads.
- Cooldown boundary behavior is explicitly tested.
- Equivalent inputs and random state produce equivalent combat results.
- Rejected operations do not unintentionally consume random state.
- Processing order is deterministic wherever it affects observable behavior.

Provide a small supplied deterministic random stream or an existing supported RNG implementation.

Do not require the learner to implement a random-number generator.

Do not require an elaborate clock abstraction when an explicit time value is sufficient.

### Chapter IV — Workers and Ownership Boundaries

**December 19–24 — Lessons 128–133**

#### Engineering scenario

The runtime currently resolves movement directly.

Navigation calculations may require substantially more work than an ordinary simulation operation, so the application delegates route computation to an independent worker.

The simulation must continue processing other operations while navigation work is outstanding.

An actor may be removed, readmitted, relocated, or given a different destination before a navigation result arrives.

The application must distinguish valid results from stale results without allowing workers to mutate the world.

#### Lessons

| Date | Order | Title | Primary task |
|---|---:|---|---|
| Dec 19 | 128 | Owned work requests | Extract the minimum owned facts needed by a worker instead of passing the entire world. |
| Dec 20 | 129 | Narrow capability ports | Introduce a navigation capability describing what the application needs rather than how navigation is implemented. |
| Dec 21 | 130 | Static versus dynamic dispatch | Establish a justified boundary between static dispatch and trait-object composition. |
| Dec 22 | 131 | Identity versus lifetime | Reject a result belonging to an actor that was removed and readmitted under the same logical ID. |
| Dec 23 | 132 | Reject stale decisions | Invalidate a pending result when relevant authoritative facts change after submission. |
| Dec 24 | 133 | Failure without lost ownership | Preserve ownership of a work request when worker submission is rejected. |

#### Rustshire references

- `crates/rustshire/src/application/actor_control/identity/mod.rs`
- `crates/rustshire/src/application/actor_control/assignment/mod.rs`
- `crates/rustshire/src/application/world_simulation/actor_control/mod.rs`
- `crates/rustshire/src/application/navigation/`
- `docs/ai-runtime-architecture.md`
- `docs/ground-navigation-architecture.md`

#### Chapter acceptance criteria

- Navigation work can outlive the scope in which it was requested.
- Workers receive owned requests without receiving authoritative mutable state.
- External navigation capabilities are represented through narrow application-owned interfaces where justified.
- Results targeting previous actor lifetimes are rejected.
- Results invalidated by relevant state changes are rejected.
- Rejected submission does not unnecessarily destroy the original request.
- Authoritative movement changes occur only through the world simulation.

Use deterministic synchronous worker doubles, controlled request/result queues, or similarly small mechanisms.

Actual threads and asynchronous runtimes are not required to teach these ownership contracts.

Distinguish actor generations from action revisions:

- A generation distinguishes separate lifetimes of one logical actor identity.
- A revision distinguishes changes that invalidate a particular class of outstanding work.

Do not increment revisions indiscriminately for unrelated state changes.

### Chapter V — Observation, Testing, and Architectural Simplicity

**December 25–31 — Lessons 134–140**

#### Engineering scenario

The runtime now supports multiple actors, autonomous policies, combat, timing, and deferred navigation results.

External consumers need to observe gameplay outcomes. Different consumers require different information, and outputs must remain consistent with the operations that produced them.

Reconstructing old outcomes from mutable current state can produce incorrect historical information. Multiple components publishing the same consequence can create duplicate outputs.

The runtime must establish clear consequence ownership, ordered semantic publication, appropriate observation boundaries, and behavioral regression coverage.

The final implementation should be reviewed and simplified before composing the complete simulation turn.

#### Lessons

| Date | Order | Title | Primary task |
|---|---:|---|---|
| Dec 25 | 134 | Capture committed facts | Produce an immutable event snapshot rather than rereading the world to reconstruct an earlier outcome. |
| Dec 26 | 135 | Scope observations to their consumers | Separate private actor information from facts visible to other actors. |
| Dec 27 | 136 | One owner per consequence | Remove duplicate event production by identifying its authoritative producer rather than introducing a deduplication ledger. |
| Dec 28 | 137 | Preserve semantic output order | Ensure state-change consequences precede dependent outcomes where required by the output contract. |
| Dec 29 | 138 | Test through production APIs | Replace a test that directly mutates internal state with one exercising actual production operations. |
| Dec 30 | 139 | Remove speculative abstractions | Simplify an overengineered component while preserving observable behavior. |
| Dec 31 | 140 | Compose the simulation turn | Complete a simulation step coordinating existing components without duplicating their responsibilities. |

#### Rustshire references

- `crates/rustshire/src/application/world_simulation/observations.rs`
- `crates/rustshire/src/application/world_simulation/publication/mod.rs`
- `crates/rustshire/src/application/world_simulation/step.rs`
- `docs/transaction-publication.md`
- `AGENTS.md`

#### Chapter acceptance criteria

- Semantic outcomes retain the facts belonging to their committed operation.
- Consumers receive only the information relevant to their responsibilities.
- Each semantic consequence has one authoritative producer.
- Output order follows an explicit behavioral contract.
- Tests exercise actual production behavior and authority boundaries.
- Unnecessary abstractions and duplicate representations are removed.
- A complete deterministic simulation turn can coordinate the existing components.

The final lesson must be a focused integration task, not a large implementation or architectural redesign.

## 9. Lesson Authoring Requirements

### 9.1. Duration

Every lesson must be realistically solvable in 5–10 minutes.

Target:

- 1–2 minutes to understand the scenario and relevant code.
- 4–6 minutes to implement or refactor the required behavior.
- 1–2 minutes to inspect results and understand the architectural reasoning.

Most solutions should require approximately 5–20 lines of meaningful implementation.

Provide supporting code as read-only context instead of requiring the learner to implement unrelated infrastructure.

Do not equate architectural sophistication with implementation length.

### 9.2. Difficulty

Keep the arc approachable for an experienced Rust developer.

Suggested distribution:

| Difficulty | Lessons |
|---|---:|
| Easy | 6 |
| Medium | 21 |
| Advanced | 4 |

Treat this as a target rather than a mandatory quota.

Advanced lessons must still fit the 5–10-minute duration. Their difficulty should primarily come from understanding ownership, invariants, or architectural boundaries.

### 9.3. Scenario quality

Use concise engineering scenarios consistent with existing Rust Daily lessons.

For example:

> Navigation requests are processed independently of the simulation. An actor may be removed and readmitted under the same identifier while a request is outstanding. Applying the original result to the newly admitted actor would corrupt its movement state.

Do not use vague or pattern-first scenarios such as:

> Today we will learn the generation counter pattern.

The engineering problem must motivate the architectural decision.

Use concrete values, actors, operations, and expected results when they improve understanding.

### 9.4. One primary concept

Each lesson must teach exactly one primary architectural concept.

Supporting Rust syntax and standard-library APIs may be used, but they must not become additional hidden exercises.

Reuse previously established knowledge.

Do not turn this arc into another sequence of foundational lessons about:

- Basic newtypes.
- Basic `TryFrom` implementations.
- `Option` and `Result` syntax.
- Basic iterator transformations.
- Error derivation.
- Routine getters and setters.

These may support architectural lessons but should not replace their primary learning objectives.

### 9.5. Task clarity

Instructions must identify:

- The relevant editable artifact.
- The types and functions involved.
- The required implementation or refactoring.
- Expected successful behavior.
- Relevant failure behavior.
- Important ownership or API constraints.

The learner must not have to reverse-engineer the task from tests.

Avoid instructions such as:

> Refactor this component to improve its architecture.

Prefer:

> Change the controller's decision method to accept an immutable observation and return an attack intent. It must no longer mutate the target's health. The supplied world implementation remains responsible for validating and applying attacks.

### 9.6. Starter code

Starter code must:

- Supply all context necessary to understand the task.
- Make the architectural problem visible.
- Identify the precise implementation target.
- Follow repository naming and formatting conventions.
- Avoid unrelated incomplete implementations.
- Avoid contrived APIs introduced solely to demonstrate syntax.
- Remain consistent with the stated task and behavioral tests.

Prefer realistic refactors of small implementations over disconnected `todo!()` exercises where appropriate.

However, do not deliberately introduce unrelated architectural flaws or force learners to implement functionality incorrectly just to repair it later.

### 9.7. Progressive hints

Provide exactly three progressive hints using existing curriculum conventions.

- **Hint 1:** Identify the relevant engineering problem or architectural responsibility.
- **Hint 2:** Suggest the appropriate ownership relationship, Rust API, or design move.
- **Hint 3:** Reveal the complete authored solution using the existing solution-reveal mechanism.

The revealed solution must match the canonical authored solution.

Do not prematurely expose the complete implementation through scenario text or earlier hints.

### 9.8. Completion explanation

Explain why the reference solution is appropriate in this particular context.

Discuss meaningful trade-offs when relevant.

Do not present context-dependent design choices as universal Rust rules.

For example:

- Iterators are useful for clear transformations; loops are often clearer for stateful work.
- `Arc` is appropriate for genuine shared ownership, not as a default lifetime workaround.
- Traits are appropriate for real capabilities and substitution points, not for mechanically abstracting every implementation.
- Immutable observations are useful because they communicate relevant facts without transferring authority, not because every read operation requires a dedicated DTO.
- Revisions are useful when relevant facts can become stale, not because every entity needs a version counter.

## 10. Representative Lesson Format

The following examples establish the intended engineering scenario style and implementation scope.

### Lesson 114 — Separate policy from mechanics

#### Scenario

An autonomous creature controller needs to decide whether to propose an attack
from a detached observation. It checks whether both participants are living
from their observed lifecycle facts. The controller does not receive a mutable
actor; the simulation remains responsible for eligibility and execution.

#### Task

Implement the policy so that it:

- Receives an immutable observation.
- Returns an attack intent when its policy selects an attack.
- Returns an appropriate absent decision when no attack is needed.
- Does not mutate authoritative gameplay state.

Provide the relevant observation types, intent types, and execution mechanism as supporting context.

The learner should implement only the focused policy-boundary refactor.

#### Required behavior

- An appropriate observation produces an attack intent.
- An inappropriate observation produces no attack intent.
- Evaluating controller policy does not mutate authoritative state.
- An intent does not imply that an attack has occurred or that it is legal.

### Lesson 131 — Identity versus lifetime

#### Scenario

Navigation calculations execute independently of the world simulation.

A request is submitted for actor 42. Before its result arrives, that actor is removed. Another actor is subsequently admitted under the same logical identifier.

| Operation | Actor ID | Generation |
|---|---:|---:|
| Original actor admitted | 42 | 1 |
| Navigation requested | 42 | 1 |
| Original actor removed | 42 | 1 |
| Replacement actor admitted | 42 | 2 |
| Original navigation result received | 42 | 1 |

Checking only the actor ID incorrectly allows the original result to affect the replacement actor.

The simulation must associate deferred work with the actor lifetime that requested it.

#### Task

Refactor navigation-result admission to validate the actor lifetime in addition to logical identity.

Reject results belonging to previous lifetimes without mutating the currently admitted actor.

Reuse the existing actor and navigation types.

#### Required behavior

- A result matching the current actor lifetime is accepted when otherwise valid.
- A result belonging to a previous lifetime is rejected.
- A result targeting an absent actor is rejected.
- Rejected results leave authoritative state unchanged.

### Lesson 134 — Capture committed facts

#### Scenario

An attack reduces an actor's health from 100 to 70.

Before the corresponding output is processed, another attack reduces the same actor's health from 70 to 50.

If publication reconstructs the first attack's outcome by reading current actor health, it incorrectly reports 50 rather than 70.

| Operation | Damage | Health after operation |
|---|---:|---:|
| First attack | 30 | 70 |
| Second attack | 20 | 50 |

The first outcome must retain the facts belonging to the first committed operation.

#### Task

Complete the applied-hit branch in `World::attack`. Use the same lifecycle
transition to update the defender and capture the attack's `PostHitState`.
The supplied adapter displays those committed facts without looking up the
current actor.

#### Required behavior

- The first outcome captures a living actor with 70 health.
- The second outcome captures a living actor with 50 health.
- Later hits and even actor removal do not alter previously produced outcomes.

These examples are illustrative. Adapt exact APIs to the cumulative project's actual design.

## 11. Cumulative Project Continuity

The entire arc must evolve one coherent project.

Follow Rust Daily's existing single-editable-artifact project-snapshot model.

Every lesson must:

1. Expose exactly one editable artifact.
2. Supply necessary supporting modules as read-only context.
3. Incorporate previous authored solutions when their behavior remains relevant.
4. Preserve earlier public behavior unless the lesson explicitly teaches a justified migration.
5. Include relevant regression coverage for preserved behavior.

Do not create disconnected daily examples that merely share similar names.

Do not retain obsolete implementations in hidden modules or artificial wrappers to simulate continuity.

When a lesson moves to a different file, the previous authored solution must appear in its appropriate project location as read-only context.

Introduce modules incrementally as genuine responsibilities emerge.

A possible eventual organization is:

```text
src/
    lib.rs
    domain/
        mod.rs
        actor.rs
        combat.rs
        time.rs
    application/
        mod.rs
        world.rs
        controller.rs
        navigation.rs
        observation.rs
        publication.rs
    adapter/
        mod.rs
        projection.rs
tests/
    public.rs
```

This structure is illustrative, not mandatory.

Prefer fewer modules when they provide a clearer design.

Do not create the complete directory structure on the first day.

Keep each lesson's visible context small enough for the learner to understand within the allotted time.

## 12. Validation and Testing

### 12.1. Observable behavior

Every lesson must include deterministic validation of its actual learning objective.

Tests must exercise meaningful production behavior rather than incidental implementation details.

Where applicable, verify:

- Successful behavior.
- Relevant rejection or failure behavior.
- Preservation of invariants.
- Absence of unintended mutation.
- Ownership and lifecycle contracts.
- Correct ordering of semantic outcomes.
- Preservation of earlier functionality.

Use table-driven tests when they improve readability.

Do not unnecessarily prescribe exact syntax when multiple idiomatic implementations satisfy the same architectural contract.

### 12.2. Compile-fail validation

Use the existing compile-fail validation infrastructure when a lesson's primary objective is an API or ownership invariant enforced by the type system.

Suitable examples:

- A controller cannot mutate an actor through its observation.
- A caller cannot obtain unrestricted mutable access to authoritative internals.
- An owned worker request does not borrow short-lived world state.
- A restricted capability cannot be constructed through an unauthorized public API.

Compile-fail tests must prove meaningful contracts rather than merely demonstrate borrow-checker diagnostics.

Avoid unnecessary dependence on fragile diagnostic wording.

### 12.3. Deterministic tests

Tests must not depend on:

- Real elapsed wall-clock time.
- Sleeping threads.
- Uncontrolled randomness.
- Hash-map iteration order.
- Network connectivity.
- External databases or services.
- Timing-dependent concurrency behavior.

Provide explicit time values, controlled random samples, deterministic worker responses, and meaningful initial facts.

### 12.4. Reference solutions

Every reference solution must compile and pass its complete validation suite.

Where practical, establish that the starter fails the intended learning contract.

Do not confuse unrelated compilation failures or invalid test code with successful validation of an exercise.

Review the tests themselves for correctness.

A successfully validated lesson payload is not evidence that its embedded Rust source compiles or behaves correctly.

### 12.5. Production behavior

Tests may construct valid initial facts through supported constructors and fixtures.

They must not bypass production ownership, validation, authority, or mutation contracts merely to make testing easier.

Do not introduce unnecessary production parameters, public fields, or test-specific mutation APIs.

## 13. Reference Implementation Quality

Reference solutions must represent exemplary production-oriented Rust within the simplified project.

Prefer:

- Standard Rust traits and vocabulary.
- Derive implementations where their semantics are appropriate.
- Checked conversions and arithmetic where external values or overflow matter.
- Borrowing for observation.
- Ownership for values that must outlive their source.
- Narrow and explicit mutation boundaries.
- Iterator pipelines for clear transformations.
- Straightforward loops for stateful work.
- Typed errors preserving relevant distinctions.
- Ordinary collections suited to the actual access pattern.
- Concrete types until polymorphism is justified.

Avoid:

- Unnecessary cloning.
- Shared mutable state used for convenience.
- Panics on recoverable input or operation failures.
- Lossy casts of external values.
- Redundant validation of trusted types.
- Generic wrappers that provide no meaningful invariant.
- Excessive trait bounds.
- Speculative extension points.
- Abstractions that only forward calls.
- Artificial layers.
- Duplicate authoritative representations.
- Unnecessary allocation or intermediate collections.
- Comments that compensate for unclear names or weak types.

Do not sacrifice readability for cleverness.

## 14. Non-Goals

Do not implement:

- An actual network server.
- Packet encoding or network protocols.
- A graphical interface.
- A database or persistence layer.
- SQL transactions.
- Real pathfinding algorithms.
- A generic game engine.
- An ECS framework.
- Complex asynchronous runtimes.
- Thread pools.
- Elaborate job schedulers.
- Custom allocators, arenas, or memory pools.
- Unsafe Rust.
- General-purpose event buses.
- Event-sourcing frameworks.
- Delivery or deduplication ledgers.
- Speculative extension points.
- Artificial runtime resource-budget accounting.
- Production-scale Rustshire infrastructure.
- Detailed RPG content or complex gameplay systems.

The project may model a simplified boundary corresponding to such infrastructure, but must not implement the infrastructure itself unless essential to a lesson's primary concept.

Prefer standard-library-only lessons. Existing supported dependencies may be used when they materially simplify a legitimate teaching objective.

Do not modify Rust Daily's application, backend runner, lesson schema, or authoring infrastructure merely to accommodate this arc.

If an infrastructure limitation genuinely blocks a lesson, adapt the lesson within its learning objective rather than expanding the product scope.

## 15. Implementation Procedure

### Phase 1 — Repository inspection

- Inspect current curriculum registration and lesson conventions.
- Confirm available global lesson orders.
- Identify existing concept registrations.
- Review the curriculum for overlapping exercises.
- Inspect the relevant Rustshire architecture and source code.
- Identify infrastructure or validation limitations.

### Phase 2 — Arc design

Before authoring individual lessons, establish:

- The smallest coherent final runtime.
- Its functional requirements.
- The authoritative state owner.
- Responsibility and dependency boundaries.
- The final public API.
- The intended behavior of each operation.
- The cumulative project-snapshot progression.
- The editable artifact for every lesson.
- The primary concept and behavioral contract for every lesson.
- Appropriate validation modes.
- Deliberate simplifications relative to Rustshire.

Design the final runtime first, but introduce its functionality incrementally.

Ensure every proposed lesson fits the 5–10-minute duration.

Record the arc design in a maintained arc specification consistent with the existing Rust Daily specification conventions.

### Phase 3 — Lesson authoring

Register and author the arc using existing curriculum scaffolding and source conventions.

For each lesson:

1. Prepare its cumulative project snapshot.
2. Select exactly one editable artifact.
3. Author the concrete engineering scenario.
4. Write precise task instructions.
5. Implement meaningful behavioral tests.
6. Implement the reference solution.
7. Author three progressive hints.
8. Write the completion explanation.
9. Validate the reference solution.
10. Review the lesson against the curriculum rubric.
11. Confirm continuity with the previous lesson.

Work through lessons in order.

Validate incrementally rather than generating all 31 lessons before checking their correctness.

### Phase 4 — Arc-wide review

Review the complete arc for:

- Architectural consistency.
- Functional coherence.
- Project continuity.
- Duplicate concepts and exercises.
- Clear engineering scenarios.
- Unambiguous instructions.
- Realistic duration.
- Appropriate difficulty.
- Idiomatic reference implementations.
- Unnecessary complexity.
- Broken or overly restrictive tests.
- Preservation of earlier behavior.
- Accurate curriculum metadata.

Review the completed simulation as a coherent Rust project, not merely as a collection of individually passing exercises.

### Phase 5 — Final validation

Run the repository's current required curriculum authoring and validation commands.

At minimum, subject to current repository conventions:

```bash
scripts/curriculum/validate-source
scripts/curriculum/generate
scripts/curriculum/check-generated
scripts/test-lesson-solutions.sh lessons/authoritative-world
scripts/curriculum/author-check
```

Run additional affected checks where required by `AGENTS.md`.

Do not manually edit generated frontend lesson JSON as canonical source.

Update generated curriculum documentation through the existing generation mechanism.

Resolve every failure before declaring implementation complete.

If a required check cannot be executed, report the exact blocker and distinguish unverified work from passing validation.

## 16. Acceptance Criteria

The implementation is complete only when:

- [ ] One new 31-lesson arc is registered.
- [ ] Lessons correspond to December 1–31 and occupy the correct global curriculum positions.
- [ ] All five pedagogical chapters are represented.
- [ ] Every lesson addresses a concrete engineering requirement or problem within the same game simulation runtime.
- [ ] Every lesson has exactly one primary architectural concept.
- [ ] Every lesson is realistically solvable in 5–10 minutes.
- [ ] Every lesson exposes exactly one editable artifact.
- [ ] Supporting context follows the existing project-snapshot model.
- [ ] The project evolves coherently throughout the arc.
- [ ] Earlier behavior is preserved or explicitly migrated.
- [ ] Scenarios explain what is being implemented and why.
- [ ] Instructions are concrete and unambiguous.
- [ ] Every lesson contains three progressive hints.
- [ ] Every reference solution compiles.
- [ ] All behavioral tests pass against reference solutions.
- [ ] All applicable compile-fail validations pass.
- [ ] Concept registrations are valid and nonredundant.
- [ ] Generated content matches canonical lesson sources.
- [ ] Required curriculum validation and authoring gates pass.
- [ ] No unrelated application or infrastructure changes are introduced.
- [ ] The final runtime supports authoritative actors, controller intents, shared combat mechanics, independent loot operations, deterministic timing and randomness, deferred navigation results, and immutable semantic outcomes.
- [ ] The final runtime contains no unnecessary abstractions or infrastructure.

## 17. Final Implementation Report

Provide a concise implementation report containing:

- Registered arc ID, lesson range, and total lesson count.
- Summary of the implemented runtime and its functional behavior.
- Summary of the final architecture and ownership model.
- Complete lesson sequence with titles, primary concepts, editable artifacts, difficulty, and estimated duration.
- Deliberate simplifications relative to Rustshire.
- Any deviations from the proposed curriculum and their rationale.
- Validation commands executed and their actual results.
- Remaining limitations or unverified requirements.
- Files created or modified.

Do not claim success for checks that were not executed.

Do not create commits, push changes, or modify Rustshire unless explicitly authorized.

## 18. Governing Principle

The project must not exist merely as an excuse to demonstrate architectural patterns.

Each architectural decision must solve a concrete problem arising from the functional requirements of the evolving runtime.

The arc must teach the learner to distinguish between:

- A design that Rust permits.
- A design that protects meaningful invariants.
- A design that solves an actual engineering problem.
- A design that is unnecessarily complicated.

The success of the arc should be measured by the architectural judgment it develops, not by the number of abstractions, patterns, traits, or lines of Rust introduced.

**Build the smallest coherent game simulation runtime that teaches all 31 architectural lessons well.**
