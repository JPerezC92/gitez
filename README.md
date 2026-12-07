# gitez

A friendly TUI tool to manage multiple GitHub accounts on one machine.
Generates SSH keys, configures `~/.ssh/config`, and sets up git's
conditional includes so the right identity is used automatically based
on the folder a repo lives in.

## Features

- Add a new GitHub account (generate ed25519 SSH key, configure SSH + git)
- List configured accounts
- Remove an account (cleans SSH config + git includes + keyfiles)
- Test the SSH connection to GitHub for a given account
- Manage the root folders of an account (git include + `direnv` `.envrc` for `gh`)
- Migrate HTTPS → SSH (a scrollable guide for switching an existing repo's
  remote to the SSH alias gitez created)

## Build

```bash
cargo build --release
```

The binary will be at `target/release/gitez` (or `gitez.exe` on Windows).

## Usage

Just run it:

```bash
gitez
```

Use arrow keys (or `j`/`k`) to move, `Enter` to confirm, `Esc` or `q` to go
back / quit.

The **Migrate HTTPS → SSH** entry opens a read-only guide you scroll with
`↑`/`↓`. It covers why to switch, how to spot an HTTPS remote, the
`git remote set-url` command with your gitez alias, and how to verify the
result. gitez never edits your repositories.

The **Manage folders** entry lists each account's root folders. One account
owns a root: roots may not contain, or sit inside, another account's root.
Adding a root writes the git conditional include, creates
`~/.config/gh-<alias>` and writes a gitez-managed block in `<root>/.envrc`.

## How it works

When you add an account with alias `work`:

1. Generates `~/.ssh/id_ed25519_work` (+ `.pub`).
2. Adds a `Host github.com-work` block to `~/.ssh/config`.
3. Creates `~/.gitconfig-work` with your name/email + SSH key override.
4. Adds an `[includeIf "gitdir:..."]` block to `~/.gitconfig` pointing at
   the folder you chose (e.g. `~/work/`).
5. Creates `~/.config/gh-<alias>` and writes a `.envrc` block in each root
   that exports `GH_CONFIG_DIR` for that account.
6. Shows you the public key and opens GitHub's SSH keys page so you can
   paste it.

Clone with:

```bash
git clone git@github.com-work:org/repo.git
```

Any repo under your work folder picks up the right identity automatically.

## Folder roots, direnv and gh

A root folder belongs to one account. A candidate root that equals,
contains, or sits inside another account's root is rejected, so a tree never
carries two `.envrc` files.

`gh` reads its configuration directory from `GH_CONFIG_DIR`, so gitez writes
a managed block in `<root>/.envrc`:

```bash
# >>> gitez: work
if [ -n "$USERPROFILE" ]; then
    export GH_CONFIG_DIR="$USERPROFILE/.config/gh-work"
else
    export GH_CONFIG_DIR="$HOME/.config/gh-work"
fi
# <<< gitez: work
```

`$USERPROFILE` keeps the value usable by `gh.exe` on Windows; Unix falls back
to `$HOME`. The block is safe to live beside your own `.envrc` lines, and
removing the account removes only gitez's block.

gitez writes files and stops there: it never runs `direnv allow`, because
authorising a directory executes code in your shell, and it never runs
`gh auth login`. Each account authenticates once with its own configuration
directory:

```bash
cd <root>
direnv allow .
gh auth login
```

Removing an account deletes its managed `.envrc` blocks and keeps
`~/.config/gh-<alias>`, which holds the credentials.

