# gitez — Cipher

## Instruction sources

- Shared rules loaded by this project's editor configuration (`.opencode/opencode.jsonc` → `instructions`): `.aicore/core/knowledge/agent-contract.md` and `.aicore/core/knowledge/agent-rules.md`. They own the shared conduct, the conventions, the workflow entry and the ownership rules; this file does not restate them.
- Distributed by the upstream core: every path bound in `.aicore/core.yaml` — all of `.aicore/core/`, the `.agents/skills/**` files the bindings list, `.opencode/opencode.jsonc` and `.opencode/agents/herald.md`. Ownership and edit rules: `agent-rules.md` → `## Upstream and project ownership`.
- Project-owned: this file and `README.md`. Nothing else in the repository is project documentation.

## Project

`gitez` 0.1.0 — a Rust TUI (edition 2021, `ratatui` 0.29 / `crossterm` 0.28) that manages multiple GitHub accounts on one machine: it generates ed25519 SSH keys, writes `~/.ssh/config` host blocks, writes `~/.gitconfig-<alias>` files and `includeIf` conditions, and tests the SSH connection per account. Source layout: `src/git/`, `src/ssh/`, `src/ui/`, `src/tui.rs`, `src/app.rs`, `src/account.rs`, `src/main.rs`.

## Complexity level (`C11`): L2

The crate is **L2**. It carries several cooperating responsibilities — Git configuration, SSH key generation and SSH configuration, the account model, terminal handling and the screens — split into responsibility-named modules for practical reasons, with no layer tree. The excluded obligations for L2 and the fallback for a stack with no guide are stated in `C11` and in `.aicore/core/architecture/README.md`; the core ships no Rust implementation or testing guide, so uncovered concerns follow the agnostic contract (`C`/`T` rules) and the applicable shapes directly.

## Roster

Two agents exist: **Cipher** (this runtime, primary execution) and **Herald** (`.opencode/agents/herald.md`, Release Manager and sole Git/GitHub executor). The specialist review procedures are skills — `code-review`, `dependency-review`, `visual-review` — not separate agents.

## Environment and verified checks

- Build: `cargo build --release` — verified, finished successfully. Rust unit tests: `cargo test` — verified 8 passed, 0 failed; they live under `src/` (currently `src/ui/add.rs`).
- The skill packages under `.agents/skills/` are distributed core content and keep the structure they ship with. They run on Node.js `>=24.12.0` with pnpm; a suite runs with `pnpm --dir .agents/skills/<skill> exec vitest run` — verified for `op-model`: 22 passed.
- This repository contains no Python.

## Registers and records

- Known-problem and symptom catalogs (distributed): `.aicore/core/knowledge/diagnostics/problems.md` and `symptoms.md`.
- **Accepted-debt register: none.** `.aicore/core/knowledge/debt-policy.md` holds the register requirement and no entries; no path is declared here and no register file exists. The former `.aicore/core/knowledge/debt.md` is gone. Creating a register is a user decision.
- **Incident routing document: none.** `.aicore/core/knowledge/escalation-policy.md` requires the project's own routing document; none exists and the project runs no ticket system.
- **ODD records: none yet.** No `odd/tasks/` or `odd/features/` file exists; the templates are `.aicore/core/odd/{tasks,features}/_template.md`.
- `output/` is gitignored and holds local delivery and audit artifacts for past work. It is evidence history, not project documentation.

## Supporting evidence

`.aicore/reconciliation/init.yaml` records the initial synchronization (`core_revision` `79a985b5`). Its entries describe the actions of that run; several files it lists (`agents.md`, `escalation.md`, `debt.md`, `architecture-decision-workflow.md` and thirteen `.opencode/agents/*.md` files) are no longer present, so the record describes past sync activity rather than the current file set.
