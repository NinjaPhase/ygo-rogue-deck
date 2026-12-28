//! Bakes the names, texts and colours of the game's relics, sigils, groups, buffs,
//! duelists and Duel Spirits into the server (`catalog.json`), from the
//! game's own data. And lists the dashboard's built files (`web/dist`, by
//! `npm run build`) to embed (`web.rs`); none if it isn't built.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

/// The entries of a data file, or of every file of a folder.
fn entries(p: &Path) -> Vec<Value> {
    println!("cargo:rerun-if-changed={}", p.display());
    if p.is_dir() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(p).expect("data folder").flatten().map(|e| e.path()).collect();
        files.sort();
        return files.iter().filter(|f| f.extension().is_some_and(|e| e == "json")).flat_map(|f| entries(f)).collect();
    }
    let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    match serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display())) {
        Value::Array(a) => a,
        one => vec![one],
    }
}

/// Every file under `dir`.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    all.sort();
    all.into_iter().flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] }).collect()
}

/// `WEB`: each built file's path, type and contents.
fn web() -> String {
    let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
    let dist = web.join("dist");
    // The folder itself while there is no build, to see one come.
    println!("cargo:rerun-if-changed={}", if dist.exists() { &dist } else { &web }.display());
    let list: String = files(&dist)
        .iter()
        .map(|p| {
            let kind = match p.extension().and_then(|e| e.to_str()) {
                Some("html") => "text/html; charset=utf-8",
                Some("js") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("ttf") => "font/ttf",
                Some("svg") => "image/svg+xml",
                _ => "application/octet-stream",
            };
            let name = p.strip_prefix(&dist).expect("in dist").to_string_lossy().replace('\\', "/");
            format!("    ({name:?}, {kind:?}, include_bytes!({:?})),\n", p.display().to_string())
        })
        .collect();
    format!("/// The dashboard's built files: path, type, contents.\nstatic WEB: &[(&str, &str, &[u8])] = &[\n{list}];\n")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/data");
    let part = |files: &[&str]| {
        let mut m = Map::new();
        for e in files.iter().flat_map(|f| entries(&data.join(f))) {
            let Some(id) = e["id"].as_str() else { continue };
            let mut out = json!({ "name": e["name"] });
            for (from, to) in [("effect_text", "text"), ("ranks", "ranks"), ("color", "color"), ("glyph", "glyph"), ("groups", "groups"), ("spirit", "spirit"), ("cursed", "cursed")] {
                // A character's `spirit` is all about it: only a buff's owner.
                if !e[from].is_null() && !(from == "spirit" && e[from].is_object()) {
                    out[to] = e[from].clone();
                }
            }
            if let Some(focus) = e["spirit"]["focus"].as_str() {
                out["text"] = json!(format!("Focus: {focus}"));
            }
            m.insert(id.to_string(), out);
        }
        Value::Object(m)
    };
    let catalog = json!({
        "spirit": {
            "sigils": part(&["spirit/sigils.json"]),
            "groups": part(&["spirit/groups.json"]),
            "buffs": part(&["spirit/buffs.json"]),
            "characters": part(&["spirit/spirits"]),
        },
        "rogue": {
            "sigils": part(&["rogue/relics"]),
            "groups": {},
            "buffs": {},
            "characters": part(&["rogue/characters"]),
        },
    });
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("catalog.json"), catalog.to_string()).expect("catalog.json");
    std::fs::write(out.join("web.rs"), web()).expect("web.rs");
}
