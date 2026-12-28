//! Updating the game from its GitHub releases.
//!
//! Each release (`tools/release.py`) has three files:
//! - `ygo-rogue.zip`: the whole game, under `YGO Rogue - Deck Edition/`;
//! - `manifest.json`: every file of the game ([`Manifest`]), with its
//!   sha256, and the files the release removed since the one before;
//! - `vX.Y.Z.patch`: a zip of the files added or changed since the release
//!   before, both games included, laid out as the game's folder is.
//!
//! On boot the game:
//! 1. [`fetch_releases`] and [`plan`]: the highest version above its own,
//!    reached by applying each newer release's patch in turn, or from the
//!    full zip when a patch is missing or the patches outweigh it;
//! 2. [`stage`]: downloads into `update/`, unpacks into `update/files/`
//!    (without the other platform's game), checks every file against the
//!    target's manifest (taking any that don't match from the full zip),
//!    and writes `update/staged.json` last: the update is ready;
//! 3. [`apply`]: moves the staged files into place (a file in use, like the
//!    running game, is moved aside to `<name>.old` first), deletes the
//!    removed files and `update/`; then the game starts itself again.
//!
//! A boot that finds `update/staged.json` applies it before anything else
//! (an apply cut short is picked up where it stopped), and [`cleanup`]
//! deletes the `.old` files a past update left.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The GitHub repo releases come from (`DUEL_UPDATE_REPO` when built, to
/// try updates on a fork).
pub const REPO: &str = match option_env!("DUEL_UPDATE_REPO") {
    Some(r) if !r.is_empty() => r,
    _ => "NinjaPhase/ygo-rogue-deck",
};
/// A release's assets.
pub const MANIFEST: &str = "manifest.json";
pub const FULL_ZIP: &str = "ygo-rogue.zip";
/// The full zip's folder.
pub const FULL_TOP: &str = "YGO Rogue - Deck Edition/";
/// The games, at the top of the game's folder.
pub const WINDOWS_GAME: &str = "YGO Rogue.exe";
pub const LINUX_GAME: &str = "ygo-rogue";
/// Where an update is staged, in the game's folder.
pub const DIR: &str = "update";
const STAGED: &str = "staged.json";
const FILES: &str = "files";
/// The `.old` files a past update left (in use then), one per line.
const OLD_LIST: &str = ".update-old";

/// A release's patch's file name: `v0.2.0.patch`.
pub fn patch_name(tag: &str) -> String {
    format!("{tag}.patch")
}

/// This platform's game.
pub fn own_game() -> &'static str {
    if cfg!(windows) { WINDOWS_GAME } else { LINUX_GAME }
}

/// The other platform's game: never installed here.
fn other_game() -> &'static str {
    if cfg!(windows) { LINUX_GAME } else { WINDOWS_GAME }
}

/// This build's version.
pub fn current() -> Version {
    Version::parse(crate::version::NUMBER).expect("build.rs checks the version is semver")
}

/// A release's version from its tag (`v1.2.3`).
pub fn tag_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

// ---- GitHub -------------------------------------------------------------

/// A release, as GitHub's API has it.
#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

impl Release {
    fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }
}

const USER_AGENT: &str = "ygo-rogue-updater";

/// The repo's releases (the newest 100), drafts left out.
pub fn fetch_releases() -> Result<Vec<Release>, String> {
    let agent = crate::net::agent(Some(Duration::from_secs(8)), None);
    let mut res = agent
        .get(format!("https://api.github.com/repos/{REPO}/releases?per_page=100"))
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub's releases: {e}"))?;
    let releases: Vec<Release> = res.body_mut().read_json().map_err(|e| format!("GitHub's releases: {e}"))?;
    Ok(releases.into_iter().filter(|r| !r.draft).collect())
}

/// Downloads a URL into `to`, telling `progress` each chunk's size; it
/// returns false to stop. Tests give local bytes instead.
pub trait Fetch {
    fn fetch(&self, url: &str, to: &mut dyn Write, progress: &mut dyn FnMut(u64) -> bool) -> Result<(), String>;
}

/// Over HTTPS.
pub struct Http;

