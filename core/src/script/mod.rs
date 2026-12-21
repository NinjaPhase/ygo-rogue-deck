//! YGOScript: card effects written as `.ygo` source, compiled to bytecode
//! (`cards.dat` + `cards.idx`) and run by the engine's VM. The language:
//! `docs/cards/YGOSCRIPT.md`; the rules behind it, cited by key as
//! (rule `slots`): `docs/cards/CARD_INTERPRETATIONS.md`.

pub mod ast;
pub mod compile;
pub mod disasm;
pub mod expand;
pub mod file;
pub mod lexer;
pub mod load;
pub mod op;
pub mod parser;
pub mod smart;

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use crate::card::{CardDb, CardId};

/// A compile error, at a place in a `.ygo` file.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub msg: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}: {}", self.file, self.line, self.col, self.msg)
    }
}

impl std::error::Error for Error {}

/// A card's name as scripts write it (rule `card-names`): lower case, every run of
/// other characters one `_`, apostrophes dropped ("Harpie's Brother":
/// `harpies_brother`).
pub fn card_ident(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().filter(|c| !matches!(c, '\'' | '"')) {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

/// Every card's `card_ident`, for compiling (rule `card-names`: idents become codes).
#[derive(Debug, Default)]
pub struct Idents {
    by_ident: HashMap<String, Vec<CardId>>,
    by_code: HashMap<CardId, String>,
    names: HashMap<CardId, String>,
}

impl Idents {
    pub fn from_db(db: &CardDb) -> Self {
        let mut me = Self::default();
        // Tokens too: a script summons them by name (Multiply).
        for id in db.all_ids() {
            let Some(c) = db.get(id) else { continue };
            me.add(id, &c.name);
        }
        me
    }

    pub fn add(&mut self, id: CardId, name: &str) {
        let ident = card_ident(name);
        let ids = self.by_ident.entry(ident.clone()).or_default();
        ids.push(id);
        ids.sort_unstable();
        self.by_code.insert(id, ident);
        self.names.insert(id, name.to_string());
    }

    /// The card `ident` names; an error says why not.
    pub fn code(&self, ident: &str) -> Result<CardId, String> {
        match self.by_ident.get(ident).map(Vec::as_slice) {
            Some([id]) => Ok(*id),
            Some(ids) if !ids.is_empty() => Err(format!("`{ident}` names {} cards: {ids:?}", ids.len())),
            _ => Err(format!("no card is called `{ident}`")),
        }
    }

    /// The card a name in an effect or `lists:` stands for: alternate arts
    /// (ids with one name) are one card there, the lowest id ("Dark
    /// Magician"), as `name ==` compares names.
    pub fn name_code(&self, ident: &str) -> Result<CardId, String> {
        match self.by_ident.get(ident).map(Vec::as_slice) {
            Some([first, rest @ ..]) if rest.iter().all(|r| self.names.get(r) == self.names.get(first)) => Ok(*first),
            _ => self.code(ident),
        }
    }

    pub fn ident(&self, code: CardId) -> Option<&str> {
        self.by_code.get(&code).map(String::as_str)
    }
}

/// Compile `.ygo` sources, each (its name, its text), into `cards.dat` and
/// `cards.idx`. Every error is reported, not just the first.
pub fn compile_sources(sources: &[(String, String)], idents: &Idents) -> Result<(Vec<u8>, Vec<u8>), Vec<Error>> {
    let mut errors = Vec::new();
    let mut cards = Vec::new();
    let mut seen: HashMap<u32, (String, u32)> = HashMap::new();
    // Every file first: a proc or template can be used in any file.
    let mut shared = expand::Shared::default();
    let mut parsed = Vec::new();
    for (fi, (name, src)) in sources.iter().enumerate() {
        match parser::parse_file(name, src) {
            Ok(p) => {
                errors.extend(shared.add(name, &p));
                parsed.push((fi, p));
            }
            Err(e) => errors.push(e),
        }
    }
    for (fi, p) in parsed {
        let name = &sources[fi].0;
        for d in p.cards {
            let d = match shared.expand(name, &d) {
                Ok(d) => d,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            match compile::compile_card(name, &d, idents) {
                Ok(c) => {
                    if let Some((f, l)) = seen.insert(c.code, (name.clone(), d.pos.line)) {
                        errors.push(Error {
                            file: name.clone(),
                            line: d.pos.line,
                            col: d.pos.col,
                            msg: format!(
                                "`{}` is already scripted at {f}:{l}: a card has one script, whatever sets reprint it (leave it out here; `ygoc --check` lists a set's cards and where each is scripted)",
                                d.ident
                            ),
                        });
                    }
                    cards.push((c, fi as u16));
                }
                Err(e) => errors.push(e),
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let names: Vec<String> = sources.iter().map(|(n, _)| n.clone()).collect();
    Ok(file::write(file::game_version(), &names, &cards))
}

/// Where each card in `sources` is scripted: its code → (file, line). Only
/// parses (a card whose name isn't known is left out); for `ygoc --check`.
pub fn scripted_at(sources: &[(String, String)], idents: &Idents) -> HashMap<CardId, (String, u32)> {
    let mut out = HashMap::new();
    for (name, src) in sources {
        let Ok(defs) = parser::parse(name, src) else { continue };
        for d in defs {
            if let Ok(code) = idents.code(&d.ident) {
                out.entry(code).or_insert((name.clone(), d.pos.line));
            }
        }
    }
    out
}

/// Every `.ygo` file under `dir`, as (its path from `dir` with `/`, its
/// text), sorted by path.
pub fn read_sources(dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, out)?;
            } else if path.extension().is_some_and(|e| e == "ygo") {
                let rel = path.strip_prefix(root).unwrap_or(&path);
                let name = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
                // Line ends as written on any system.
                out.push((name, std::fs::read_to_string(&path)?.replace("\r\n", "\n")));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idents_fold_names() {
        assert_eq!(card_ident("Armed Dragon LV3"), "armed_dragon_lv3");
        assert_eq!(card_ident("Harpie's Brother"), "harpies_brother");
        assert_eq!(card_ident("30,000-Year White Turtle"), "30_000_year_white_turtle");
        assert_eq!(card_ident("Toon World"), "toon_world");
    }

    #[test]
    fn unknown_and_ambiguous_idents() {
        let mut ids = Idents::default();
        ids.add(1, "Dark Magician");
        ids.add(2, "Dark Magician");
        ids.add(3, "Toon World");
        assert_eq!(ids.code("toon_world"), Ok(3));
        assert!(ids.code("dark_magician").unwrap_err().contains("[1, 2]"));
        assert!(ids.code("toon_wrold").is_err());
        // In an effect, alternate arts are one card.
        assert_eq!(ids.name_code("dark_magician"), Ok(1));
        ids.add(4, "Dark-Magician");
        assert!(ids.name_code("dark_magician").is_err());
    }

    /// A reprint (Polymerization in Starter Box and Vol.6) is scripted once:
    /// a second script for it, in any file, is an error naming the first.
    #[test]
    fn a_card_scripted_twice_is_an_error() {
        let mut ids = Idents::default();
        ids.add(24094653, "Polymerization");
        let poly = "card polymerization { effect { label: \"x\"; resolve: [ fusion_summon() ]; } }\n";
        let sources = vec![("starter_box/starter_box.ygo".to_string(), poly.to_string()), ("vol6/vol6.ygo".to_string(), format!("\n\n{poly}"))];
        let errors = compile_sources(&sources, &ids).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!((errors[0].file.as_str(), errors[0].line), ("vol6/vol6.ygo", 3));
        assert!(errors[0].msg.contains("already scripted at starter_box/starter_box.ygo:1"), "{}", errors[0].msg);
        // Twice in one file too.
        let errors = compile_sources(&[("a.ygo".to_string(), format!("{poly}{poly}"))], &ids).unwrap_err();
        assert!(errors[0].msg.contains("already scripted at a.ygo:1"), "{}", errors[0].msg);
        assert_eq!(scripted_at(&sources, &ids).get(&24094653), Some(&("starter_box/starter_box.ygo".to_string(), 1)));
    }
}
