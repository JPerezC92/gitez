# gitez — Cipher

## Instruction sources

- Shared rules loaded by this project's editor configuration (`.opencode/opencode.jsonc` → `instructions`): `.aicore/core/knowledge/agent-contract.md` and `.aicore/core/knowledge/agent-rules.md`. They own the shared conduct, the conventions, the workflow entry and the ownership rules; this file does not restate them.
- Distributed by the upstream core: every path bound in `.aicore/core.yaml` — all of `.aicore/core/`, the `.agents/skills/**` files the bindings list, `.opencode/opencode.jsonc` and `.opencode/agents/herald.md`. Ownership and edit rules: `agent-rules.md` → `## Upstream and project ownership`.
- Project-owned: this file and `README.md`. Nothing else in the repository is project documentation.

## Project

`gitez` 0.1.0 — a Rust TUI (edition 2021, `ratatui` 0.29 / `crossterm` 0.28) that manages multiple GitHub accounts on one machine: it generates ed25519 SSH keys, writes `~/.ssh/config` host blocks, writes `~/.gitconfig-<alias>` files and `includeIf` conditions, tests the SSH connection per account, and binds each account to root folders by writing a managed `.envrc` for `direnv` plus a `gh` configuration directory. Source layout: `src/git/`, `src/ssh/`, `src/ui/`, `src/tui.rs`, `src/app.rs`, `src/account.rs`, `src/main.rs`, plus `src/direnv.rs`, `src/folders.rs`, `src/gh.rs` and `src/ui/folders.rs`.

## Complexity level (`C11`): L2

The crate is **L2**. It carries several cooperating responsibilities — Git configuration, SSH key generation and SSH configuration, the account model, terminal handling and the screens — split into responsibility-named modules for practical reasons, with no layer tree. The excluded obligations for L2 and the fallback for a stack with no guide are stated in `C11` and in `.aicore/core/architecture/README.md`; the core ships no Rust implementation or testing guide, so uncovered concerns follow the agnostic contract (`C`/`T` rules) and the applicable shapes directly.

## Roster

Two agents exist: **Cipher** (this runtime, primary execution) and **Herald** (`.opencode/agents/herald.md`, Release Manager and sole Git/GitHub executor). The specialist review procedures are skills — `code-review`, `dependency-review`, `visual-review` — not separate agents.

## Environment and verified checks

- Build: `cargo build --release` — verified, finished successfully. Rust unit tests: `cargo test` — verified 29 passed, 0 failed; they live under `src/` as inline `#[cfg(test)]` modules (`src/ui/add.rs`, `src/git/config.rs`, `src/direnv.rs`, `src/folders.rs`).
- The skill packages under `.agents/skills/` are distributed core content and keep the structure they ship with. They run on Node.js `>=24.12.0` with pnpm; a suite runs with `pnpm --dir .agents/skills/<skill> exec vitest run` — verified for `op-model`: 22 passed.
- This repository contains no Python.

## Tooling

Adoption of `.aicore/core/tooling/README.md` at the project root, following that document's own procedure (2026-12-06).

- **Formatter** — `biome.json` extends `./.aicore/core/tooling/biome.base.json`. Scope is the project-owned surface only: `.aicore/`, `.agents/` and `.opencode/` are excluded because they are distributed content; `output/`, `target/`, `node_modules/` and `.secrets/` are already excluded through the base's `vcs.useIgnoreFile`. Verified: 5 files checked, no fixes applied.
- **Linter** — `.oxlintrc.json` extends `./.aicore/core/tooling/oxlint.base.json` with `options.typeAware: true`, `env.node`, the `node` plugin and the project's `ignorePatterns`. Run at adoption: 170 files, 0 diagnostics, 117 rules. Coverage includes the six skill packages' TypeScript read-only; a finding there is reported to the upstream owner and never fixed here.
- **EditorConfig** — `.editorconfig` is a byte-identical copy of `.aicore/core/tooling/editorconfig` (SHA-256 `215DBC01A8057681570E3F195ED88A47B1321629254F2B3CD3F7F0F5B4DF4F9A`), `root = true` and every canonical section kept.
- **Commands** — `pnpm format`, `pnpm format:check`, `pnpm lint`, and `pnpm verify` (`format:check` then `lint`; it never writes). `lint:fix` is not declared because it would write to distributed TypeScript, and `typecheck` is not declared because the project owns no TypeScript and no root `tsconfig.json` exists; each skill package carries its own `tsconfig.json` extending `tsconfig.node-direct.json`.
- **Dependencies** — exact pins `@biomejs/biome` 2.6.8, `oxlint` 1.93.0, `oxlint-tsgolint` 7.0.2007, `typescript` 6.0.3; `pnpm-lock.yaml` is tracked.
- **Risk** — this is a dependency-surface change: four new devDependencies, all MIT or Apache-2.0, no `preinstall`/`install`/`postinstall`/`prepare` hook, 39 committed integrity entries, `pnpm audit` clean. It installs nothing into the application, touches no Git history and no distributed file; rollback is deleting `package.json`, `pnpm-lock.yaml`, `biome.json`, `.oxlintrc.json` and `node_modules/`.

## Registers and records

- Known-problem and symptom catalogs (distributed): `.aicore/core/knowledge/diagnostics/problems.md` and `symptoms.md`.
- **Accepted-debt register: none.** `.aicore/core/knowledge/debt-policy.md` holds the register requirement and no entries; no path is declared here and no register file exists. The former `.aicore/core/knowledge/debt.md` is gone. Creating a register is a user decision.
- **Incident routing document: none.** `.aicore/core/knowledge/escalation-policy.md` requires the project's own routing document; none exists and the project runs no ticket system.
- **ODD records: none yet.** No `odd/tasks/` or `odd/features/` file exists; the templates are `.aicore/core/odd/{tasks,features}/_template.md`.
- `output/` is gitignored and holds local delivery and audit artifacts for past work. It is evidence history, not project documentation.

## Supporting evidence

`.aicore/reconciliation/init.yaml` records the initial synchronization (`core_revision` `79a985b5`). Its entries describe the actions of that run; several files it lists (`agents.md`, `escalation.md`, `debt.md`, `architecture-decision-workflow.md` and thirteen `.opencode/agents/*.md` files) are no longer present, so the record describes past sync activity rather than the current file set.
