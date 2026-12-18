use std::collections::HashMap;

use super::*;

fn asset(name: &str, size: u64) -> Asset {
    Asset { name: name.into(), browser_download_url: format!("https://example.test/{name}"), size }
}

/// A release `tag` with a manifest, a full zip of 1000 bytes and (if
/// `patch` isn't 0) a patch of that size.
fn release(tag: &str, prerelease: bool, patch: u64) -> Release {
    let mut assets = vec![asset(MANIFEST, 10), asset(FULL_ZIP, 1000)];
    if patch > 0 {
        assets.push(asset(&patch_name(tag), patch));
    }
    Release { tag_name: tag.into(), prerelease, draft: false, assets }
}

fn v(s: &str) -> Version {
    Version::parse(s).unwrap()
}

#[test]
fn the_highest_newer_release_is_the_target() {
    let rs = [release("v0.1.0", false, 50), release("v0.3.0", false, 50), release("v0.2.0", false, 50)];
    let p = plan(&v("0.1.0"), &rs, false).unwrap();
    assert_eq!(p.tag, "v0.3.0");
    let steps = p.steps.unwrap();
    assert_eq!(steps.iter().map(|s| s.tag.as_str()).collect::<Vec<_>>(), ["v0.2.0", "v0.3.0"]);
    assert!(plan(&v("0.3.0"), &rs, true).is_none(), "nothing above the current version");
}

#[test]
fn pre_releases_only_when_allowed_but_patched_through_either_way() {
    let rs = [release("v0.2.0", true, 50), release("v0.3.0-beta.1", false, 50), release("v0.2.1", false, 50)];
    // v0.3.0-beta.1 is a semver pre-release; v0.2.0 is a GitHub one.
    let p = plan(&v("0.1.0"), &rs, false).unwrap();
    assert_eq!(p.tag, "v0.2.1");
    assert_eq!(p.steps.unwrap().len(), 2, "the pre-release's patch is on the way");
    assert_eq!(plan(&v("0.1.0"), &rs, true).unwrap().tag, "v0.3.0-beta.1");
    assert!(plan(&v("0.1.0"), &[release("v0.2.0", true, 50)], false).is_none());
}

#[test]
fn a_missing_patch_or_heavy_patches_take_the_full_zip() {
    let p = plan(&v("0.1.0"), &[release("v0.2.0", false, 0), release("v0.3.0", false, 50)], true).unwrap();
    assert!(p.steps.is_none());
    assert_eq!(p.size(), 1000);
    let p = plan(&v("0.1.0"), &[release("v0.2.0", false, 600), release("v0.3.0", false, 600)], true).unwrap();
    assert!(p.steps.is_none(), "1200 bytes of patches against a 1000 byte zip");
    let p = plan(&v("0.1.0"), &[release("v0.2.0", false, 400), release("v0.3.0", false, 400)], true).unwrap();
    assert_eq!(p.size(), 800);
}

#[test]
fn a_release_without_a_manifest_is_no_target() {
    let mut r = release("v0.2.0", false, 50);
    r.assets.retain(|a| a.name != MANIFEST);
    assert!(plan(&v("0.1.0"), &[r], true).is_none());
}

// ---- Staging and applying, over local bytes ---------------------------------

/// URLs to bytes.
struct Local(HashMap<String, Vec<u8>>);

impl Fetch for Local {
    fn fetch(&self, url: &str, to: &mut dyn Write, progress: &mut dyn FnMut(u64) -> bool) -> Result<(), String> {
        let bytes = self.0.get(url).ok_or_else(|| format!("no {url}"))?;
        for chunk in bytes.chunks(7) {
            to.write_all(chunk).map_err(|e| e.to_string())?;
            if !progress(chunk.len() as u64) {
                return Err(CANCELLED.into());
            }
        }
        Ok(())
    }
}

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("duel-update-{tag}-{}", crate::log::new_id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(bytes).unwrap();
    }
    w.finish().unwrap().into_inner()
}

/// v0.2.0: `a` changed, `c` added, `gone` removed, both games new.
const NEW: &[(&str, &[u8])] = &[
    ("assets/a.txt", b"new a"),
    ("assets/b.txt", b"b"),
    ("assets/deep/c.txt", b"new c"),
    (WINDOWS_GAME, b"windows v2"),
    (LINUX_GAME, b"linux v2"),
];

