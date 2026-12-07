//! Root-folder rules.
//!
//! A root folder belongs to one account only: no candidate may equal, contain
//! or sit inside another registered root. Paths are compared by component, so
//! `~/dev` and `~/dev/` are the same root, and on Windows the comparison
//! ignores case.

use std::path::{Component, Path, PathBuf};

/// Comparable form of a path: no `.` components, no separators and, on
/// Windows, lowercased so `G:\Dev` and `g:\dev` match.
fn components(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(part) => {
                let text = part.to_string_lossy().into_owned();
                Some(if cfg!(windows) { text.to_lowercase() } else { text })
            }
            Component::CurDir => None,
            Component::ParentDir => Some(String::from("..")),
            Component::RootDir => Some(String::from("/")),
            Component::Prefix(prefix) => {
                Some(prefix.as_os_str().to_string_lossy().to_lowercase())
            }
        })
        .collect()
}

/// True when both paths name the same root, or one contains the other.
pub fn overlaps(a: &Path, b: &Path) -> bool {
    let a = components(a);
    let b = components(b);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let shared = a.len().min(b.len());
    a[..shared] == b[..shared]
}

/// True when both paths name exactly the same root.
pub fn same(a: &Path, b: &Path) -> bool {
    components(a) == components(b)
}

/// First registered root that conflicts with `candidate`: a nested root, or a
/// root of another account. Re-adding the identical root to the account that
/// already owns it stays a no-op.
pub fn conflict_for<'a>(
    candidate: &Path,
    alias: &str,
    registered: &'a [(String, PathBuf)],
) -> Option<(&'a str, &'a Path)> {
    registered
        .iter()
        .find(|(owner, root)| !(owner == alias && same(candidate, root)) && overlaps(candidate, root))
        .map(|(owner, root)| (owner.as_str(), root.as_path()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots() -> Vec<(String, PathBuf)> {
        vec![
            ("personal".to_string(), PathBuf::from("/home/me/dev")),
            ("work".to_string(), PathBuf::from("/srv/work")),
        ]
    }

    #[test]
    fn same_root_with_trailing_separator() {
        assert!(same(Path::new("/home/me/dev"), Path::new("/home/me/dev/")));
        assert!(!same(Path::new("/home/me/dev"), Path::new("/home/me/dev2")));
    }

    #[test]
    fn nesting_is_a_conflict_in_both_directions() {
        let roots = roots();
        let inside = PathBuf::from("/home/me/dev/project");
        let parent = PathBuf::from("/home");

        assert_eq!(
            conflict_for(&inside, "work", &roots).map(|(a, _)| a),
            Some("personal")
        );
        assert_eq!(
            conflict_for(&parent, "work", &roots).map(|(a, _)| a),
            Some("personal")
        );
        assert!(conflict_for(Path::new("/home/me/other"), "work", &roots).is_none());
    }

    #[test]
    fn sibling_prefix_is_not_a_conflict() {
        let roots = roots();
        assert!(conflict_for(Path::new("/srv/workshop"), "personal", &roots).is_none());
    }

    #[test]
    fn dot_components_are_ignored() {
        assert!(overlaps(
            Path::new("/home/me/./dev/"),
            Path::new("/home/me/dev")
        ));
    }

    #[test]
    fn re_registering_the_same_account_is_allowed() {
        let roots = roots();
        assert!(conflict_for(Path::new("/home/me/dev"), "personal", &roots).is_none());
        assert!(conflict_for(Path::new("/home/me/dev"), "work", &roots).is_some());
    }

    #[test]
    fn nesting_within_the_same_account_is_rejected() {
        let roots = roots();
        let nested = PathBuf::from("/home/me/dev/project");
        let parent = PathBuf::from("/home");

        assert_eq!(
            conflict_for(&nested, "personal", &roots).map(|(a, _)| a),
            Some("personal")
        );
        assert_eq!(
            conflict_for(&parent, "personal", &roots).map(|(a, _)| a),
            Some("personal")
        );
    }

    #[test]
    fn empty_path_conflicts_with_nothing() {
        assert!(!overlaps(Path::new(""), Path::new("/home/me/dev")));
    }
}
