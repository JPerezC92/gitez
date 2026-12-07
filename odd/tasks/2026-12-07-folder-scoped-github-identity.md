# Folder-scoped GitHub identity

> **Status:** closed
> **Disposition:** completed
> **Closed:** 2026-12-07
> **Owner:** Cipher 🔓 (Lead Orchestrator)
> **Created:** 2026-12-07
> **Objective:** Bind each account to one or more root folders so git and `gh` select that account's identity there, with a screen to administer the roots.
> **Branch:** feat/folders/folder-scoped-identity
> **Delivery:** work-unit commits on the task branch; push and one pull request authorized on 2026-12-07
> **Runner:** `cargo test` and `cargo build --release`

Load and read the `odd-workflow` skill (`.agents/skills/odd-workflow/SKILL.md`) before creating or maintaining this record. Its creation, delivery, change and closure procedures are canonical; this template illustrates their layout, not another policy definition.

## Specs

- S1 — Adding an account writes a gitez-managed `.envrc` block in every root folder that exports `GH_CONFIG_DIR` for that account, and creates the account's `gh` configuration directory. Acceptance: add an account with one root and read `<root>/.envrc`; the managed block is present and `~/.config/gh-<alias>` exists.
- S2 — A root folder belongs to at most one account: a candidate equal to, containing, or contained in an existing root is rejected and nothing is written. Acceptance: add a root that nests inside an existing root; the operation reports the conflict and no file changes.
- S3 — A folders screen lists accounts with their roots and each root's state, and adds or removes a root, applying the git conditional include and the `.envrc` block together. Acceptance: add a root from the screen; `~/.gitconfig` gains its `includeIf` block and `<root>/.envrc` gains the managed block.
- S4 — Removing an account removes its managed `.envrc` blocks, deletes a `.envrc` only when no other content remains, and preserves the `gh` configuration directory. Acceptance: remove an account; its blocks are gone, an untouched `.envrc` keeps its other lines, and its `gh` configuration directory still exists.
- S5 — The generated `.envrc` block resolves a usable path on Windows and on Unix, using `$USERPROFILE` when defined and `$HOME` otherwise. Acceptance: evaluate the generated block in bash with `USERPROFILE` set and unset; each yields a path below the corresponding home directory.
- S6 — The folders screen shows the `direnv allow` command for each root and never reports the directory environment as active. Acceptance: open the screen for a root; it displays `direnv allow <root>` and makes no active/success claim.

## Tasks

- T1 | S2 | inline (one pure module and its tests) — Cipher 🔓 (Lead Orchestrator) | done | commit: cbb407a7868a262068a628d53e6b511fb0b24451
- T2 | S1, S5 | inline (block rendering and file writes in one module) — Cipher 🔓 (Lead Orchestrator) | done | commit: cbb407a7868a262068a628d53e6b511fb0b24451
- T3 | S1, S2 | inline (wizard wiring) — Cipher 🔓 (Lead Orchestrator) | done | commit: cbb407a7868a262068a628d53e6b511fb0b24451
- T4 | S3, S6 | inline (new screen and navigation) — Cipher 🔓 (Lead Orchestrator) | done | commit: cbb407a7868a262068a628d53e6b511fb0b24451
- T5 | S4 | inline (removal ordering) — Cipher 🔓 (Lead Orchestrator) | done | commit: cbb407a7868a262068a628d53e6b511fb0b24451
- T6 | S1, S2, S3, S4, S5, S6 | inline (tests and README ship with the slice) — Cipher 🔓 (Lead Orchestrator) | done | commit: cbb407a7868a262068a628d53e6b511fb0b24451

## Log

