//! Manage `~/.gitconfig` conditional includes and per-account
//! `~/.gitconfig-<alias>` files.
//!
//! In the global gitconfig we add a managed block like:
//!
//! ```text
//! # >>> gitez: work
//! [includeIf "gitdir:~/work/"]
//!     path = ~/.gitconfig-work
//! # <<< gitez: work
//! ```
//!
//! The included file contains the account's name + email and points
//! Git at the right SSH host alias for fetch/push:
//!
//! ```text
//! [user]
//!     name = Your Name
//!     email = you@example.com
//! [core]
//!     sshCommand = ssh -i ~/.ssh/id_ed25519_work -F ~/.ssh/config
//! [url "git@github.com-work:"]
//!     insteadOf = git@github.com:
//! ```
//!
//! The `insteadOf` rewrite means even repos cloned with the plain
//! `git@github.com:...` URL get routed through the correct SSH host
//! when they live under the account's folder.

use std::fs;
use std::path::{Path, PathBuf};

use color_eyre::eyre::{eyre, Result};

use crate::account::Account;
use crate::ssh::config::display_path;

const BEGIN_PREFIX: &str = "# >>> gitez:";
const END_PREFIX: &str = "# <<< gitez:";

pub fn gitconfig_path() -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| eyre!("Could not locate home directory"))?;
    Ok(home.join(".gitconfig"))
}

pub fn per_account_path(alias: &str) -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| eyre!("Could not locate home directory"))?;
    Ok(home.join(format!(".gitconfig-{alias}")))
}

fn read_gitconfig() -> Result<String> {
    read_at(&gitconfig_path()?)
}

fn read_at(path: &Path) -> Result<String> {
    if !path.exists() {
        return Ok(String::new());
    }
    Ok(fs::read_to_string(path)?)
}

fn write_gitconfig(contents: &str) -> Result<()> {
    let path = gitconfig_path()?;
    fs::write(path, contents)?;
    Ok(())
}

/// Write the per-account gitconfig file and add the includeIf block to
/// the main gitconfig.
pub fn upsert_account(account: &Account) -> Result<()> {
    write_per_account_file(account)?;

    for folder in &account.folders {
        fs::create_dir_all(folder)?;
    }

    let main = read_gitconfig()?;
    write_gitconfig(&with_folders(&main, &account.alias, &account.folders))?;
    Ok(())
}

/// Remove the per-account file and the includeIf block.
pub fn remove_account(alias: &str) -> Result<()> {
    let main = read_gitconfig()?;
    let updated = remove_block(&main, alias);
    if updated != main {
        write_gitconfig(&updated)?;
    }
    let per_path = per_account_path(alias)?;
    if per_path.exists() {
        fs::remove_file(per_path)?;
    }
    Ok(())
}

/// Folders registered for `alias` in the main gitconfig.
pub fn folders_for(alias: &str) -> Result<Vec<PathBuf>> {
    Ok(folders_in_block(&read_gitconfig()?, alias))
}

/// Every managed account and its folders, in block order.
pub fn list_managed_folders() -> Result<Vec<(String, Vec<PathBuf>)>> {
    let main = read_gitconfig()?;
    let mut accounts: Vec<(String, Vec<PathBuf>)> = Vec::new();
    for line in main.lines() {
        if let Some(rest) = line.trim_start().strip_prefix(BEGIN_PREFIX) {
            let alias = rest.trim().to_string();
            if accounts.iter().any(|(known, _)| known == &alias) {
                continue;
            }
            let folders = folders_in_block(&main, &alias);
            accounts.push((alias, folders));
        }
    }
    Ok(accounts)
}

/// Registered roots flattened to `(alias, folder)` pairs, for conflict checks.
pub fn registered_folders() -> Result<Vec<(String, PathBuf)>> {
    Ok(list_managed_folders()?
        .into_iter()
        .flat_map(|(alias, folders)| {
            folders
                .into_iter()
                .map(move |folder| (alias.clone(), folder))
        })
        .collect())
}

/// Create the folder and register it for `alias`.
pub fn add_folder(alias: &str, folder: &Path) -> Result<()> {
    fs::create_dir_all(folder)?;
    add_folder_in(&gitconfig_path()?, alias, folder)
}

/// Drop a folder from `alias`, keeping the rest.
pub fn remove_folder(alias: &str, folder: &Path) -> Result<()> {
    remove_folder_in(&gitconfig_path()?, alias, folder)
}

fn add_folder_in(path: &Path, alias: &str, folder: &Path) -> Result<()> {
    let mut folders = folders_in_block(&read_at(path)?, alias);
    if folders
        .iter()
        .any(|known| crate::folders::same(known, folder))
    {
        return Ok(());
    }
    folders.push(folder.to_path_buf());
    write_folders_in(path, alias, &folders)
}

fn remove_folder_in(path: &Path, alias: &str, folder: &Path) -> Result<()> {
    let folders: Vec<PathBuf> = folders_in_block(&read_at(path)?, alias)
        .into_iter()
        .filter(|known| !crate::folders::same(known, folder))
        .collect();
    write_folders_in(path, alias, &folders)
}

fn write_folders_in(path: &Path, alias: &str, folders: &[PathBuf]) -> Result<()> {
    let contents = read_at(path)?;
    fs::write(path, with_folders(&contents, alias, folders))?;
    Ok(())
}

fn write_per_account_file(account: &Account) -> Result<()> {
    let path = per_account_path(&account.alias)?;
    let key_display = display_path(&account.key_path);
    let contents = format!(
        "[user]\n    \
         name = {name}\n    \
         email = {email}\n\
         [core]\n    \
         sshCommand = ssh -i {key} -F ~/.ssh/config\n\
         [url \"git@{host}:\"]\n    \
         insteadOf = git@github.com:\n",
        name = account.name,
        email = account.email,
        key = key_display,
        host = account.host_alias(),
    );
    fs::write(path, contents)?;
    Ok(())
}

