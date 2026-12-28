//! Puts the git commit in `DUEL_GIT_COMMIT` (`version`: for duel log headers,
//! and the title screen of a build that isn't a release), checks the tag a
//! release is built with (`DUEL_VERSION`, from the environment only), and
//! builds in what the game is configured with at build time:
//!
//! - `DUEL_TELEMETRY_URL`: the telemetry server (none: logs are never sent).
//! - `DUEL_TELEMETRY_KEY`: its bootstrap key, else `telemetry/keys/telemetry.key`
//!   (see `telemetry/keys/README.md`).
//! - `DUEL_SAVE_KEY`: the key save files are signed with (`datfile`).
//! - `DUEL_UPDATE_REPO`: the GitHub repo (`owner/name`) the game updates from
//!   (`update`; none: the game's own).
//!
//! Each comes from the environment, else from `.env` at the repository root
//! (`KEY=value` lines; never committed, see `.env.example`).

use std::process::Command;

/// The settings built in from the environment or `.env`.
const BUILT_IN: [&str; 4] = ["DUEL_TELEMETRY_URL", "DUEL_TELEMETRY_KEY", "DUEL_SAVE_KEY", "DUEL_UPDATE_REPO"];

fn main() {
    println!("cargo:rerun-if-env-changed=DUEL_GIT_COMMIT");
    println!("cargo:rerun-if-env-changed=DUEL_VERSION");
    if let Ok(tag) = std::env::var("DUEL_VERSION")
        && !tag.is_empty()
        && !is_version(&tag)
    {
        panic!("DUEL_VERSION is {tag:?}: it must be a release's tag, such as v0.4.0");
    }
    // Watched only once it is there: cargo reruns a build script every time
    // for a missing file. A new `.env` is picked up by the next change to a
    // watched variable or file (or `cargo clean -p duel_core`).
    if std::path::Path::new("../.env").exists() {
        println!("cargo:rerun-if-changed=../.env");
    }
    let dotenv = dotenv();
    for name in BUILT_IN {
        println!("cargo:rerun-if-env-changed={name}");
        // rustc sees a variable that is set itself; one from `.env` is passed on.
        if std::env::var_os(name).is_none()
            && let Some(v) = dotenv.iter().find(|(k, _)| k == name).map(|(_, v)| v).filter(|v| !v.is_empty())
        {
            println!("cargo:rustc-env={name}={v}");
        }
    }
    let set = |name: &str| std::env::var(name).ok().or_else(|| dotenv.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())).is_some_and(|v| !v.trim().is_empty());
    telemetry_key(set("DUEL_TELEMETRY_KEY"));
    // A release without it signs saves with the development key: they work,
    // but anyone's other build reads and writes them.
    if std::env::var("PROFILE").as_deref() == Ok("release") && !set("DUEL_SAVE_KEY") {
        println!("cargo:warning=no DUEL_SAVE_KEY: this release signs save files with the development key");
    }
    if std::env::var("DUEL_GIT_COMMIT").is_ok() {
        return;
    }
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    // Rebuild when HEAD moves: this checkout's HEAD file, and the branch it
    // is on. Not all of refs/heads, which every worktree shares: a commit on
    // any other branch would rebuild the crate (and everything above it).
    let mut watch = vec!["HEAD".to_string()];
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        // A packed ref has no file of its own, and cargo reruns build
        // scripts every time for a missing file: watch all of refs/heads.
        let loose = git(&["rev-parse", "--git-path", &branch]).is_some_and(|p| std::path::Path::new(&p).exists());
        watch.push(if loose { branch } else { "refs/heads".to_string() });
    }
    for p in &watch {
        if let Some(path) = git(&["rev-parse", "--git-path", p]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(commit) = git(&["rev-parse", "--short", "HEAD"]) {
        println!("cargo:rustc-env=DUEL_GIT_COMMIT={commit}");
    }
}

/// Whether `tag` is `vX.Y.Z`, or `vX.Y.Z-beta.1` for a pre-release (semver, and
/// each number fits the byte the compiled scripts have for it).
fn is_version(tag: &str) -> bool {
    let v = tag.strip_prefix('v').unwrap_or(tag);
    let (release, pre) = v.split_once('-').map_or((v, None), |(r, p)| (r, Some(p)));
    let plain = |n: &str| n == "0" || !n.starts_with('0');
    let digits = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    let numbers: Vec<&str> = release.split('.').collect();
    numbers.len() == 3
        && numbers.iter().all(|n| digits(n) && plain(n) && n.parse::<u8>().is_ok())
        && pre.is_none_or(|p| p.split('.').all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && (!digits(id) || plain(id))))
}

/// `.env` at the repository root, as `(key, value)` pairs.
fn dotenv() -> Vec<(String, String)> {
    let text = std::fs::read_to_string("../.env").unwrap_or_default();
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.strip_prefix("export ").unwrap_or(l).split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').trim_matches('\'').to_string()))
        .collect()
}

/// The telemetry key: `DUEL_TELEMETRY_KEY` (`set`), else
/// `telemetry/keys/telemetry.key`.
fn telemetry_key(set: bool) {
    // The folder (always there) is watched, so adding the key rebuilds.
    println!("cargo:rerun-if-changed=../telemetry/keys");
    if set {
        return;
    }
    if let Ok(key) = std::fs::read_to_string("../telemetry/keys/telemetry.key") {
        let key = key.trim();
        if !key.is_empty() && key.bytes().all(|b| b.is_ascii_graphic()) {
            println!("cargo:rustc-env=DUEL_TELEMETRY_KEY={key}");
            return;
        }
    }
    // Say so: such a build logs duels but can never send them.
    if std::env::var_os("CARGO_FEATURE_UPLOAD").is_some() {
        println!(
            "cargo:warning=no telemetry key (DUEL_TELEMETRY_KEY or telemetry/keys/telemetry.key): \
             this build won't send duel logs; see telemetry/keys/README.md"
        );
    }
}
