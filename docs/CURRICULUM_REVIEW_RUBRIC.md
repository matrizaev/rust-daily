# Curriculum Review Rubric

Status: maintained authoring checklist for new and revised lessons.

## Purpose

Use this rubric before accepting a new arc or expanding an existing one. It
keeps curriculum growth aligned with the product contract: focused lessons,
realistic Rust, one editable artifact, deterministic validation, and cumulative
arc continuity.

This rubric is a review tool. It is not learner-facing content.

## Review Outcomes

Each arc review should end in one of three states:

- `approve`: ready to merge after normal validation passes.
- `revise`: concept, task, validation, or continuity issues need author edits.
- `reject`: arc duplicates existing coverage, violates product constraints, or
  cannot fit focused daily lessons.

## Arc-Level Checklist

Before reviewing individual lessons, confirm the arc:

- has a clear final API, module, service, or behavior slice;
- extends existing curriculum instead of repackaging implemented coverage;
- builds toward work a Rust engineer could plausibly encounter in a real
  project, even when examples are intentionally small;
- has 5-8 focused lessons unless there is a specific reason to differ;
- keeps one active codebase that evolves lesson by lesson;
- preserves earlier public behavior unless the lesson explicitly teaches a
  migration;
- starts each new source file with only a prompt comment and carries forward
  every existing file from the previous authored reference project, including
  read-only files and projects that continue across arcs;
- gives learners a complete behavior to implement or test. Combine isolated
  line edits with the related work and teach missing prerequisites first;
- avoids hidden archived modules such as `previous_solution` or dead-code
  wrappers;
- states what remains intentionally out of scope;
- does not teach a framework convention as if it were a Rust language rule.

## Lesson-Level Checklist

Every lesson in the arc must pass these checks.

### Concept Focus

- The lesson has one primary concept.
- Scenario, instructions, hints, tests, and explanation all point to that same
  concept.
- Supporting syntax or libraries do not become a second hidden lesson.
- The concept ID and concept description match the task.

### Real-World Fit

- The lesson mimics a plausible project situation such as validation,
  conversion, parsing, configuration, service boundaries, persistence,
  collection handling, request/response mapping, or error propagation.
- The task does not introduce contrived data shapes, helper APIs, or toy
  workflows solely to demonstrate syntax.
- New types and functions fit the arc's existing domain model. If a domain type
  already exists, the lesson should use it instead of switching to ad hoc tuples,
  strings, maps, or placeholder records.
- Simplifications are acceptable, but names, ownership choices, and behavior
  should still resemble production Rust. Author notes should call out any
  deliberate simplification.
- Tests exercise behavior that matters in the stated scenario, not only the
  mechanical presence of a language feature.

### Starter And Task Alignment

- Instructions name the editable file when it is not `src/lib.rs`.
- Every API, type, function, or module named in the task exists in starter code
  or is clearly something the learner must create.
- The starter has enough context to make the edit without guessing unseen
  architecture.
- The task fits a 5-10 minute focused edit.
- Exactly one artifact is editable.

### Validation Alignment

- Public tests validate the behavior described in the task.
- Run the generated solution through the same structural checks as a learner
  submission. Confirm that the untouched starter fails at least one check.
- Try one incomplete implementation and one equivalent alternative. A missing
  behavior should fail, while a different local name or example should pass
  unless the task explicitly requires that spelling or value.
- Structural checks target the editable file and avoid overfitting incidental
  formatting.
- Compile-fail cases, when present, prove a real public API contract.
- Expected diagnostics are stable enough to review and maintain.
- Tests check public outcomes instead of private implementation details unless
  syntax or API shape is the concept.

### Hints And Explanation

- Hint 1 points to the relevant code or idea.
- Hint 2 names the trait, API, pattern, or design move.
- Hint 3 includes solution code that matches the authored solution exactly.
- Completion explanation says why this solution is idiomatic here.
- No hint or explanation claims the lesson teaches universally perfect Rust.

### Reference Solution Quality

- The authored solution compiles and passes public tests.
- Code is clear, direct, and reviewable.
- Ownership, borrowing, allocation, errors, and trait choices are deliberate.
- No unnecessary abstraction, macro cleverness, cloning, panics, or broad
  generic bounds.
- Derives are used when deriving is the normal idiomatic choice.
- Manual implementations are used only when their behavior is the lesson.

### Continuity

- Compare every starter file with the preceding authored reference project,
  including read-only files and projects that span multiple arcs. New files
  begin with a prompt comment. Authors may supply tests.
- Compare the solution diff with today's task. Introduce constants, imports,
  helpers and module declarations only when the learner has a reason to
  write them. Check each dependency before its file becomes read-only.
- Arc step, arc length, global order, and concept references are consistent.
- Later lessons do not silently remove behavior taught earlier.

### Tone And Scope

- The task describes a concrete engineering situation.
- Reject lessons whose scenario is a thin wrapper around a language feature or
  whose domain object exists only to make the check pass.
- Claims are scoped: "for this API" or "in this boundary" instead of "always".
- The lesson avoids folklore and preference claims that tests cannot support.
- Author notes record tradeoffs, validation risks, and likely wrong solutions.

## Required Validation

For lesson or arc changes, run the standard content pipeline:

```text
scripts/curriculum/validate-source
scripts/curriculum/generate
scripts/curriculum/check-generated
```

For affected lessons, run solution tests from the repository root:

```text
scripts/test-lesson-solutions.sh lessons/<arc>
```

For normal changed-work validation, `scripts/curriculum/author-check` runs the
source, generated-content, and changed-solution gates against `origin/main`.

If scaffolder or source-validation behavior changed, also run:

```text
cd frontend && npm run content:scaffold-lesson:test
cd frontend && npm run content:validate-source:test
```

## Review Template

Use this short summary in PRs or review notes:

```text
Arc:
Outcome: approve | revise | reject

Concept focus:
- [ ] one primary concept per lesson
- [ ] concepts extend existing coverage

Real-world fit:
- [ ] scenario reflects plausible project work
- [ ] no contrived data shapes or throwaway helper APIs
- [ ] new code fits the arc's existing domain model

Task and starter:
- [ ] instructions match starter exactly
- [ ] exactly one editable artifact per lesson
- [ ] edit scope fits 5-10 minutes

Validation:
- [ ] tests match task
- [ ] structural checks are focused
- [ ] the revealed answer passes and the untouched starter fails
- [ ] compile-fail cases prove public contracts, if used

Solution:
- [ ] reference code is idiomatic for this context
- [ ] no unnecessary cleverness or overclaiming

Continuity:
- [ ] every existing starter file matches the preceding reference project
- [ ] the task accounts for all new application code in the solution
- [ ] earlier behavior remains active

Validation commands:
- [ ] content validation/generation/checks pass
- [ ] affected lesson solutions pass
```