impl Fetch for Http {
    fn fetch(&self, url: &str, to: &mut dyn Write, progress: &mut dyn FnMut(u64) -> bool) -> Result<(), String> {
        // No limit on the whole download, but no read may hang.
        let agent = crate::net::agent(None, Some(Duration::from_secs(30)));
        let res = agent.get(url).header("User-Agent", USER_AGENT).call().map_err(|e| format!("{url}: {e}"))?;
        let mut body = res.into_body().into_reader();
        let mut buf = vec![0u8; 1 << 16];
        loop {
            let n = body.read(&mut buf).map_err(|e| format!("{url}: {e}"))?;
            if n == 0 {
                return Ok(());
            }
            to.write_all(&buf[..n]).map_err(|e| format!("writing {url}: {e}"))?;
            if !progress(n as u64) {
                return Err(CANCELLED.into());
            }
        }
    }
}

/// The error of a download `progress` stopped.
pub const CANCELLED: &str = "cancelled";

// ---- The manifest ---------------------------------------------------------

/// Every file of a release, by its path in the game's folder (`/`s).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub files: BTreeMap<String, Entry>,
    /// Files the release before had that this one doesn't.
    #[serde(default)]
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub sha256: String,
    pub size: u64,
}

/// A file's sha256, in hex.
pub fn file_sha256(path: &Path) -> io::Result<String> {
    let mut f = BufReader::new(File::open(path)?);
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Whether `path` is that file.
fn matches(path: &Path, e: &Entry) -> bool {
    fs::metadata(path).is_ok_and(|m| m.len() == e.size) && file_sha256(path).is_ok_and(|h| h.eq_ignore_ascii_case(&e.sha256))
}

// ---- The plan -------------------------------------------------------------

/// One release's patch, applied on the one before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub tag: String,
    pub patch: Asset,
    pub manifest: Asset,
}

/// What to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub version: Version,
    pub tag: String,
    /// The target's manifest.
    pub manifest: Asset,
    /// Each newer release's patch, oldest first; `None`: the full zip.
    pub steps: Option<Vec<Step>>,
    /// The target's full zip: all of it when there are no steps, else the
    /// files the patches got wrong.
    pub full: Option<Asset>,
}

impl Plan {
    /// The bytes it downloads, as planned (manifests aside).
    pub fn size(&self) -> u64 {
        match &self.steps {
            Some(steps) => steps.iter().map(|s| s.patch.size).sum(),
            None => self.full.as_ref().map_or(0, |a| a.size),
        }
    }
}

/// The update from `current`: to the highest version above it with a
/// manifest (pre-releases only with `allow_pre`), or none.
pub fn plan(current: &Version, releases: &[Release], allow_pre: bool) -> Option<Plan> {
    let mut newer: Vec<(Version, &Release)> = releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| tag_version(&r.tag_name).map(|v| (v, r)))
        .filter(|(v, _)| v > current)
        .collect();
    newer.sort_by(|a, b| a.0.cmp(&b.0));
    let pre = |v: &Version, r: &Release| r.prerelease || !v.pre.is_empty();
    let at = newer.iter().rposition(|(v, r)| (allow_pre || !pre(v, r)) && r.asset(MANIFEST).is_some())?;
    let (version, target) = &newer[at];
    // Every release on the way, pre-releases too: each patch is on the one
    // before.
    let steps: Option<Vec<Step>> = newer[..=at]
        .iter()
        .map(|(_, r)| {
            Some(Step {
                tag: r.tag_name.clone(),
                patch: r.asset(&patch_name(&r.tag_name))?.clone(),
                manifest: r.asset(MANIFEST)?.clone(),
            })
        })
        .collect();
    let full = target.asset(FULL_ZIP).cloned();
    let patch_bytes: Option<u64> = steps.as_ref().map(|s| s.iter().map(|s| s.patch.size).sum());
    let steps = match (&full, patch_bytes) {
        (Some(f), Some(bytes)) if bytes >= f.size => None,
        _ => steps,
    };
    if steps.is_none() && full.is_none() {
        return None;
    }
    Some(Plan {
        version: version.clone(),
        tag: target.tag_name.clone(),
        manifest: target.asset(MANIFEST)?.clone(),
        steps,
        full,
    })
}

// ---- Staging --------------------------------------------------------------

/// What `update/staged.json` holds: the files under `update/files/` to
/// move into place, and the files to delete.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Staged {
    pub version: String,
    pub files: Vec<String>,
    pub removed: Vec<String>,
}

/// Where the staged update is.
pub fn update_dir(root: &Path) -> PathBuf {
    root.join(DIR)
}

/// Whether an update is staged, ready to apply.
pub fn is_staged(root: &Path) -> bool {
    update_dir(root).join(STAGED).is_file()
}

