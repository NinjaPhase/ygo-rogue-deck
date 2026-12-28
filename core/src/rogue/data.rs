use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::DuelError;
use crate::card::{CardData, CardId};
use crate::plat::Files;

use super::affinity::{SigilTiers, WeightIndex, WeightsDef};
use super::character::CharacterDef;
use super::curse::CurseDef;
use super::sigil::SigilDef;

/// A Rogue opponent (a file in `opponents/`): who they are, and a fixed
/// deck for each tier of duel they can be met in (see `docs/rogue/OPPONENTS.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpponentDef {
    /// Unique; a [`CharacterDef`] id when they are one of the duelists a run
    /// can be played as (a run never meets its own duelist).
    pub id: String,
    pub name: String,
    /// Their picture: a file in the duelist image folder (`assets/img/duelists`).
    #[serde(default)]
    pub portrait: Option<String>,
    /// Where the face is in `portrait`, in thousandths of the image: its
    /// centre `[x, y]` and its height (forehead to chin), for framing the
    /// head in small portraits. Without it, they're cropped from the top.
    #[serde(default)]
    pub face: Option<[u16; 3]>,
    /// A line about them.
    #[serde(default)]
    pub theme: Option<String>,
    /// The tiers whose deck wins by stalling (locks, burn, deck-out): it is
    /// offered half as often.
    #[serde(default)]
    pub stall: Vec<u32>,
    pub decks: Vec<OpponentDeck>,
}

impl OpponentDef {
    /// Their ready decks for duels of `tier` (indices into `decks`; see
    /// [`OpponentDeck::ready`]).
    pub fn decks_for(&self, tier: u32) -> impl Iterator<Item = usize> + '_ {
        self.decks.iter().enumerate().filter(move |(_, d)| d.tier == tier && d.ready).map(|(i, _)| i)
    }

    /// Whether their deck for `tier` is a stall deck.
    pub fn stalls(&self, tier: u32) -> bool {
        self.stall.contains(&tier)
    }
}

/// One of an opponent's fixed decks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpponentDeck {
    /// The duels it is played in: 0 the first duel, 1-3 the rest by the
    /// round's `tier`, 4 later loops (none yet).
    pub tier: u32,
    /// Its name (shown with the opponent).
    #[serde(default)]
    pub name: Option<String>,
    pub main: Vec<DeckEntry>,
    #[serde(default)]
    pub extra: Vec<DeckEntry>,
    /// Cards it should hold that aren't in the card database yet: listed,
    /// never played.
    #[serde(default)]
    pub pending: Vec<DeckEntry>,
    /// Every card in it plays as printed (cleared by [`RogueData::gate`]):
    /// a deck that isn't is never met.
    #[serde(skip, default = "ready_default")]
    pub ready: bool,
}

/// Content is ready until [`RogueData::gate`] says otherwise.
pub(crate) fn ready_default() -> bool {
    true
}

impl OpponentDeck {
    /// The Main Deck's card count (without pending cards).
    pub fn size(&self) -> usize {
        self.main.iter().map(|e| e.count as usize).sum()
    }
}

/// Copies of one card in a fixed opponent deck.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckEntry {
    pub id: CardId,
    pub count: u32,
    /// The card's name, for people reading the file (the id is what counts).
    #[serde(default)]
    pub name: String,
}

/// One round of a run: the opponent's LP, whether it is a Shadow Duel (a
/// boss), and the tier of the opponents' decks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundDef {
    /// The opponent's starting LP.
    pub lp: i32,
    #[serde(default)]
    pub shadow: bool,
    /// Which of their decks opponents play ([`OpponentDeck::tier`]).
    #[serde(default)]
    pub tier: u32,
}

/// A shop category: what the shop after a duel can be steered towards
/// (upstream's shop "rewards", `shop_rewards.py`), from `categories.json`
/// (`tools/rogue/import_categories.py`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryDef {
    /// Upstream's key ("Warrior", "DARK", "burn", "darkmagician"...).
    pub id: String,
    /// What the player reads ("Warrior cards", "Card draw").
    pub name: String,
    /// How likely it is offered, before the Deck weighs in (DIVINE: 0.12).
    #[serde(default = "one")]
    pub weight: f64,
    /// The part of its shelf that also follows the Deck (upstream's
    /// `deck_weighted_slots`: 1 for Types, Attributes, Levels...; 0.6 for
    /// Spells and Traps; 0 for archetypes and effects).
    #[serde(default)]
    pub deck_share: f64,
    /// A Type or Attribute: the Deck's share of it counts, not its cards.
    #[serde(default)]
    pub broad: bool,
    /// An archetype: its Deck weighting reaches the archetype ceiling.
    #[serde(default)]
    pub archetype: bool,
    /// Cards one of which its shelf always shows (Exodia, Spirit, Union).
    #[serde(default)]
    pub guarantee: Option<Guarantee>,
    /// The sigils that suit it, in tiers: picked, they weigh more in the
    /// shop after the duel (see `docs/rogue/OFFER_WEIGHTS.md`).
    #[serde(default)]
    pub sigils: SigilTiers,
    /// Its cards, in id order.
    pub cards: Vec<CardId>,
    /// Its cards that weigh more or less on its shelf (upstream's
    /// `focus_weight`: an archetype's own cards, a Type's support, weak
    /// Normal Monsters); the rest weigh 1.
    #[serde(default)]
    pub focus: HashMap<CardId, f64>,
}

