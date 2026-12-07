//! The `.envrc` block that points `gh` at an account's configuration.
//!
//! gitez writes only the block: running `direnv allow` authorises code to be
//! executed in the user's shell, so that decision stays with the user.
//!
//! ```text
//! # >>> gitez: work
//! if [ -n "$USERPROFILE" ]; then
//!     export GH_CONFIG_DIR="$USERPROFILE/.config/gh-work"
//! else
//!     export GH_CONFIG_DIR="$HOME/.config/gh-work"
//! fi
//! # <<< gitez: work
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use color_eyre::eyre::Result;

const BEGIN_PREFIX: &str = "# >>> gitez:";
const END_PREFIX: &str = "# <<< gitez:";

pub fn envrc_path(folder: &Path) -> PathBuf {
    folder.join(".envrc")
}

/// Managed block for `alias`. `$USERPROFILE` is set by Git's bash on Windows
/// and yields a path `gh.exe` understands; Unix falls back to `$HOME`.
pub fn render_block(alias: &str) -> String {
    let mut block = String::new();
    block.push_str(&format!("{BEGIN_PREFIX} {alias}\n"));
    block.push_str("if [ -n \"$USERPROFILE\" ]; then\n");
    block.push_str(&format!(
        "    export GH_CONFIG_DIR=\"$USERPROFILE/.config/gh-{alias}\"\n"
    ));
    block.push_str("else\n");
    block.push_str(&format!(
        "    export GH_CONFIG_DIR=\"$HOME/.config/gh-{alias}\"\n"
    ));
    block.push_str("fi\n");
    block.push_str(&format!("{END_PREFIX} {alias}\n"));
    block
}

/// Replace the managed block for `alias` in `contents`, keeping every other
/// line untouched.
pub fn upsert_block(contents: &str, alias: &str) -> String {
    let mut out = remove_block(contents, alias);
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(&render_block(alias));
    out
}

/// Drop the managed block for `alias` and any blank line it leaves behind.
pub fn remove_block(contents: &str, alias: &str) -> String {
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

/// Write (or refresh) the managed block in `<folder>/.envrc`.
pub fn upsert(folder: &Path, alias: &str) -> Result<()> {
    let path = envrc_path(folder);
    let existing = if path.exists() {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let updated = upsert_block(&existing, alias);
    if updated != existing {
        fs::write(&path, updated)?;
    }
    Ok(())
}

/// Remove the managed block; delete the file only when nothing else remains.
pub fn remove(folder: &Path, alias: &str) -> Result<()> {
    let path = envrc_path(folder);
    if !path.exists() {
        return Ok(());
    }
    let existing = fs::read_to_string(&path)?;
    let updated = remove_block(&existing, alias);
    if updated == existing {
        return Ok(());
    }
    if updated.trim().is_empty() {
        fs::remove_file(&path)?;
    } else {
        fs::write(&path, updated)?;
    }
    Ok(())
}

/// True when the folder's `.envrc` carries gitez's block for `alias`.
pub fn has_block(folder: &Path, alias: &str) -> bool {
    match fs::read_to_string(envrc_path(folder)) {
        Ok(contents) => contents
            .lines()
            .any(|line| is_marker(line, BEGIN_PREFIX, alias)),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_exports_both_platforms() {
        let block = render_block("work");
        assert!(block.starts_with("# >>> gitez: work\n"));
        assert!(block.contains("export GH_CONFIG_DIR=\"$USERPROFILE/.config/gh-work\""));
        assert!(block.contains("export GH_CONFIG_DIR=\"$HOME/.config/gh-work\""));
        assert!(block.trim_end().ends_with("# <<< gitez: work"));
    }

    #[test]
    fn upsert_keeps_user_content() {
        let existing = "export EDITOR=vim\n";
        let updated = upsert_block(existing, "work");
        assert!(updated.starts_with("export EDITOR=vim\n"));
        assert!(updated.contains(&render_block("work")));
    }

    #[test]
    fn upsert_is_idempotent() {
        let first = upsert_block("", "work");
        let second = upsert_block(&first, "work");
        assert_eq!(first, second);
    }

    #[test]
    fn upsert_replaces_the_previous_block() {
        let stale = "# >>> gitez: work\nexport GH_CONFIG_DIR=\"/old/gh-work\"\n# <<< gitez: work\n";
        let updated = upsert_block(stale, "work");
        assert!(!updated.contains("/old/gh-work"));
        assert_eq!(updated.matches("# >>> gitez: work").count(), 1);
    }

    #[test]
    fn remove_block_leaves_other_lines() {
        let contents = "export EDITOR=vim\n\n# >>> gitez: work\nexport X=1\n# <<< gitez: work\n";
        assert_eq!(remove_block(contents, "work"), "export EDITOR=vim\n");
    }

    #[test]
    fn remove_block_on_only_block_is_empty() {
        let contents = render_block("work");
        assert!(remove_block(&contents, "work").trim().is_empty());
    }

    #[test]
    fn remove_block_ignores_other_accounts() {
        let contents = upsert_block(&upsert_block("", "work"), "personal");
        let without_work = remove_block(&contents, "work");
        assert!(!without_work.contains("gh-work"));
        assert!(without_work.contains("gh-personal"));
    }

    #[test]
    fn markers_match_the_exact_alias() {
        let contents = upsert_block("", "personal-work");
        assert_eq!(contents, remove_block(&contents, "personal"));
    }

    #[test]
    fn upsert_and_remove_preserve_other_lines_on_disk() {
        let dir = std::env::temp_dir().join(format!("gitez-direnv-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        upsert(&dir, "work").unwrap();
        assert!(has_block(&dir, "work"));

        fs::write(envrc_path(&dir), "export EDITOR=vim\n").unwrap();
        upsert(&dir, "work").unwrap();
        let contents = fs::read_to_string(envrc_path(&dir)).unwrap();
        assert!(contents.contains("export EDITOR=vim"));
        assert!(contents.contains("gh-work"));

        remove(&dir, "work").unwrap();
        assert!(!has_block(&dir, "work"));
        assert!(envrc_path(&dir).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_deletes_a_file_holding_only_the_block() {
        let dir = std::env::temp_dir().join(format!("gitez-direnv-only-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        upsert(&dir, "work").unwrap();
        remove(&dir, "work").unwrap();
        assert!(!envrc_path(&dir).exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
