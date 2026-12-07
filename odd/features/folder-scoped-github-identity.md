# Folder-scoped GitHub identity

gitez binds each GitHub account to one or more root folders. Inside a bound root, git applies the account's identity through a conditional include, and `gh` uses the account's own configuration directory through a direnv-managed `.envrc`.

**Status:** not started

## Requirements

- [ ] R1 — Adding an account writes a gitez-managed `.envrc` block in every root folder that exports `GH_CONFIG_DIR` for that account, and creates the account's `gh` configuration directory.
- [ ] R2 — A root folder belongs to at most one account: a folder equal to, containing, or contained in an existing root is rejected without writing anything.
- [ ] R3 — A folders screen lists accounts with their roots and each root's state, and adds or removes a root, applying the git conditional include and the `.envrc` block together.
- [ ] R4 — Removing an account removes its managed `.envrc` blocks, deletes a `.envrc` only when no other content remains, and preserves the `gh` configuration directory.
- [ ] R5 — The generated `.envrc` block resolves a usable path on Windows and on Unix, using `$USERPROFILE` when defined and `$HOME` otherwise.
- [ ] R6 — The folders screen shows the `direnv allow` command for each root and never reports the directory environment as active.