fn one() -> f64 {
    1.0
}

/// Cards one of which a category's shelf always shows, and the shelf slot
/// it takes when none came up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guarantee {
    pub cards: Vec<CardId>,
    pub slot: GuaranteeSlot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuaranteeSlot {
    First,
    Last,
}

impl CategoryDef {
    /// Whether `id` is one of its cards.
    pub fn holds(&self, id: CardId) -> bool {
        self.cards.binary_search(&id).is_ok()
    }

    /// How much `id` weighs on its shelf.
    pub fn focus(&self, id: CardId) -> f64 {
        self.focus.get(&id).copied().unwrap_or(1.0)
    }

    /// How many of a shelf of `count` of its cards follow the Deck.
    pub fn deck_slots(&self, count: usize) -> usize {
        ((self.deck_share * count as f64).round() as usize).min(count)
    }
}

/// `categories.json`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CategoriesFile {
    /// Old category ids and what they became (for old saves).
    #[serde(default)]
    pub retired: HashMap<String, String>,
    #[serde(default)]
    pub categories: Vec<CategoryDef>,
}

/// One guidance option, picked before a duel to shape the shop after it:
/// a category for its first cards, a pack it will sell and a sigil it
/// will sell (`None`: nothing guided there).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guidance {
    /// A [`CategoryDef`] id (saves from before categories call it `boost`
    /// and may hold a retired id: see [`RogueData::category`]).
    #[serde(default, alias = "boost")]
    pub category: Option<String>,
    /// A set code.
    #[serde(default)]
    pub pack: Option<String>,
    /// A sigil id.
    #[serde(default)]
    pub sigil: Option<String>,
}

/// Two or more sigils merging into one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fusion {
    /// The ids given up.
    pub materials: Vec<String>,
    /// The id gained.
    pub result: String,
    /// A fusion the same gain completed next (Genetic Override, once
    /// Unstable DNA fused).
    pub then: Option<Box<Fusion>>,
}

impl Fusion {
    /// It and every fusion after it, in the order they were made.
    pub fn all(&self) -> Vec<&Fusion> {
        let mut out = vec![self];
        while let Some(next) = out.last().and_then(|f| f.then.as_deref()) {
            out.push(next);
        }
        out
    }
}

/// Every sigil and opponent of Rogue Mode.
#[derive(Debug, Clone, PartialEq)]
pub struct RogueData {
    pub sigils: Vec<SigilDef>,
    /// One per round, in order.
    pub rounds: Vec<RoundDef>,
    /// In file order; every round's tier has some.
    pub opponents: Vec<OpponentDef>,
    /// Shop categories for guidance, in offer order.
    pub categories: Vec<CategoryDef>,
    /// Old category ids and what they became.
    pub retired_categories: HashMap<String, String>,
    /// The duelists a run can be played as, in grid order (none: a run
    /// starts with a choice of sigils instead).
    pub characters: Vec<CharacterDef>,
    /// Shadow Duel curses, in drawing order (none: bosses have none).
    pub curses: Vec<CurseDef>,
    /// The cards the Junk curse shuffles into a Deck.
    pub junk: Vec<CardId>,
    /// Offer weighting tables (`weights.json`; empty: none).
    pub weights: WeightsDef,
    /// What the weighting works out from the data, rebuilt with it.
    pub weight_index: WeightIndex,
    /// The shop singles' tables (`shop.json`; empty: none).
    pub shop: ShopDef,
    /// How a run opens and prices packs (`packs.json`; missing: as in
    /// free play, at [`super::PACK_PRICE`]).
    pub packs: super::PackRules,
    /// Upstream's own Tokens, only for sigils (`tokens.json`).
    pub tokens: Vec<CardData>,
    /// The names scripts call them by.
    token_names: Vec<(CardId, String)>,
}