/// Delete a staged update, or a part-staged one.
pub fn discard(root: &Path) {
    let _ = fs::remove_dir_all(update_dir(root));
}

/// Bytes done and bytes in all, as a download goes; return false to stop.
pub type Progress<'a> = &'a mut dyn FnMut(u64, u64) -> bool;

/// Download, unpack and check `plan` into `root`'s `update/` folder; on
/// success it's ready to [`apply`]. On failure the part-staged update is
/// left for the caller to [`discard`].
pub fn stage(plan: &Plan, root: &Path, net: &dyn Fetch, progress: Progress) -> Result<Staged, String> {
    let dir = update_dir(root);
    discard(root);
    let files = dir.join(FILES);
    fs::create_dir_all(&files).map_err(|e| format!("{}: {e}", files.display()))?;
    let manifest = fetch_manifest(net, &plan.manifest)?;
    let mut total = plan.size();
    let mut done = 0u64;
    let mut removed = BTreeSet::new();
    // Paths it may write: the target's files, without the other game.
    let wanted = |name: &str| manifest.files.contains_key(name) && name != other_game();

    if let Some(steps) = &plan.steps {
        for step in steps {
            let m = if step.manifest == plan.manifest { manifest.clone() } else { fetch_manifest(net, &step.manifest)? };
            removed.extend(m.removed);
            let tmp = dir.join("patch.tmp");
            download(net, &step.patch, &tmp, &mut done, total, progress)?;
            unzip(&tmp, "", &files, &|name| wanted(name))?;
            let _ = fs::remove_file(&tmp);
        }
    }

    // Every file of the target: staged or installed, it must match. Files
    // the patches didn't touch need only be there at their size (hashing
    // the whole game would take a while); without patches, all are hashed.
    let hash_installed = plan.steps.is_none();
    let bad: BTreeSet<String> = manifest
        .files
        .iter()
        .filter(|(name, _)| *name != other_game())
        .filter(|(name, e)| {
            let staged = files.join(name.as_str());
            if staged.is_file() {
                return !matches(&staged, e);
            }
            let installed = root.join(name.as_str());
            if hash_installed {
                !matches(&installed, e)
            } else {
                fs::metadata(&installed).map_or(true, |m| m.len() != e.size)
            }
        })
        .map(|(name, _)| name.clone())
        .collect();
    if !bad.is_empty() {
        let full = plan.full.as_ref().ok_or_else(|| format!("{} files don't match the release, and it has no full download", bad.len()))?;
        if plan.steps.is_some() {
            total += full.size;
        }
        let tmp = dir.join("full.tmp");
        download(net, full, &tmp, &mut done, total, progress)?;
        unzip(&tmp, FULL_TOP, &files, &|name| bad.contains(name))?;
        let _ = fs::remove_file(&tmp);
        if let Some(name) = bad.iter().find(|n| !matches(&files.join(n.as_str()), &manifest.files[n.as_str()])) {
            return Err(format!("{name} doesn't match the release"));
        }
    }

    // What's staged: everything under files/.
    let mut staged = Vec::new();
    list_files(&files, &files, &mut staged).map_err(|e| format!("{}: {e}", files.display()))?;
    staged.sort();
    let staged = Staged {
        version: manifest.version.clone(),
        files: staged,
        removed: removed.into_iter().filter(|r| !manifest.files.contains_key(r) && safe(r)).collect(),
    };
    let text = serde_json::to_string_pretty(&staged).map_err(|e| e.to_string())?;
    write_file(&dir.join(STAGED), text.as_bytes())?;
    Ok(staged)
}

fn fetch_manifest(net: &dyn Fetch, asset: &Asset) -> Result<Manifest, String> {
    let mut bytes = Vec::new();
    net.fetch(&asset.browser_download_url, &mut bytes, &mut |_| true)?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", asset.name))
}

/// Download `asset` to `to`, counting into `done` of `total`.
fn download(net: &dyn Fetch, asset: &Asset, to: &Path, done: &mut u64, total: u64, progress: Progress) -> Result<(), String> {
    let mut f = io::BufWriter::new(File::create(to).map_err(|e| format!("{}: {e}", to.display()))?);
    net.fetch(&asset.browser_download_url, &mut f, &mut |n| {
        *done += n;
        progress(*done, total.max(*done))
    })?;
    f.flush().map_err(|e| format!("{}: {e}", to.display()))
}

