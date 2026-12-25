//! What the guide for scripting sigils says is true: its scripts compile,
//! every word the game's sigils use is in it, and the skill's copy is the
//! same (`docs/cards/YGOSCRIPT.md`, section 9b).

use std::collections::BTreeSet;

use crate::common::*;
use duel_core::script::{self, Idents};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/{path}")).unwrap_or_else(|e| panic!("{path}: {e}")).replace('\r', "")
}

/// Section 9b of a copy of YGOSCRIPT.md.
fn section(path: &str) -> String {
    let doc = read(path);
    let from = doc.split("\n## 9b. ").nth(1).expect("section 9b");
    from.split("\n## 10. ").next().unwrap().to_string()
}

/// The scripts of sigils and curses, each file with its path.
fn scripts() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for kind in ["sigils", "fusions", "cursed", "curses"] {
        for f in std::fs::read_dir(format!("{ROOT}/core/scripts/rogue/{kind}")).unwrap() {
            let name = f.unwrap().file_name().into_string().unwrap();
            let path = format!("core/scripts/rogue/{kind}/{name}");
            out.push((path.clone(), read(&path)));
        }
    }
    out
}

/// A script less its comments and quoted text.
fn code(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let (mut quoted, mut chars) = (false, line.chars().peekable());
        while let Some(c) = chars.next() {
            match c {
                '\\' if quoted => drop(chars.next()),
                '"' => quoted = !quoted,
                '/' if !quoted && chars.peek() == Some(&'/') => break,
                c if !quoted => out.push(c),
                _ => {}
            }
        }
        out.push('\n');
    }
    out
}

/// The functions, fields and named arguments in it: each word before a `(`,
/// `:` or `=`.
fn words(code: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut rest = code;
    while let Some(i) = rest.find(word) {
        let from = &rest[i..];
        let end = from.find(|c| !word(c)).unwrap_or(from.len());
        let after = from[end..].trim_start();
        let named = after.starts_with('=') && !after.starts_with("==");
        if (after.starts_with('(') || after.starts_with(':') || named) && from.starts_with(|c: char| c.is_ascii_lowercase()) {
            out.insert(from[..end].to_string());
        }
        rest = &from[end..];
    }
    out
}

#[test]
fn every_word_sigils_use_is_documented() {
    let doc = read("docs/cards/YGOSCRIPT.md");
    let known: BTreeSet<&str> = doc.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
    let mut seen = 0;
    for (path, text) in scripts() {
        for w in words(&code(&text)) {
            seen += 1;
            assert!(known.contains(w.as_str()), "{path} uses `{w}`, which docs/cards/YGOSCRIPT.md doesn't have");
        }
    }
    assert!(seen > 200, "{seen}");
}

#[test]
fn every_documented_sigil_compiles() {
    let db = db();
    let doc = section("docs/cards/YGOSCRIPT.md");
    let mut n = 0;
    for block in doc.split("```").skip(1).step_by(2) {
        // Some examples stand in a list.
        let indent = block.lines().find(|l| !l.trim().is_empty()).map_or(0, |l| l.len() - l.trim_start().len());
        let text: String = block.lines().map(|l| format!("{}\n", l.get(indent..).unwrap_or(""))).collect();
        if !text.trim_start().starts_with("sigil ") && !text.trim_start().starts_with("curse ") {
            continue;
        }
        n += 1;
        if let Err(e) = script::compile_all(&[("doc.ygo".to_string(), text.clone())], &Idents::from_db(&db), &crate::common::script_ids()) {
            panic!("{e:?}\n{text}");
        }
    }
    assert!(n >= 18, "{n}");
}

/// A recipe names the file it is from: it is the script there now.
#[test]
fn the_recipes_are_the_games_own_scripts() {
    let doc = section("docs/cards/YGOSCRIPT.md");
    let recipes = doc.split("\n### Recipes: common sigil shapes\n").nth(1).expect("the recipes").split("\n### ").next().unwrap();
    let mut n = 0;
    for part in recipes.split("\n**").skip(1) {
        let file = part.split("(`").nth(1).and_then(|s| s.split("`)").next()).expect("the file");
        let text = part.split("```\n").nth(1).expect("the script");
        assert!(read(&format!("core/scripts/rogue/{file}")).contains(text), "{file} has it differently now:\n{text}");
        n += 1;
    }
    assert!(n >= 15, "{n}");
}

#[test]
fn the_skills_copy_is_the_same() {
    let ours = section("docs/cards/YGOSCRIPT.md").replace(" The steps from picking one\nto finishing it are in [IMPLEMENTING_SIGILS.md](IMPLEMENTING_SIGILS.md).", "");
    assert_eq!(ours, section(".claude/skills/card-implementator/references/ygoscript.md"));
}

/// Spirit Mode's tables (`docs/spirit/sigils/`): each sigil of the game has
/// one row, with a tick and its text; one not built yet has no tick.
#[test]
fn spirit_modes_tables_tick_the_sigils_in_the_game() {
    let game: Vec<serde_json::Value> = serde_json::from_str(&read("assets/data/spirit/sigils.json")).unwrap();
    let mut rows = std::collections::BTreeMap::new();
    for f in std::fs::read_dir(format!("{ROOT}/docs/spirit/sigils")).unwrap() {
        let file = f.unwrap().file_name().into_string().unwrap();
        let doc = read(&format!("docs/spirit/sigils/{file}"));
        let table = doc.split("\n## Sigils\n").nth(1).expect("its sigils").split("\n## ").next().unwrap();
        for row in table.lines().filter(|l| l.contains("| **")) {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            let name = cells[2].trim_matches('*').to_string();
            assert!(rows.insert(name.clone(), (cells[1] == "✅", cells[3].to_string())).is_none(), "{file}: {name} is there twice");
        }
    }
    for s in &game {
        let (name, text) = (s["name"].as_str().unwrap(), s["effect_text"].as_str().unwrap());
        let (tick, doc) = rows.remove(name).unwrap_or_else(|| panic!("{name} has no row"));
        assert!(tick, "{name} is in the game: tick it");
        assert_eq!(doc, text, "{name}");
    }
    let wrong: Vec<_> = rows.iter().filter(|(_, r)| r.0).map(|(n, _)| n).collect();
    assert!(wrong.is_empty(), "ticked, but not in the game: {wrong:?}");
}