/// The shop singles' tables (`shop.json`, from ygo-rogue-duelist's shop;
/// written by `tools/rogue/import_shop_packs.py`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct ShopDef {
    /// Cards a single weighs other than 1 (their `card_rarity.weight`:
    /// 0.65 for their Ultra list, Exodia's pieces x1.5).
    #[serde(default)]
    pub card_weights: HashMap<CardId, f64>,
    /// The cards the shop's removal single is one of (Spell and Trap
    /// removal, their `BACKROW_REMOVAL`).
    #[serde(default)]
    pub removal: Vec<CardId>,
}

impl ShopDef {
    /// How likely `id` is as a shop single against the others.
    pub fn card_weight(&self, id: CardId) -> f64 {
        self.card_weights.get(&id).copied().unwrap_or(1.0)
    }
}

fn bad(msg: impl Into<String>) -> DuelError {
    DuelError::RogueData(msg.into())
}

/// The `.json` files in `dir`, sorted (none: it is missing).
fn json_files(dir: &Path) -> Result<Vec<std::path::PathBuf>, DuelError> {
    if !dir.dir_on_disk() {
        return Ok(Vec::new());
    }
    let mut files: Vec<_> = crate::plat::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    Ok(files)
}

/// Upstream's custom Tokens (`dir/tokens.json`; none if it's missing):
/// cards the card database lacks, summoned by sigils.
pub fn custom_tokens(dir: impl AsRef<Path>) -> Result<Vec<CardData>, DuelError> {
    Ok(tokens_file(dir)?.into_iter().map(|t| t.card).collect())
}

/// An entry of `tokens.json`. `script`: the name scripts call it by, when
/// its own is another Token's too ("Ojamagic Token" for an "Ojama Token").
#[derive(Deserialize)]
pub(crate) struct TokenEntry {
    #[serde(flatten)]
    pub card: CardData,
    #[serde(default)]
    pub script: Option<String>,
}

pub(crate) fn tokens_file(dir: impl AsRef<Path>) -> Result<Vec<TokenEntry>, DuelError> {
    let path = dir.as_ref().join("tokens.json");
    if !path.file_on_disk() {
        return Ok(Vec::new());
    }
    let text = crate::plat::fs::read_to_string(&path).map_err(|e| bad(format!("tokens.json: {e}")))?;
    serde_json::from_str(&text).map_err(|e| bad(format!("tokens.json: {e}")))
}

