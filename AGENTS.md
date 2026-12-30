# Repository Guidelines

## Scope & Local Instructions
This root guide applies to the whole repository. More specific instructions live
in subdirectories and take precedence for files under that tree:

- `backend/AGENTS.md`: Rust, Actix, runner, and backend architecture rules.
- `frontend/AGENTS.md`: React, TypeScript, PWA, browser storage, and content UI rules.

Keep root guidance about workspace structure, lesson authoring, validation, and
cross-cutting repository practices.

## Project Structure & Module Organization
This repository is organized as a workspace. Root files are repo/workspace
concerns such as `.github/`, `.gitignore`, `AGENTS.md`, `Makefile`, and
`mise.toml`. The React PWA lives in `frontend/`; the Actix validation service
lives in `backend/`; runner images and related assets live in `docker/`;
canonical lesson sources live in `lessons/`; and maintained product,
curriculum, and deployment documentation lives in `docs/`.

Treat these as generated or dependency output unless a task explicitly targets
them: `frontend/dist/`, `frontend/node_modules/`, `backend/target/`,
`frontend/src/content/*.json`, `frontend/public/content/lessons/*.json`,
coverage output, and `*.tsbuildinfo`.

## Common Commands
- `make dev-full`: build the Podman runner and start frontend and backend.
- `make format`, `make lint`, `make test`: format, lint, and test the backend.
- `make smoke-runner`: exercise the running backend through HTTP and Podman.
- `cd frontend && npm install`: install pinned frontend dependencies.
- `make dev-frontend`: start only the Vite development server.
- `cd frontend && npm run build`: type-check and build the frontend.
- `cd frontend && npm run test`: run frontend Vitest tests.
- `cd frontend && npm run preview`: serve the built frontend locally.
- `scripts/curriculum/author-check`: run the normal local authoring gate.
- `scripts/curriculum/validate-source`: validate canonical lesson sources.
- `scripts/curriculum/generate --check`: verify generated content parity without writes.
- `scripts/curriculum/check-generated`: run generated parity, refs, and runtime content checks.
- `scripts/test-lesson-solutions.sh lessons`: run all authored lesson solutions.

## Spec Loop

Active implementation specifications live under `specs/` and use numbered
Markdown names such as `specs/001-feature-name.md`. Spec Loop is configured by
the schema-v3 `.spec-loop.toml` profile, uses the Pi backend, and stores reviewed
plans under `.spec-loop/plans/`. A spec is temporary implementation input; fold
its durable behavior into maintained code and documentation, then remove it
after the work ships.

Plans and feature specs are temporary artifacts and must not be kept in
version control. Existing maintained documentation, including files under
`docs/`, is the source of truth for the current implemented state. After work
ships, update that documentation and remove the corresponding plan and spec;
do not retain them as historical records.

## Lesson Authoring Rules
Author lessons under `lessons/` and regenerate frontend content; do not edit
generated lesson JSON directly as the source of truth. A lesson may compile a
multi-file project snapshot, but it must expose exactly one editable artifact.
All other project files should be read-only context or tests.

Learners must write every new piece of application code. Authors may supply
tests, but each lesson must explicitly ask learners to implement every change
its reference solution introduces.

- Start a new project or source file with only a prompt comment.
- For a continuing project, copy the previous lesson's complete authored
  reference solution into the starter. Never use the learner's submission.
  Preserve every existing application file exactly, including read-only files,
  even when the editable file changes or the project continues into a new arc.
- Compare each starter with the preceding reference project during review.
  If a lesson needs code learners haven't written yet, have them write it in
  that lesson or add a prerequisite lesson first.

Lessons should mimic plausible work a Rust engineer might encounter in a real
project. Avoid contrived data shapes, throwaway helper APIs, tuple/string maps,
or toy workflows that exist only to demonstrate syntax. Prefer scenarios around
validation, conversion, parsing, configuration, service boundaries, persistence,
collection handling, request/response mapping, and error propagation. When a
domain type already exists in an arc, continue using it instead of switching to
ad hoc structures.

For lesson changes, run:

```text
scripts/curriculum/validate-source
scripts/curriculum/generate
scripts/curriculum/check-generated
scripts/test-lesson-solutions.sh lessons/<affected-arc-or-lesson>
```

For quick changed-work feedback, use `scripts/curriculum/author-check`; it
validates source, checks generated parity, checks generated content, and runs
changed lesson solutions against `origin/main`.

If source validation or scaffolding scripts changed, also run:

```text
cd frontend && npm run content:scaffold-lesson:test
cd frontend && npm run content:validate-source:test
```

## Validation Expectations
- Backend changes: run `make format`, `make lint`, and `make test`.
- Frontend changes: run `cd frontend && npm run build`, `npm run test`, and the
  required Fallow checks from `frontend/`: `yes | npx fallow duplication`,
  `yes | npx fallow dead-code`, and `yes | npx fallow health`.
- Lesson/content changes: run the content pipeline and affected lesson solution
  tests listed above.
- Runner, Docker, config, or deployment changes: run the relevant backend checks
  plus `make smoke-runner` when the local environment can run Podman.
- Docs-only changes: do not run full format/lint/test suites unless executable
  examples, generated docs, build configuration, or code/content behavior
  changed. Run `git diff --check`; report broader checks as not run.

## Commit & Pull Request Guidelines
Use clear imperative commit subjects, for example `Add lesson draft reset`.
Keep subjects under about 72 characters and group related changes. Pull
requests should include a short summary, validation steps, linked issue or spec
section, and screenshots or short clips for UI changes. Call out content-schema,
dependency-set, runner-image, and deployment changes explicitly.

## Security & Configuration Tips
Drafts are saved in browser `localStorage`; do not store secrets, tokens, or
account data there. Submitted Rust is untrusted and must continue to run through
the restricted rootless Podman boundary. Keep runtime configuration out of
lesson content unless it is intentionally public.