/// An installed v0.1.0 at `root`, and v0.2.0's files (its patch as
/// `patch`) to fetch.
fn setup(root: &Path, patch: &[(&str, &[u8])]) -> (Plan, Local) {
    for (name, bytes) in [("assets/a.txt", &b"old a"[..]), ("assets/b.txt", b"b"), ("assets/gone.txt", b"gone"), (own_game(), b"game v1"), ("saves/slot1.dat", b"save")] {
        let p = root.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }
    let manifest = Manifest {
        version: "0.2.0".into(),
        files: NEW.iter().map(|(n, b)| (n.to_string(), Entry { sha256: sha(b), size: b.len() as u64 })).collect(),
        removed: vec!["assets/gone.txt".into(), "saves/slot1.dat".into()],
    };
    let full: Vec<(String, &[u8])> = NEW.iter().map(|(n, b)| (format!("{FULL_TOP}{n}"), *b)).collect();
    let full: Vec<(&str, &[u8])> = full.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    let patch_bytes = zip_of(patch);
    let mut r = release("v0.2.0", false, patch_bytes.len() as u64);
    let full_bytes = zip_of(&full);
    r.assets.iter_mut().find(|a| a.name == FULL_ZIP).unwrap().size = 10_000_000;
    let url = |name: &str| r.asset(name).unwrap().browser_download_url.clone();
    let local = Local(HashMap::from([
        (url(MANIFEST), serde_json::to_vec(&manifest).unwrap()),
        (url(FULL_ZIP), full_bytes),
        (url(&patch_name("v0.2.0")), patch_bytes),
    ]));
    (plan(&v("0.1.0"), &[r], true).unwrap(), local)
}

fn read(root: &Path, name: &str) -> Option<String> {
    fs::read_to_string(root.join(name)).ok()
}

#[test]
fn a_patch_is_staged_then_applied() {
    let root = temp_root("patch");
    let (p, net) = setup(&root, &NEW[..1].iter().chain(&NEW[2..]).copied().collect::<Vec<_>>());
    assert!(p.steps.is_some());
    let mut last = (0, 0);
    let staged = stage(&p, &root, &net, &mut |d, t| {
        last = (d, t);
        true
    })
    .unwrap();
    assert_eq!(last.0, last.1, "progress reaches the end");
    assert!(!staged.files.iter().any(|f| f == other_game()), "the other platform's game isn't staged");
    assert_eq!(staged.removed, ["assets/gone.txt"], "saves are never removed");
    assert!(is_staged(&root));

    assert_eq!(apply(&root).unwrap(), "0.2.0");
    assert_eq!(read(&root, "assets/a.txt").as_deref(), Some("new a"));
    assert_eq!(read(&root, "assets/deep/c.txt").as_deref(), Some("new c"));
    assert_eq!(read(&root, "assets/b.txt").as_deref(), Some("b"));
    assert_eq!(read(&root, "saves/slot1.dat").as_deref(), Some("save"));
    assert!(read(&root, "assets/gone.txt").is_none());
    assert!(read(&root, other_game()).is_none());
    assert!(read(&root, own_game()).unwrap().ends_with("v2"));
    assert!(!update_dir(&root).exists());
    cleanup(&root);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn files_the_patch_gets_wrong_come_from_the_full_zip() {
    let root = temp_root("fallback");
    // The patch has a bad `a` and no `c`.
    let bad: Vec<(&str, &[u8])> = vec![("assets/a.txt", b"bad a"), (WINDOWS_GAME, b"windows v2"), (LINUX_GAME, b"linux v2")];
    let (p, net) = setup(&root, &bad);
    stage(&p, &root, &net, &mut |_, _| true).unwrap();
    apply(&root).unwrap();
    assert_eq!(read(&root, "assets/a.txt").as_deref(), Some("new a"));
    assert_eq!(read(&root, "assets/deep/c.txt").as_deref(), Some("new c"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_apply_cut_short_carries_on() {
    let root = temp_root("resume");
    let (p, net) = setup(&root, NEW);
    stage(&p, &root, &net, &mut |_, _| true).unwrap();
    // The first file went in before the cut.
    fs::rename(update_dir(&root).join(FILES).join("assets/a.txt"), root.join("assets/a.txt")).unwrap();
    assert!(is_staged(&root));
    apply(&root).unwrap();
    assert_eq!(read(&root, "assets/a.txt").as_deref(), Some("new a"));
    assert_eq!(read(&root, "assets/deep/c.txt").as_deref(), Some("new c"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_cancelled_download_stops() {
    let root = temp_root("cancel");
    let (p, net) = setup(&root, NEW);
    assert_eq!(stage(&p, &root, &net, &mut |_, _| false).unwrap_err(), CANCELLED);
    assert!(!is_staged(&root));
    discard(&root);
    assert_eq!(read(&root, "assets/a.txt").as_deref(), Some("old a"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn old_files_are_cleaned_up() {
    let root = temp_root("cleanup");
    fs::write(root.join("x.old"), b"x").unwrap();
    remember_old(&root, &[root.join("x.old")]);
    cleanup(&root);
    assert!(!root.join("x.old").exists());
    assert!(!root.join(OLD_LIST).exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unsafe_paths_are_refused() {
    assert!(safe("assets/a.txt"));
    for bad in ["../x", "/etc/passwd", "saves/slot1.dat", "update/staged.json", "logs/a.jsonl", ""] {
        assert!(!safe(bad), "{bad}");
    }
}