fn render_include_block_for(alias: &str, folders: &[PathBuf]) -> String {
    let include_target = format!("~/.gitconfig-{alias}");
    let mut block = format!("{BEGIN_PREFIX} {alias}\n");
    for folder in folders {
        let folder_display = display_folder(folder);
        block.push_str(&format!(
            "[includeIf \"gitdir:{folder_display}\"]\n    path = {include_target}\n",
        ));
    }
    block.push_str(&format!("{END_PREFIX} {alias}\n"));
    block
}

/// Replace the managed block of `alias` with one holding `folders`.
fn with_folders(contents: &str, alias: &str, folders: &[PathBuf]) -> String {
    let mut out = remove_block(contents, alias);
    if folders.is_empty() {
        return out;
    }
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(&render_include_block_for(alias, folders));
    out
}

/// Folders named by the managed block of `alias`.
fn folders_in_block(contents: &str, alias: &str) -> Vec<PathBuf> {
    let mut in_block = false;
    let mut folders = Vec::new();
    for line in contents.lines() {
        if !in_block && is_marker(line, BEGIN_PREFIX, alias) {
            in_block = true;
            continue;
        }
        if in_block && is_marker(line, END_PREFIX, alias) {
            break;
        }
        if !in_block {
            continue;
        }
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("[includeIf \"gitdir:") {
            let folder = rest.trim_end_matches("\"]");
            folders.push(expand_folder(folder));
        }
    }
    folders
}

/// Turn a `gitdir:` matcher back into an absolute path.
fn expand_folder(text: &str) -> PathBuf {
    if let Some(rest) = text.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(text)
}

/// Format a folder path for inclusion in a gitdir matcher: forward
/// slashes, trailing slash, `~` if under home.
fn display_folder(folder: &Path) -> String {
    let mut s = display_path(folder);
    if !s.ends_with('/') {
        s.push('/');
    }
    s
}

fn remove_block(contents: &str, alias: &str) -> String {
    let mut out = String::new();
    let mut skipping = false;
    for line in contents.lines() {
        if !skipping && is_marker(line, BEGIN_PREFIX, alias) {
            skipping = true;
            continue;
        }
        if skipping && is_marker(line, END_PREFIX, alias) {
            skipping = false;
            continue;
        }
        if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    out
}

/// True when the line is gitez's marker for exactly `alias`.
fn is_marker(line: &str, prefix: &str, alias: &str) -> bool {
    line.trim_start()
        .strip_prefix(prefix)
        .map(|rest| rest.trim() == alias)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_round_trips_folder_names() {
        let folders = vec![PathBuf::from("/srv/work"), PathBuf::from("/srv/lab")];
        let block = render_include_block_for("work", &folders);
        assert!(block.contains("[includeIf \"gitdir:/srv/work/\"]"));
        assert!(block.contains("path = ~/.gitconfig-work"));
        assert_eq!(folders_in_block(&block, "work"), folders);
    }

    #[test]
    fn with_folders_replaces_only_its_own_block() {
        let base = with_folders("", "work", &[PathBuf::from("/srv/work")]);
        let both = with_folders(&base, "personal", &[PathBuf::from("/home/me/dev")]);
        let only_personal = with_folders(&both, "work", &[]);

        assert!(!only_personal.contains("gitdir:/srv/work/"));
        assert!(only_personal.contains("gitdir:/home/me/dev/"));
        assert_eq!(folders_in_block(&only_personal, "personal").len(), 1);
    }

    #[test]
    fn folders_in_block_ignores_other_accounts() {
        let contents = with_folders(
            &with_folders("", "work", &[PathBuf::from("/srv/work")]),
            "personal",
            &[PathBuf::from("/home/me/dev")],
        );
        assert_eq!(
            folders_in_block(&contents, "work"),
            vec![PathBuf::from("/srv/work")]
        );
    }

    #[test]
    fn empty_folders_remove_the_block() {
        let contents = with_folders("", "work", &[PathBuf::from("/srv/work")]);
        assert!(with_folders(&contents, "work", &[]).is_empty());
    }

    #[test]
    fn marker_match_is_exact() {
        let contents = with_folders("", "personal-work", &[PathBuf::from("/srv/a")]);
        let updated = with_folders(&contents, "personal", &[PathBuf::from("/srv/b")]);
        assert_eq!(
            folders_in_block(&updated, "personal-work"),
            vec![PathBuf::from("/srv/a")]
        );
    }

    #[test]
    fn add_and_remove_folder_on_disk() {
        let path = std::env::temp_dir().join(format!("gitez-gitconfig-{}", std::process::id()));
        let _ = fs::remove_file(&path);
        fs::write(&path, with_folders("", "work", &[PathBuf::from("/srv/work")])).unwrap();

        add_folder_in(&path, "personal", Path::new("/home/me/dev")).unwrap();
        add_folder_in(&path, "personal", Path::new("/home/me/dev/")).unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            folders_in_block(&contents, "personal"),
            vec![PathBuf::from("/home/me/dev")]
        );
        assert_eq!(
            folders_in_block(&contents, "work"),
            vec![PathBuf::from("/srv/work")]
        );

        add_folder_in(&path, "personal", Path::new("/home/me/lab")).unwrap();
        remove_folder_in(&path, "personal", Path::new("/home/me/dev")).unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            folders_in_block(&contents, "personal"),
            vec![PathBuf::from("/home/me/lab")]
        );
        assert_eq!(folders_in_block(&contents, "work").len(), 1);

        let _ = fs::remove_file(&path);
    }
}