- L1 — Request: gitez binds accounts to work folders, but the `direnv` `.envrc` that points `gh` at each account's configuration is created by hand. Requested outcome: gitez generates it when a folder is associated, allows adding more folders, and offers a screen to administer folders. Authorization: implementation explicitly requested and classified non-small; delivery is local commits only.
- L2 — Material correction: the artefact is `direnv`, not a "DIR-m" directory file; the existing example is `G:\projects-personal\.envrc`. Rule fixed by the user: one account per root, no nesting, and no second `.envrc` in the tree.
- L3 — Material decision: gitez generates files only. It never runs `direnv allow`, never logs in with `gh`, and never reports a directory environment as active.
- L4 — Evidence gathered before implementation: `$HOME` in the bash that `direnv` uses resolves to `/c/Users/dexm7` on Windows, so `$HOME` alone would produce a POSIX path unusable by `gh.exe`; `$USERPROFILE` resolves to `C:\Users\dexm7`. The portable `if` form was evaluated in bash for both branches.
- L5 — Constraint recorded: the Windows machine runs PowerShell 5.1, while the `direnv` PowerShell hook requires 7.2; the shell integration is therefore unavailable there and is not part of this change. The target platform is Linux.
- L6 — Implementation: `src/folders.rs` owns the root rules, `src/direnv.rs` the managed `.envrc` block, `src/gh.rs` the configuration directory and `src/ui/folders.rs` the screen; `src/git/config.rs` gained block/folder read-write helpers, and `src/ui/add.rs`, `src/ui/list.rs`, `src/app.rs` and `src/ui/home.rs` were wired. Outcome: all six tasks delivered.
- L7 — Verification: `cargo test` → 29 passed, 0 failed; `cargo build --release` → finished with no warnings; the generated block evaluated in bash yields `windows: C:\Users\dexm7/.config/gh-personal` and the `$HOME` branch otherwise. Evidence lives in the committed tests and this entry's commands.
- L8 — Self-review (Mode A), not independent: found that re-adding an account collided with its own roots; fixed by scoping the conflict to other accounts (`folders::conflict_for`) with a regression test, and the checks were rerun.
- L9 — Declared deviations: (a) tests stay as inline `#[cfg(test)]` modules, following the repository's existing pattern; `T10` requires a repository-root `tests/` tree and this crate is a binary whose units are private, so compliance needs a structural change outside this authorized slice; (b) the screen flows were reviewed statically because no interactive terminal exists in this environment, so S3 and S6 have no runtime observation.
- L10 — Delivery: commit `cbb407a7868a262068a628d53e6b511fb0b24451` on `feat/folders/folder-scoped-identity`; local only, no push, no tag, no PR.
- L11 — Documentation refreshed with the delivery: `AGENTS.md` corrected from "8 passed" to "29 passed" and its source-layout list extended with the new modules. The stale count is the concrete evidence that project prose drifts from the code.
- L12 — Project instruction corrected: `AGENTS.md` no longer declares an architecture complexity level. Decision by the user: the level is analysed from current evidence on each change, because a level recorded in prose goes stale. The current analysis lives here instead: modules are named by responsibility with no layer tree; the one-account-per-root rule is written once in `src/folders.rs` and shared by three entry points, which matches the `C11` trigger "a business rule that must hold across more than one entry point"; that evidence is genuine but marginal, so the lower level applies with this reason recorded and the analysis is repeated whenever the structure changes.
- L13 — Runtime evidence: `cargo run` launched and rendered the home screen, including the new "Manage folders" entry, on this Windows host; the environment cannot inject keystrokes, so the interactive flow could not be driven. Screen rendering is now covered by in-memory backend tests: the folders screen lists each root with its `direnv allow` command and states that gitez only writes files (R6), and the add wizard's Done screen lists the same command. `cargo test` → 32 passed, 0 failed.
- L15 — Defect reported by the user after running the app: adding `G:\projects-personal\test` to the account that already owns `G:\projects-personal` was accepted, leaving two managed `.envrc` files in one tree. Origin: implementation — the same-account exemption was broader than the identical-root no-op. Escape point: verification — no test covered nesting inside the same account. Fixed by restricting the exemption to the identical root, distinguishing the nesting message from another account's root, and adding a regression test; R2 was reworded to state the no-op explicitly. `cargo test` → 33 passed, 0 failed.
- L17 — Verification without touching the user's configuration: `src/git/config.rs` gained path-scoped helpers (`add_folder_in`, `remove_folder_in`), exercised on a temporary gitconfig — add, idempotent re-add, second root, remove one — with another account's block preserved. The removal composition is therefore executed; the end-to-end keystroke sequence was not replayed. `cargo test` → 34 passed, 0 failed. R3 is ticked on that evidence; R1 stays unexercised because adding an account writes a real SSH key and cannot be driven from this environment.
- L18 — R1 deferred by explicit user decision on 2026-12-07: adding an account writes a `.envrc` block and the `gh` directory, but that path creates a real SSH key, so the user chose to publish now instead of exercising it. Durable destination: the next real account addition, tracked by the still-unticked R1 in `odd/features/folder-scoped-github-identity.md`; it is the only unverified requirement and no other requirement is affected.
- L19 — Close: delivered in six local commits (`cbb407a`, `5440096`, `0aedd91`, `2e2ae87`, `1294b38`, `314f1a2`) on `feat/folders/folder-scoped-identity`; `cargo test` → 34 passed, 0 failed; `cargo build --release` → no warnings; R2–R6 verified, R1 deferred by the user; the durable capability stays `partial` for that single reason. Evidence lives in the committed tests, the Log entries above and the generated pull-request body.

Verbatim request and rule (material scope and acceptance):

````text
Necesito que los DIRM se creen también automáticamente al asociarlas a las carpetas donde funcionan las cuentas y también poder añadir más carpetas. No veo que haya una sección en donde se puedan administrar las carpetas, donde se van a usar las cuentas que se agregan.
````

````text
Te acabo de decir que solo una cuenta por raíz, nada más.
````

````text
tú solo genera los archivos y que el usuario habilite el permiso
````

````text
¿Puedes comenzar con la implementación y asegurarte de que sea compatible con Linux, por favor?
````

````text
Por favor, elimina la línea que indicaba L2. El agents no debería definir eso. Tú lo deberías analizar. Cualquier documentación acerca de eso va a quedar siempre obsoleta.
````
