//! Which version this build is.
//!
//! A release is built with `DUEL_VERSION` set to its git tag (`v0.4.0`):
//! `tools/release.py` does it, in `.github/workflows/release.yml`. The tag is
//! then the version everywhere: on the title screen, for the updater, in duel
//! logs and in the compiled scripts. Any other build shows its commit
//! instead, and counts as the workspace's version (`Cargo.toml`), which only
//! has to match the compiled scripts in the repo.

/// The release's tag, in a release.
pub const TAG: Option<&str> = filled(option_env!("DUEL_VERSION"));

/// The commit it was built from (`build.rs`), if git could say.
pub const COMMIT: Option<&str> = filled(option_env!("DUEL_GIT_COMMIT"));

/// The version as a number: `0.4.0`.
pub const NUMBER: &str = match TAG {
    Some(tag) => match tag.as_bytes() {
        [b'v', ..] => tag.split_at(1).1,
        _ => tag,
    },
    None => env!("CARGO_PKG_VERSION"),
};

const fn filled(v: Option<&'static str>) -> Option<&'static str> {
    match v {
        Some(s) if !s.is_empty() => Some(s),
        _ => None,
    }
}

/// What the player is shown: the release's tag, else the commit.
pub fn label() -> &'static str {
    label_of(TAG, COMMIT)
}

fn label_of<'a>(tag: Option<&'a str>, commit: Option<&'a str>) -> &'a str {
    tag.or(commit).unwrap_or("Version Error")
}

/// `0.4.0` (or `0.4.0-beta.1`) as three numbers.
pub(crate) fn numbers(version: &str) -> [u8; 3] {
    let release = version.split(['-', '+']).next().unwrap_or("");
    let mut v = release.split('.').map(|p| p.parse::<u8>().unwrap_or(0));
    [v.next().unwrap_or(0), v.next().unwrap_or(0), v.next().unwrap_or(0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_is_shown_then_the_commit_then_an_error() {
        assert_eq!(label_of(Some("v0.4.0"), Some("a6d46e8")), "v0.4.0");
        assert_eq!(label_of(None, Some("a6d46e8")), "a6d46e8");
        assert_eq!(label_of(None, None), "Version Error");
        assert_eq!(filled(Some("")), None, "set to nothing is not set");
    }

    #[test]
    fn a_version_has_three_numbers() {
        assert_eq!(numbers("0.4.0"), [0, 4, 0]);
        assert_eq!(numbers("1.12.3-beta.1"), [1, 12, 3], "a pre-release's are its release's");
        assert!(!NUMBER.starts_with('v'));
    }
}