/// Whether a path from a release stays in the game's folder and keeps off
/// the player's saves and the update itself.
fn safe(name: &str) -> bool {
    let p = Path::new(name);
    !name.is_empty()
        && p.components().all(|c| matches!(c, std::path::Component::Normal(_)))
        && !["saves", "logs", DIR].iter().any(|top| p.starts_with(top))
}

/// Unpack the files of zip `zip` under `prefix` that `want` (by their path
/// without it) into `to`.
fn unzip(zip: &Path, prefix: &str, to: &Path, want: &dyn Fn(&str) -> bool) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| format!("{}: {e}", zip.display());
    let mut archive = zip::ZipArchive::new(BufReader::new(File::open(zip).map_err(|e| err(&e))?)).map_err(|e| err(&e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| err(&e))?;
        if entry.is_dir() {
            continue;
        }
        let Some(name) = entry.name().strip_prefix(prefix).map(str::to_string) else { continue };
        if !safe(&name) || !want(&name) {
            continue;
        }
        let dest = to.join(&name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let mut out = File::create(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        io::copy(&mut entry, &mut out).map_err(|e| format!("{name}: {e}"))?;
        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(mode & 0o777));
        }
    }
    Ok(())
}

/// The files under `dir`, as paths from `base` with `/`s.
fn list_files(base: &Path, dir: &Path, out: &mut Vec<String>) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let path = e?.path();
        if path.is_dir() {
            list_files(base, &path, out)?;
        } else if let Ok(rel) = path.strip_prefix(base) {
            out.push(rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"));
        }
    }
    Ok(())
}

/// Write `path` whole: to a temporary file, then renamed into place.
fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, path)).map_err(|e| format!("{}: {e}", path.display()))
}

// ---- Applying -------------------------------------------------------------

/// Move the staged update in `root`'s `update/` into place; returns its
/// version. A file that can't be replaced (in use, like the running game)
/// is moved aside to `<name>.old` (deleted by a later [`cleanup`]). Done
/// again after being cut short, it carries on: files already moved are
/// gone from `update/files/`.
pub fn apply(root: &Path) -> Result<String, String> {
    let dir = update_dir(root);
    let text = fs::read_to_string(dir.join(STAGED)).map_err(|e| format!("{}: {e}", dir.join(STAGED).display()))?;
    let staged: Staged = serde_json::from_str(&text).map_err(|e| format!("{STAGED}: {e}"))?;
    let files = dir.join(FILES);
    let mut old = Vec::new();
    for name in staged.files.iter().filter(|n| safe(n)) {
        let src = files.join(name);
        if !src.exists() {
            continue;
        }
        let dest = root.join(name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        if fs::rename(&src, &dest).is_ok() {
            continue;
        }
        let aside = set_aside(&dest).map_err(|e| format!("{name}: {e}"))?;
        old.push(aside);
        fs::rename(&src, &dest).map_err(|e| format!("{name}: {e}"))?;
    }
    for name in staged.removed.iter().filter(|n| safe(n)) {
        let path = root.join(name);
        if path.exists() && fs::remove_file(&path).is_err() {
            old.push(set_aside(&path).map_err(|e| format!("{name}: {e}"))?);
        }
    }
    remember_old(root, &old);
    fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(staged.version)
}

/// Move `path` to a free `<path>.old` name; returns it.
fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let mut name = path.as_os_str().to_owned();
    name.push(".old");
    let mut aside = PathBuf::from(&name);
    let mut n = 1;
    while aside.exists() && fs::remove_file(&aside).is_err() {
        n += 1;
        aside = PathBuf::from(format!("{}{n}", name.to_string_lossy()));
    }
    fs::rename(path, &aside)?;
    Ok(aside)
}

fn remember_old(root: &Path, old: &[PathBuf]) {
    if old.is_empty() {
        return;
    }
    let list = root.join(OLD_LIST);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&list) {
        for p in old {
            if let Ok(rel) = p.strip_prefix(root) {
                let _ = writeln!(f, "{}", rel.to_string_lossy());
            }
        }
    }
}

/// Delete the `.old` files past updates left (those still in use stay
/// listed, for next time).
pub fn cleanup(root: &Path) {
    let list = root.join(OLD_LIST);
    let Ok(text) = fs::read_to_string(&list) else { return };
    let left: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter(|l| {
            let p = root.join(l.trim());
            p.exists() && fs::remove_file(&p).is_err()
        })
        .collect();
    if left.is_empty() {
        let _ = fs::remove_file(&list);
    } else {
        let _ = fs::write(&list, left.join("\n") + "\n");
    }
}

#[cfg(test)]
mod tests;