impl RogueData {
    /// Read every `dir/relics/*.json` and `dir/opponents/*.json`, and the rest.
    pub fn load(dir: impl AsRef<Path>) -> Result<Self, DuelError> {
        let dir = dir.as_ref();
        let read = |name: &str| -> Result<String, DuelError> {
            crate::plat::fs::read_to_string(dir.join(name)).map_err(|e| bad(format!("{name}: {e}")))
        };
        // `relics/*.json` in file order, each a list (ids unique across them).
        let mut sigils: Vec<SigilDef> = Vec::new();
        for f in json_files(&dir.join("relics"))? {
            let text = crate::plat::fs::read_to_string(&f)?;
            let list: Vec<SigilDef> =
                serde_json::from_str(&text).map_err(|e| bad(format!("{}: {e}", f.display())))?;
            sigils.extend(list);
        }
        let rounds: Vec<RoundDef> = serde_json::from_str(&read("rounds.json")?)
            .map_err(|e| bad(format!("rounds.json: {e}")))?;
        let mut opponents = Vec::new();
        let mut files: Vec<_> = crate::plat::fs::read_dir(dir.join("opponents"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        for f in files {
            let text = crate::plat::fs::read_to_string(&f)?;
            let opp: OpponentDef =
                serde_json::from_str(&text).map_err(|e| bad(format!("{}: {e}", f.display())))?;
            opponents.push(opp);
        }
        let categories: CategoriesFile = match dir.join("categories.json").file_on_disk() {
            true => serde_json::from_str(&read("categories.json")?).map_err(|e| bad(format!("categories.json: {e}")))?,
            false => CategoriesFile::default(),
        };
        let mut characters = Vec::new();
        let char_dir = dir.join("characters");
        if char_dir.dir_on_disk() {
            let mut files: Vec<_> = crate::plat::fs::read_dir(&char_dir)?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect();
            files.sort();
            for f in files {
                let text = crate::plat::fs::read_to_string(&f)?;
                characters.push(serde_json::from_str(&text).map_err(|e| bad(format!("{}: {e}", f.display())))?);
            }
        }
        let curses: Vec<CurseDef> = match dir.join("curses.json").file_on_disk() {
            true => serde_json::from_str(&read("curses.json")?).map_err(|e| bad(format!("curses.json: {e}")))?,
            false => Vec::new(),
        };
        let junk: Vec<CardId> = match dir.join("junk.json").file_on_disk() {
            true => serde_json::from_str(&read("junk.json")?).map_err(|e| bad(format!("junk.json: {e}")))?,
            false => Vec::new(),
        };
        let weights: WeightsDef = match dir.join("weights.json").file_on_disk() {
            true => serde_json::from_str(&read("weights.json")?).map_err(|e| bad(format!("weights.json: {e}")))?,
            false => WeightsDef::default(),
        };
        let shop: ShopDef = match dir.join("shop.json").file_on_disk() {
            true => serde_json::from_str(&read("shop.json")?).map_err(|e| bad(format!("shop.json: {e}")))?,
            false => ShopDef::default(),
        };
        let packs: super::PackRules = match dir.join("packs.json").file_on_disk() {
            true => serde_json::from_str(&read("packs.json")?).map_err(|e| bad(format!("packs.json: {e}")))?,
            false => super::PackRules::default(),
        };
        let mut data = Self::new(sigils, rounds, opponents)?
            .with_categories(categories)?
            .with_characters(characters)?
            .with_curses(curses, junk)?
            .with_weights(weights)?;
        data.shop = shop;
        data.packs = packs;
        for t in tokens_file(dir)? {
            data.token_names.push((t.card.id, t.script.unwrap_or_else(|| t.card.name.clone())));
            data.tokens.push(t.card);
        }
        Ok(data)
    }

    /// Spirit Mode's data: its sigils, groups, buffs, passives and Spirits
    /// from `spirit`, all the rest (rounds, opponents, curses, the shop and
    /// packs) as Rogue Mode has it in `rogue`.
    pub fn load_spirit(rogue: impl AsRef<Path>, spirit: impl AsRef<Path>) -> Result<Self, DuelError> {
        let from = Self::load(rogue)?;
        let dir = spirit.as_ref();
        fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, DuelError> {
            let text = crate::plat::fs::read_to_string(path).map_err(|e| bad(format!("{}: {e}", path.display())))?;
            serde_json::from_str(&text).map_err(|e| bad(format!("{}: {e}", path.display())))
        }
        let mut sigils: Vec<SigilDef> = Vec::new();
        for f in ["sigils.json", "groups.json", "passives.json", "buffs.json"] {
            sigils.extend(read::<Vec<SigilDef>>(&dir.join(f))?);
        }
        // One script file holds both modes' sigils, by id.
        if let Some(s) = sigils.iter().find(|s| from.sigil(&s.id).is_some() || from.curse(&s.id).is_some()) {
            return Err(bad(format!("spirit: {:?} is a relic or curse of Rogue Mode too", s.id)));
        }
        let kind = |id: &str| sigils.iter().find(|s| s.id == id).map(|s| s.kind);
        if let Some((s, g)) = sigils.iter().flat_map(|s| s.groups.iter().chain(&s.needs).map(move |g| (s, g))).find(|(_, g)| kind(g) != Some(super::SigilKind::Group)) {
            return Err(bad(format!("{}: {g:?} is not a group", s.id)));
        }
        let mut spirits: Vec<CharacterDef> = Vec::new();
        for f in json_files(&dir.join("spirits"))? {
            spirits.push(read(&f)?);
        }
        spirits.extend(read::<Vec<CharacterDef>>(&dir.join("soon.json"))?);
        for c in &spirits {
            let Some(s) = &c.spirit else { return Err(bad(format!("{}: not a Duel Spirit", c.id))) };
            if c.status == super::CharacterStatus::Playable && kind(&s.passive) != Some(super::SigilKind::Passive) {
                return Err(bad(format!("{}: {:?} is not a passive", c.id, s.passive)));
            }
        }
        if let Some(b) = sigils.iter().find(|s| s.spirit.as_ref().is_some_and(|id| !spirits.iter().any(|c| &c.id == id))) {
            return Err(bad(format!("{}: unknown Spirit", b.id)));
        }
        // Rogue's sigils are not here: nothing suits them.
        let categories = from.categories.into_iter().map(|c| CategoryDef { sigils: SigilTiers::default(), ..c }).collect();
        // What Relic Seal and Relic Mirror do to groups isn't ruled yet.
        let mut curses = from.curses;
        curses.retain(|c| c.id != "relic_seal" && c.id != "relic_mirror");
        for c in &mut curses {
            c.clashes.retain(|x| x != "relic_seal" && x != "relic_mirror");
        }
        // Its own: how rarely a sigil is offered.
        let own: WeightsDef = read(&dir.join("weights.json"))?;
        let weights = WeightsDef { dampen: from.weights.dampen, card_sets: from.weights.card_sets, ..own };
        let mut data = Self::new(sigils, from.rounds, from.opponents)?
            .with_categories(CategoriesFile { retired: from.retired_categories, categories })?
            .with_characters(spirits)?
            .with_curses(curses, from.junk)?
            .with_weights(weights)?;
        data.shop = from.shop;
        data.packs = from.packs;
        data.tokens = from.tokens;
        data.token_names = from.token_names;
        Ok(data)
    }

    /// The ids both modes' `relic`, `sigil` and `curse` blocks may name: this set's
    /// and `other`'s.
    pub fn script_ids_with(&self, other: &Self) -> crate::script::SigilIds {
        let mut ids = self.script_ids();
        ids.sigils.extend(other.sigils.iter().map(|s| s.id.clone()));
        ids
    }

    /// Add the offer weighting tables: every sigil they name must exist.
    pub fn with_weights(mut self, weights: WeightsDef) -> Result<Self, DuelError> {
        let named = weights
            .rules
            .keys()
            .chain(weights.themes.keys())
            .chain(weights.rarity.keys())
            .chain(weights.needs.keys())
            .chain(&weights.heal_between)
            .chain(&weights.heal_in_duel)
            .chain(&weights.last_stand)
            .chain(&weights.economy);
        for id in named {
            if self.sigil(id).is_none() {
                return Err(bad(format!("weights.json: {id:?} is not a relic or sigil")));
            }
        }
        self.weights = weights;
        self.weight_index = WeightIndex::build(&self);
        Ok(self)
    }

    /// Add the Shadow Duel curses (ids unique, clashes naming known
    /// curses) and the Junk curse's cards.
    pub fn with_curses(mut self, curses: Vec<CurseDef>, junk: Vec<CardId>) -> Result<Self, DuelError> {
        let mut ids = std::collections::HashSet::new();
        for c in &curses {
            if !ids.insert(c.id.as_str()) {
                return Err(bad(format!("curse id {:?} is used twice", c.id)));
            }
        }
        for c in &curses {
            if let Some(x) = c.clashes.iter().find(|x| !ids.contains(x.as_str())) {
                return Err(bad(format!("curse {}: unknown clash {x:?}", c.id)));
            }
        }
        self.curses = curses;
        self.junk = junk;
        Ok(self)
    }

    /// The curse with `id`.
    pub fn curse(&self, id: &str) -> Option<&CurseDef> {
        self.curses.iter().find(|c| c.id == id)
    }

    /// Add the duelists: ids unique, and every playable one's loadouts
    /// name a known sigil as their relic and some packs.
    pub fn with_characters(mut self, characters: Vec<CharacterDef>) -> Result<Self, DuelError> {
        let mut ids = std::collections::HashSet::new();
        for c in &characters {
            if !ids.insert(c.id.as_str()) {
                return Err(bad(format!("character id {:?} is used twice", c.id)));
            }
            if c.status == super::CharacterStatus::Playable && c.loadouts.is_empty() {
                return Err(bad(format!("{}: playable, but has no loadout", c.id)));
            }
            for l in &c.loadouts {
                if !((l.one_booster() || c.spirit.is_some()) && l.relic.is_empty()) && self.sigil(&l.relic).is_none() {
                    return Err(bad(format!("{}: relic {:?} is not in the data", c.id, l.relic)));
                }
                if let Some(s) = l.booster_relics.values().flatten().find(|s| self.sigil(s).is_none()) {
                    return Err(bad(format!("{}: booster relic {s:?} is not in the data", c.id)));
                }
                if l.booster_relics.values().any(Vec::is_empty) {
                    return Err(bad(format!("{}: a booster in {:?} has no relics", c.id, l.name)));
                }
                if l.packs.is_empty() && !l.random_packs && !l.copies_deck && !l.one_booster() {
                    return Err(bad(format!("{}: loadout {:?} has no packs", c.id, l.name)));
                }
                if let Some(s) = l.favored.iter().find(|s| self.sigil(s).is_none()) {
                    return Err(bad(format!("{}: favored {s:?} is not in the data", c.id)));
                }
            }
        }
        for c in &characters {
            match &c.unlock_by {
                Some(super::UnlockRule::WonAs(id)) if !characters.iter().any(|o| &o.id == id) => {
                    return Err(bad(format!("{}: unlocked by winning as {id:?}, who is not a duelist", c.id)));
                }
                Some(super::UnlockRule::Feat { metric, .. }) if !super::FEATS.contains(&metric.as_str()) => {
                    return Err(bad(format!("{}: unlocked by an unknown feat {metric:?}", c.id)));
                }
                Some(super::UnlockRule::Level(l)) if *l > super::CHALLENGE_TOP => {
                    return Err(bad(format!("{}: unlocked by Challenge Lv. {l}, past the top", c.id)));
                }
                _ => {}
            }
        }
        self.characters = characters;
        Ok(self)
    }

    pub fn character(&self, id: &str) -> Option<&CharacterDef> {
        self.characters.iter().find(|c| c.id == id)
    }

    /// Whether a new run starts with a duelist pick.
    pub fn has_characters(&self) -> bool {
        self.characters.iter().any(CharacterDef::playable)
    }

    /// Add the shop categories (ids unique, sigils real, retired ids
    /// leading to one).
    pub fn with_categories(mut self, file: CategoriesFile) -> Result<Self, DuelError> {
        let CategoriesFile { retired, mut categories } = file;
        let mut ids = std::collections::HashSet::new();
        for c in &mut categories {
            if !ids.insert(c.id.clone()) {
                return Err(bad(format!("category id {:?} is used twice", c.id)));
            }
            if let Some(s) = c.sigils.all().find(|s| self.sigil(s).is_none()) {
                return Err(bad(format!("category {}: {s:?} is not a relic", c.id)));
            }
            c.cards.sort_unstable();
            c.cards.dedup();
        }
        if let Some((old, new)) = retired.iter().find(|(_, new)| !ids.contains(new.as_str())) {
            return Err(bad(format!("retired category {old:?} leads to {new:?}, which is none")));
        }
        self.categories = categories;
        self.retired_categories = retired;
        self.weight_index = WeightIndex::build(&self);
        Ok(self)
    }

    /// Shop category `id`, or the one a retired id became.
    pub fn category(&self, id: &str) -> Option<&CategoryDef> {
        let id = self.retired_categories.get(id).map_or(id, String::as_str);
        self.categories.iter().find(|c| c.id == id)
    }

    /// Check and order the data.
    pub fn new(
        sigils: Vec<SigilDef>,
        rounds: Vec<RoundDef>,
        opponents: Vec<OpponentDef>,
    ) -> Result<Self, DuelError> {
        let mut ids = std::collections::HashSet::new();
        for s in &sigils {
            for id in std::iter::once(&s.id).chain(&s.aliases) {
                if !ids.insert(id.as_str()) {
                    return Err(bad(format!("relic or sigil id {id:?} is used twice")));
                }
            }
        }
        for s in sigils.iter().filter(|s| s.is_fusion()) {
            if let Some(m) = s.fusion.iter().find(|m| !sigils.iter().any(|x| &x.id == *m)) {
                return Err(bad(format!("{}: unknown fusion material {m:?}", s.id)));
            }
            if let Some(m) = s.fusion_required.iter().find(|m| !s.fusion.contains(m)) {
                return Err(bad(format!("{}: required piece {m:?} is not a material", s.id)));
            }
            let needed = s.pieces_needed();
            if needed < s.fusion_required.len().max(1) || needed > s.fusion.len() {
                return Err(bad(format!("{}: needs {needed} of {} pieces", s.id, s.fusion.len())));
            }
            // A fusion of fusions (Genetic Override) may not lead back to itself.
            let mut seen: Vec<&str> = Vec::new();
            let mut todo: Vec<&str> = s.fusion.iter().map(String::as_str).collect();
            while let Some(m) = todo.pop() {
                if m == s.id {
                    return Err(bad(format!("{}: its fusion materials lead back to it", s.id)));
                }
                if seen.contains(&m) {
                    continue;
                }
                seen.push(m);
                if let Some(x) = sigils.iter().find(|x| x.id == m) {
                    todo.extend(x.fusion.iter().map(String::as_str));
                }
            }
        }
        if opponents.is_empty() {
            return Err(bad("no opponents"));
        }
        let mut ids = std::collections::HashSet::new();
        for o in &opponents {
            if !ids.insert(o.id.as_str()) {
                return Err(bad(format!("opponent id {:?} is used twice", o.id)));
            }
            if o.decks.is_empty() {
                return Err(bad(format!("opponent {:?} has no deck", o.id)));
            }
            for d in &o.decks {
                if let Some(e) = d.main.iter().chain(&d.extra).find(|e| e.count == 0) {
                    return Err(bad(format!("opponent {:?}: no copies of {}", o.id, e.id)));
                }
            }
        }
        if let Some((i, r)) = rounds
            .iter()
            .enumerate()
            .find(|(_, r)| !opponents.iter().any(|o| o.decks_for(r.tier).next().is_some()))
        {
            return Err(bad(format!("round {} is tier {}, which no opponent has a deck for", i + 1, r.tier)));
        }
        Ok(Self {
            sigils,
            rounds,
            opponents,
            categories: Vec::new(),
            retired_categories: HashMap::new(),
            characters: Vec::new(),
            curses: Vec::new(),
            junk: Vec::new(),
            weights: WeightsDef::default(),
            weight_index: WeightIndex::default(),
            shop: ShopDef::default(),
            packs: super::PackRules::default(),
            tokens: Vec::new(),
            token_names: Vec::new(),
        }
        .indexed())
    }

    fn indexed(mut self) -> Self {
        self.weight_index = WeightIndex::build(&self);
        self
    }

    /// Duels in a run.
    pub fn rounds(&self) -> u32 {
        self.rounds.len() as u32
    }

    /// Round `round` (0-based, clamped to the last).
    pub fn round(&self, round: u32) -> RoundDef {
        self.rounds[(round as usize).min(self.rounds.len() - 1)]
    }

    /// Every opponent's ready decks for duels of `tier`: (opponent, deck)
    /// indices. With none at `tier`, those of the highest lower tier that
    /// has some (a round whose decks aren't scripted yet is played at a
    /// lower tier; none at all: empty).
    pub fn candidates(&self, tier: u32) -> Vec<(usize, usize)> {
        (0..=tier)
            .rev()
            .map(|t| {
                self.opponents
                    .iter()
                    .enumerate()
                    .flat_map(|(o, opp)| opp.decks_for(t).map(move |d| (o, d)))
                    .collect::<Vec<_>>()
            })
            .find(|c| !c.is_empty())
            .unwrap_or_default()
    }

    /// Give the sigils and curses of a duel about to start their places
    /// (`SigilCard::place`): the curses' list, then the sigils'. The last on
    /// a chain resolves first, so a player's sigils work before what a curse
    /// does to them.
    pub fn place_sigils(&self, cfg: &mut crate::engine::DuelConfig) {
        for s in cfg.sigils.iter_mut().flatten() {
            let id = s.id.trim_end_matches(['+', '@']);
            let curse = self.curses.iter().position(|c| c.id == id);
            let at = curse.or_else(|| self.sigils.iter().position(|d| d.id == id).map(|i| self.curses.len() + i));
            s.place = at.map_or(0, |i| i as u32 + 1);
        }
    }

    /// The ids `sigil` and `curse` blocks of YGOScript may name.
    pub fn script_ids(&self) -> crate::script::SigilIds {
        crate::script::SigilIds {
            sigils: self.sigils.iter().map(|s| s.id.clone()).collect(),
            curses: self.curses.iter().map(|c| c.id.clone()).collect(),
            tokens: self.token_names.clone(),
        }
    }

    /// Leave out what doesn't work yet, as the game does (`db` gated: see
    /// [`CardDb::gate`]; ungated, nothing changes). An opponent deck with a
    /// card that isn't scripted is never met; a sigil or curse whose duel
    /// half isn't scripted, or that brings such a card, is never offered,
    /// drawn or fused (`implemented` cleared); the Junk curse leaves such
    /// cards out; a loadout is ready only when its packs and staples are
    /// whole and its relic works. A character with no ready loadout is
    /// Under Construction.
    pub fn gate(&mut self, db: &crate::card::CardDb) {
        if !db.is_gated() {
            return;
        }
        for o in &mut self.opponents {
            for d in &mut o.decks {
                d.ready = db.all_ready(d.main.iter().chain(&d.extra).map(|e| e.id));
            }
        }
        for s in &mut self.sigils {
            s.implemented &= s.works_in_duel(db) && db.all_ready(s.cards_brought());
        }
        for c in &mut self.curses {
            c.implemented &= c.works_in_duel(db);
        }
        self.junk.retain(|&id| db.is_ready(id));
        let pack_ready = |code: &str| db.set(code).is_some_and(|s| !s.cards.is_empty() && db.set_ready(s));
        let sigil_ok = |id: &str| id.is_empty() || self.sigils.iter().any(|s| s.id == id && s.implemented);
        let boosters = db
            .ready_sets()
            .filter(|s| s.kind == crate::card::SetKind::Character && !s.cards.is_empty())
            .count();
        let decks_ready = self.opponents.iter().any(|o| o.decks.iter().any(|d| d.ready));
        let mut ready: Vec<Vec<bool>> = Vec::new();
        for c in &self.characters {
            ready.push(
                c.loadouts
                    .iter()
                    .map(|l| {
                        let packs = if l.one_booster() {
                            l.booster_relics.iter().any(|(code, relics)| pack_ready(code) && relics.iter().any(|r| sigil_ok(r)))
                        } else if l.random_packs {
                            boosters as u32 >= super::START_PACKS
                        } else if l.copies_deck {
                            decks_ready
                        } else {
                            l.packs.iter().all(|p| pack_ready(p))
                        };
                        packs && db.all_ready(l.staples.iter().copied()) && sigil_ok(&l.relic)
                    })
                    .collect(),
            );
        }
        for (c, r) in self.characters.iter_mut().zip(ready) {
            for (l, r) in c.loadouts.iter_mut().zip(r) {
                l.ready = r;
            }
        }
    }

    /// Whether a run can be started: a duelist with a ready loadout (or no
    /// duelists at all: a run starts with a choice of sigils), and
    /// [`RogueData::runs_possible`].
    pub fn runs_open(&self) -> bool {
        (self.characters.is_empty() || self.characters.iter().any(|c| c.playable())) && self.runs_possible()
    }

    /// Whether a run can be played to its end: a ready opponent deck for
    /// the first round (later rounds fall back to lower tiers).
    pub fn runs_possible(&self) -> bool {
        !self.candidates(self.round(0).tier).is_empty()
    }

    /// The opponent with `id`.
    pub fn opponent_by_id(&self, id: &str) -> Option<&OpponentDef> {
        self.opponents.iter().find(|o| o.id == id)
    }

    /// The sigil with `id` (or an old id of it).
    pub fn sigil(&self, id: &str) -> Option<&SigilDef> {
        self.sigils
            .iter()
            .find(|s| s.id == id || s.aliases.iter().any(|a| a == id))
    }

    /// The fusions sigil `id` (or an old id of it) is a material of, in
    /// the order the data lists them.
    pub fn fusions_of(&self, id: &str) -> Vec<&SigilDef> {
        let Some(id) = self.sigil(id).map(|s| s.id.as_str()) else { return Vec::new() };
        self.sigils.iter().filter(|f| f.fusion.iter().any(|m| m == id)).collect()
    }

    /// Ids of the sigils that can still be gained: not owned, not a fusion
    /// (those come only from their materials), not given up to a fusion
    /// already owned, not cursed (those come only from boss offers) and
    /// implemented.
    pub fn obtainable(&self, owned: &[String]) -> Vec<String> {
        self.gainable(owned).into_iter().filter(|id| self.sigil(id).is_some_and(|s| !s.cursed)).collect()
    }

    /// Ids of the cursed sigils that can still be gained (as
    /// [`RogueData::obtainable`], cursed ones only).
    pub fn cursed_obtainable(&self, owned: &[String]) -> Vec<String> {
        self.gainable(owned).into_iter().filter(|id| self.sigil(id).is_some_and(|s| s.cursed)).collect()
    }

    fn gainable(&self, owned: &[String]) -> Vec<String> {
        let owned: Vec<&str> = owned
            .iter()
            .filter_map(|id| self.sigil(id))
            .map(|s| s.id.as_str())
            .collect();
        self.sigils
            .iter()
            .filter(|s| {
                s.implemented && s.kind.is_sigil() && !s.is_fusion() && !owned.contains(&s.id.as_str()) && !self.absorbed(&owned, &s.id)
            })
            .map(|s| s.id.clone())
            .collect()
    }

    /// Whether sigil `id` is among `owned` (ids as data has them), or used
    /// up in a fusion that is (upstream's `have`: Genetic Override holds
    /// Attribute Mutation and Unstable DNA, and their pieces).
    pub fn have(&self, owned: &[&str], id: &str) -> bool {
        owned.contains(&id) || self.fusions_of(id).iter().any(|f| self.have(owned, &f.id))
    }

    /// Whether piece `id` is no longer wanted: every fusion it is a piece
    /// of is owned (upstream's `absorbed`). A fusion with required pieces
    /// (Unstable DNA) keeps wanting its other pieces once all its required
    /// ones are owned, until it fuses.
    pub fn absorbed(&self, owned: &[&str], id: &str) -> bool {
        let sets = self.fusions_of(id);
        !sets.is_empty()
            && sets.iter().all(|f| {
                self.have(owned, &f.id)
                    || (!f.fusion_required.is_empty()
                        && !f.fusion_required.iter().any(|r| r == id)
                        && !f.fusion_required.iter().all(|r| owned.contains(&r.as_str())))
            })
    }
}
