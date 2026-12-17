//! Every sigil against ygo-rogue-duelist's relic catalog
//! (`tools/sigils/relics.json`): the same name and price, and its icon is
//! in `assets/img/sigils/` (when the art, supplied separately, is there).

use duel_core::rogue::*;

const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");
const RELICS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../tools/sigils/relics.json");
const ICONS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/img/sigils");

#[test]
fn every_sigil_is_a_relic_with_its_price_and_icon() {
    let data = RogueData::load(ROGUE_DIR).unwrap();
    let relics: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(RELICS).unwrap()).unwrap();
    let relics = relics["relics"].as_object().unwrap();
    let mut bad = Vec::new();
    for s in &data.sigils {
        match relics.values().find(|r| r["name"].as_str() == Some(s.name.as_str())) {
            None => bad.push(format!("{}: no relic named {:?}", s.id, s.name)),
            Some(r) if r["price"].as_u64() != Some(s.price as u64) => {
                bad.push(format!("{}: price {} (relic: {})", s.id, s.price, r["price"]))
            }
            _ => {}
        }
        if std::path::Path::new(ICONS).is_dir() && !std::path::Path::new(ICONS).join(&s.icon).is_file() {
            bad.push(format!("{}: no icon {:?}", s.id, s.icon));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
