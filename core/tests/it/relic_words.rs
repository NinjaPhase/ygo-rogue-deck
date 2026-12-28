//! Rogue Mode has relics and Spirit Mode has sigils: what a player reads
//! never says the other mode's word (`docs/rogue/RELICS.md`).

use crate::common::*;
use duel_core::rogue::{AchievementSet, Profile, RogueData, SigilDef, achievements};
use duel_core::{Mode, SaveData, StartKind};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn spirit_data() -> RogueData {
    RogueData::load_spirit(format!("{ROOT}/assets/data/rogue"), format!("{ROOT}/assets/data/spirit")).unwrap()
}

/// Whether `text` says `word`, but for the relic named Merchant Sigil.
fn says(text: &str, word: &str) -> bool {
    text.replace("Merchant Sigil", "").to_lowercase().contains(word)
}

fn texts(s: &SigilDef) -> Vec<String> {
    let mut out = vec![s.text()];
    out.extend(s.ranks.iter().cloned());
    out.extend(s.parts().into_iter().flat_map(|(a, b)| [a.to_string(), b.to_string()]));
    out
}

#[test]
fn each_modes_texts_use_its_own_word() {
    // Relics may be named one (Blank Relic), and name each other.
    let (rogue, spirit) = (rogue_data(), spirit_data());
    for s in &rogue.sigils {
        for t in texts(s) {
            assert!(!says(&t, "sigil"), "{}: {t}", s.id);
        }
    }
    for c in &rogue.curses {
        for t in [&c.text, &c.at(6).text] {
            assert!(!says(t, "sigil"), "{}: {t}", c.id);
        }
    }
    for t in &rogue.tokens {
        assert!(!says(&t.text, "sigil"), "{}: {}", t.name, t.text);
    }
    for s in &spirit.sigils {
        for t in texts(s) {
            assert!(!says(&t, "relic"), "{}: {t}", s.id);
        }
    }
    for c in &spirit.curses {
        assert!(!says(&c.text, "relic"), "{}: {}", c.id, c.text);
    }
}

#[test]
fn each_modes_achievements_use_its_own_word() {
    for a in achievements(&Profile::default(), &rogue_data(), &spirit_data()) {
        let other = if a.set.mode() == Mode::Spirit { "relic" } else { "sigil" };
        for t in [&a.name, &a.text] {
            assert!(!says(t, other), "{}: {t}", a.id);
        }
    }
    assert_eq!(AchievementSet::Sigils.name(), "Relics");
}

/// The scripts say `relic` in Rogue Mode's folders, `sigil` in Spirit
/// Mode's.
#[test]
fn each_modes_scripts_use_its_own_word() {
    fn blocks(dir: &std::path::Path, word: &str) -> usize {
        let mut n = 0;
        for f in std::fs::read_dir(dir).unwrap() {
            let path = f.unwrap().path();
            if path.is_dir() {
                n += blocks(&path, word);
            } else {
                n += std::fs::read_to_string(&path).unwrap().lines().filter(|l| l.starts_with(word)).count();
            }
        }
        n
    }
    let at = |mode: &str, word: &str| blocks(std::path::Path::new(&format!("{ROOT}/core/scripts/{mode}")), word);
    assert!(at("rogue", "relic ") > 200 && at("spirit", "sigil ") > 100);
    assert_eq!((at("rogue", "sigil "), at("spirit", "relic ")), (0, 0));
}

#[test]
fn a_run_knows_what_it_calls_them() {
    let db = db();
    let run = |mode, data: &RogueData| SaveData::new(mode, 0, StartKind::Starter, &db, Some(data), 5).rogue.unwrap().called().many;
    assert_eq!(run(Mode::Rogue, &rogue_data()), "relics");
    assert_eq!(run(Mode::Spirit, &spirit_data()), "sigils");
}
