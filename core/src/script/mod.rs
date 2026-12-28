//! YGOScript: card effects written as `.ygo` source, compiled to bytecode
//! (`cards.dat` + `cards.idx`; Rogue Mode's sigils and curses in
//! `sigils.dat` + `sigils.idx`) and run by the engine's VM. The language:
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

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;

use crate::card::{CardDb, CardId};
use crate::plat::Files;
use ast::{BlockKind, CardDef};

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
#[derive(Debug, Clone, Default)]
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

    /// These, with `tokens`' names standing for them alone.
    fn with_tokens(&self, tokens: &[(CardId, String)]) -> Self {
        let mut me = self.clone();
        for (id, name) in tokens {
            me.by_ident.remove(&card_ident(name));
            me.add(*id, name);
        }
        me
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

/// The ids `relic`, `sigil` and `curse` blocks may name: those of the modes' data
/// (`RogueData::script_ids`).
#[derive(Debug, Clone, Default)]
pub struct SigilIds {
    pub sigils: HashSet<String>,
    pub curses: HashSet<String>,
    /// The Tokens of `tokens.json`: (id, name). In a sigil or curse a name
    /// is theirs before a card's ("Clone Token").
    pub tokens: Vec<(CardId, String)>,
}

/// A `.dat` file and its `.idx`.
pub type FilePair = (Vec<u8>, Vec<u8>);

/// What [`compile_all`] makes.
#[derive(Debug, Clone, Default)]
pub struct Compiled {
    /// `cards.dat` and `cards.idx`.
    pub cards: FilePair,
    /// `sigils.dat` and `sigils.idx`.
    pub sigils: FilePair,
}

/// Compile the one `sigil` block of `src`, a script written in the game
/// (Pure Chaos), to its bytecode. No procs or templates of its own.
pub fn compile_sigil(src: &str, idents: &Idents) -> Result<Vec<u8>, Error> {
    const FILE: &str = "rolled.ygo";
    let parsed = parser::parse_file(FILE, src)?;
    let [def] = parsed.sigils.as_slice() else {
        return Err(Error { file: FILE.into(), line: 1, col: 1, msg: "expected one `sigil` block".into() });
    };
    let def = expand::Shared::default().expand(FILE, def)?;
    compile::compile_card(FILE, &def, idents).map(|c| c.bytes)
}

/// Compile the cards of `.ygo` sources, each (its name, its text), into
/// `cards.dat` and `cards.idx`. Every error is reported, not just the first.
pub fn compile_sources(sources: &[(String, String)], idents: &Idents) -> Result<FilePair, Vec<Error>> {
    compile_blocks(sources, idents, None).map(|c| c.cards)
}

/// [`compile_sources`], with the sources' sigils and curses too.
pub fn compile_all(sources: &[(String, String)], idents: &Idents, ids: &SigilIds) -> Result<Compiled, Vec<Error>> {
    compile_blocks(sources, idents, Some(ids))
}

/// `ids`: `None` leaves the sigils and curses out.
fn compile_blocks(sources: &[(String, String)], idents: &Idents, ids: Option<&SigilIds>) -> Result<Compiled, Vec<Error>> {
    let mut errors = Vec::new();
    let with_tokens = ids.map(|ids| idents.with_tokens(&ids.tokens));
    let mut sigils: Vec<(String, compile::CardCode, u16)> = Vec::new();
    let mut seen_sigils: HashMap<String, (String, u32)> = HashMap::new();
    // Each pair of files lists the sources it came from: a file of sigils
    // only is no source of `cards.dat`.
    let mut sigils_only = vec![false; sources.len()];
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
        sigils_only[fi] = p.cards.is_empty() && !p.sigils.is_empty();
        for d in p.sigils.iter().filter(|_| ids.is_some()) {
            let ids = ids.expect("filtered");
            let (known, what) = match d.kind {
                BlockKind::Curse => (&ids.curses, "curse"),
                _ => (&ids.sigils, "relic or sigil"),
            };
            let err = |msg: String| Error { file: name.clone(), line: d.pos.line, col: d.pos.col, msg };
            if !known.contains(&d.ident) {
                errors.push(err(format!("no {what} has the id `{}` (its `id` in assets/data/rogue)", d.ident)));
                continue;
            }
            if let Some((f, l)) = seen_sigils.insert(d.ident.clone(), (name.clone(), d.pos.line)) {
                errors.push(err(format!("`{}` is already scripted at {f}:{l}", d.ident)));
                continue;
            }
            // The amplified (or the opponents') version is an entry of its own.
            let amplified = d.amplified.clone().map(|effects| (file::amplified_key(&d.ident), CardDef { effects, amplified: None, ..d.clone() }));
            let opponents = d.opponents.clone().map(|effects| (file::opponents_key(&d.ident), CardDef { effects, opponents: None, ..d.clone() }));
            for (key, def) in std::iter::once((d.ident.clone(), d.clone())).chain(amplified).chain(opponents) {
                match shared.expand(name, &def).and_then(|def| compile::compile_card(name, &def, with_tokens.as_ref().unwrap_or(idents))) {
                    Ok(c) => sigils.push((key, c, fi as u16)),
                    Err(e) => errors.push(e),
                }
            }
        }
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
    // The sources `keep` says, and each one's number among them.
    let sources_of = |keep: &dyn Fn(usize) -> bool| {
        let mut at = vec![0u16; sources.len()];
        let mut names = Vec::new();
        for (i, (n, _)) in sources.iter().enumerate().filter(|(i, _)| keep(*i)) {
            at[i] = names.len() as u16;
            names.push(n.clone());
        }
        (names, at)
    };
    let (names, at) = sources_of(&|i| !sigils_only[i]);
    for (_, f) in &mut cards {
        *f = at[*f as usize];
    }
    let used: HashSet<u16> = sigils.iter().map(|(_, _, f)| *f).collect();
    let (sigil_names, at) = sources_of(&|i| used.contains(&(i as u16)));
    for (_, _, f) in &mut sigils {
        *f = at[*f as usize];
    }
    Ok(Compiled {
        cards: file::write(file::game_version(), &names, &cards),
        sigils: file::write_sigils(file::game_version(), &sigil_names, &sigils),
    })
}

/// Where each sigil and curse in `sources` is scripted: its id → (file,
/// line). Only parses; for `ygoc --check`.
pub fn sigils_scripted_at(sources: &[(String, String)]) -> HashMap<String, (String, u32)> {
    let mut out = HashMap::new();
    for (name, src) in sources {
        let Ok(p) = parser::parse_file(name, src) else { continue };
        for d in p.sigils {
            out.entry(d.ident).or_insert((name.clone(), d.pos.line));
        }
    }
    out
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
        for entry in crate::plat::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.dir_on_disk() {
                walk(root, &path, out)?;
            } else if path.extension().is_some_and(|e| e == "ygo") {
                let rel = path.strip_prefix(root).unwrap_or(&path);
                let name = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
                // Line ends as written on any system.
                out.push((name, crate::plat::fs::read_to_string(&path)?.replace("\r\n", "\n")));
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

    fn sigil_ids() -> SigilIds {
        SigilIds { sigils: ["dark_orb", "light_orb"].map(String::from).into(), curses: ["frailty"].map(String::from).into(), tokens: Vec::new() }
    }

    fn compile_sigils(src: &str) -> Result<file::SigilFile, Vec<Error>> {
        let c = compile_all(&[("s.ygo".to_string(), src.to_string())], &Idents::default(), &sigil_ids())?;
        Ok(file::SigilFile::read(c.sigils.0, c.sigils.1, file::game_version()).unwrap())
    }

    /// Procs, templates and two effects of one kind work in a sigil, and a
    /// curse has an amplified version.
    #[test]
    fn sigils_and_curses_compile_to_their_own_entries() {
        let f = compile_sigils(
            "template orb(a) effect { continuous: [ boost(attribute == a & controlled, 200, 200) ]; }
             proc blow(n) [ damage($opp, n) ];
             sigil dark_orb { effect orb(DARK) { label: \"x\"; } effect { condition: [ during($user.standby_phase) ]; resolve: [ blow(100) ]; } effect { condition: [ during($user.standby_phase) ]; resolve: [ blow(200) ]; } }
             curse frailty { effect { continuous: [ boost(controlled, -200, 0) ]; } amplified { effect { continuous: [ boost(controlled, -400, 0) ]; } } }",
        )
        .unwrap();
        assert_eq!(f.ids().collect::<Vec<_>>(), vec!["dark_orb", "frailty", "frailty+"]);
        assert_eq!(load::read_sigil(f.entry("dark_orb").unwrap()).unwrap().effects.len(), 3);
        assert_ne!(f.entry("frailty"), f.entry("frailty+"));
        assert!(disasm::disasm_sigil(&f, "dark_orb", &Idents::default()).unwrap().contains("s.ygo:3"));
    }

    #[test]
    fn a_sigil_error_names_the_place() {
        let one = "sigil dark_orb { effect { continuous: [ boost(controlled, 1, 1) ]; } }\n";
        for (src, line, msg) in [
            ("\nsigil dork_orb { }".to_string(), 2, "no relic or sigil has the id `dork_orb`"),
            ("curse dark_orb { }".to_string(), 1, "no curse has the id `dark_orb`"),
            (format!("{one}{one}"), 2, "already scripted at s.ygo:1"),
            ("sigil dark_orb { materials: [x]; }".to_string(), 1, "a sigil is not a card"),
            ("relic dark_orb { summon { } }".to_string(), 1, "a relic is not a card"),
            ("sigil dark_orb { amplified { } }".to_string(), 1, "only a curse"),
        ] {
            let e = compile_sigils(&src).unwrap_err();
            assert_eq!(e.len(), 1, "{src}: {e:?}");
            assert!(e[0].line == line && e[0].msg.contains(msg), "{src}: {e:?}");
        }
    }

    /// A file of sigils changes nothing in `cards.dat`.
    #[test]
    fn sigils_stay_out_of_cards_dat() {
        let mut ids = Idents::default();
        ids.add(24094653, "Polymerization");
        let cards = ("b.ygo".to_string(), "card polymerization { effect { label: \"x\"; resolve: [ fusion_summon() ]; } }".to_string());
        let sigils = ("a.ygo".to_string(), "sigil dark_orb { effect { continuous: [ boost(controlled, 1, 1) ]; } }".to_string());
        let alone = compile_sources(std::slice::from_ref(&cards), &ids).unwrap();
        assert_eq!(compile_all(&[sigils, cards], &ids, &sigil_ids()).unwrap().cards, alone);
    }
}
