//! Card data definitions and the JSON card database.
//!
//! Field names follow the EDOPro/BabelCdb `datas`/`texts` columns where
//! practical so a cdb -> JSON conversion is a direct mapping.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::effects::{Continuous, EffectDecl};
use crate::DuelError;
use crate::plat::Files;

pub type CardId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardKind {
    Monster,
    Spell,
    Trap,
    /// A Rogue Mode sigil or curse in a Duel: not a card (rule
    /// `sigils-are-not-cards`), so no protection from Spells, Traps or
    /// monsters is one from it. Never in the card database's file.
    Sigil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subtype {
    Normal,
    Effect,
    Fusion,
    Ritual,
    Continuous,
    Equip,
    Field,
    QuickPlay,
    Counter,
    Flip,
    Token,
    Toon,
    Union,
    /// A Spirit monster: it can't be Special Summoned and returns to the
    /// hand in the End Phase of the turn it is Normal Summoned or flipped.
    Spirit,
}

/// How rare a card is in a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    ShortPrint,
    Rare,
    Super,
    Ultra,
    Secret,
}

impl Rarity {
    pub const ALL: [Rarity; 6] = [
        Rarity::Common,
        Rarity::ShortPrint,
        Rarity::Rare,
        Rarity::Super,
        Rarity::Ultra,
        Rarity::Secret,
    ];

    /// Drawn in a pack's last (rare) slot rather than the common slots.
    pub fn is_rare_slot(self) -> bool {
        self >= Rarity::Rare
    }

    pub fn label(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::ShortPrint => "Short Print",
            Rarity::Rare => "Rare",
            Rarity::Super => "Super Rare",
            Rarity::Ultra => "Ultra Rare",
            Rarity::Secret => "Secret Rare",
        }
    }

    #[cfg(not(target_family = "wasm"))]
    fn from_db(s: &str) -> Option<Self> {
        serde_json::from_value(serde_json::Value::String(s.into())).ok()
    }
}

/// How a set's packs are drawn (`sets.short_print_chance` and
/// `sets.rare_odds`; the defaults when a set gives none).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackOdds {
    /// Chance that a common slot holds a Short Print instead of a Common.
    pub short_print_chance: f64,
    /// Rare-slot rarities and their weights.
    pub rare_odds: Vec<(Rarity, u32)>,
}

impl Default for PackOdds {
    fn default() -> Self {
        Self {
            short_print_chance: 1.0 / 6.0,
            rare_odds: vec![(Rarity::Secret, 1), (Rarity::Ultra, 8), (Rarity::Super, 16), (Rarity::Rare, 75)],
        }
    }
}

/// What a set is: a booster the shops sell, a fixed deck list (a starter
/// deck) that is never sold as packs (`sets.kind`), a promotional product
/// (a game's or a tin's promo cards: only the cards we carry, never sold),
/// or a duelist's own booster (a custom pack,
/// `assets/data/cards/packs/*.json`), opened only through that duelist's
/// loadout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetKind {
    #[default]
    Pack,
    Deck,
    Promo,
    Character,
}

/// Where a set was released (`sets.region`): a TCG product, or an OCG one
/// (Vol.1, Booster 1...). OCG sets are listed but never sold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Region {
    #[default]
    Tcg,
    Ocg,
}

/// A card set (`sets` and `set_cards` tables): a booster the shop sells,
/// or a deck list.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CardSet {
    pub code: String,
    pub name: String,
    pub kind: SetKind,
    /// First North American release, `YYYY-MM-DD` (sets are listed in this
    /// order; `None`: unknown, listed last).
    pub released: Option<String>,
    /// File name in the packs image folder.
    pub pack_image: String,
    /// A picture laid over that one (Spirit Mode's packs of two halves).
    #[serde(default)]
    pub pack_over: Option<String>,
    pub price: u32,
    pub pack_size: usize,
    /// Every card in the set, in set-number order.
    pub cards: Vec<(CardId, Rarity)>,
    pub odds: PackOdds,
    /// Prints in this set with their own art (`set_cards.art`): card id and
    /// art key, its image `<id>_<art>.jpg`. Other cards use the standard art.
    pub arts: Vec<(CardId, String)>,
    /// Cards drawn more (or less) often than the rest of their rarity: id
    /// and weight (every other card weighs 1).
    pub weights: Vec<(CardId, f64)>,
    /// Each card's print number (`set_cards.number`, e.g. `DDS-005`), where
    /// known. A promo set lists only some of its product's cards, so its
    /// numbers don't follow from list order.
    pub numbers: Vec<(CardId, String)>,
    pub region: Region,
    /// `cards` is only part of the set's real list (`sets.complete = 0`):
    /// the rest isn't imported yet.
    pub incomplete: bool,
    /// Whether the shops sell it, where that isn't the rule
    /// ([`CardSet::on_sale`]): a shop pack file's own booster, OCG ones too
    /// (`Some(true)`), or a set one of them stands in for (`Some(false)`).
    pub shop: Option<bool>,
    /// In only this share of the shops' pack rotations (Stinkers: 0.25);
    /// `None`: in all of them.
    pub shop_chance: Option<f64>,
    /// A Yu-Gi-Oh! GX era set (`sets.era = 'gx'`): listed, and its GX cards
    /// locked ([`CardDb::is_gx`]).
    pub gx: bool,
}

impl CardSet {
    /// How often `id` is drawn against the other cards of its rarity.
    pub fn weight(&self, id: CardId) -> f64 {
        self.weights.iter().find(|(c, _)| *c == id).map_or(1.0, |(_, w)| *w)
    }

    pub fn is_pack(&self) -> bool {
        self.kind == SetKind::Pack
    }

    pub fn is_ocg(&self) -> bool {
        self.region == Region::Ocg
    }

    /// Sold in the shops: a complete TCG booster with cards, or a shop pack
    /// file's booster ([`CardSet::shop`]). Decks, promos, our OCG sets and
    /// partial sets ([`CardSet::incomplete`]) are only listed.
    pub fn on_sale(&self) -> bool {
        self.is_pack() && !self.cards.is_empty() && self.shop.unwrap_or(!self.is_ocg() && !self.incomplete)
    }

    /// The release year, if known.
    pub fn year(&self) -> Option<&str> {
        self.released.as_deref().and_then(|d| d.get(..4))
    }

    /// The print number of `id` in this set, if stored.
    pub fn number(&self, id: CardId) -> Option<&str> {
        self.numbers.iter().find(|(c, _)| *c == id).map(|(_, n)| n.as_str())
    }

    /// The art key of `id` printed in this set (`None`: standard art).
    pub fn art(&self, id: CardId) -> Option<&str> {
        self.arts.iter().find(|(c, _)| *c == id).map(|(_, a)| a.as_str())
    }

    pub fn odds(&self) -> &PackOdds {
        &self.odds
    }

    pub fn of_rarity(&self, r: Rarity) -> impl Iterator<Item = CardId> + '_ {
        self.cards.iter().filter(move |(_, x)| *x == r).map(|(id, _)| *id)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardData {
    pub id: CardId,
    pub name: String,
    pub kind: CardKind,
    #[serde(default)]
    pub subtypes: Vec<Subtype>,
    #[serde(default)]
    pub attribute: Option<String>,
    #[serde(default)]
    pub race: Option<String>,
    #[serde(default)]
    pub level: u8,
    #[serde(default)]
    pub atk: i32,
    #[serde(default)]
    pub def: i32,
    #[serde(default)]
    pub text: String,
    /// Its effects, from its YGOScript (`CardDb::load_scripts`): none
    /// without one.
    #[serde(skip)]
    pub effects: Vec<EffectDecl>,
    /// It has effects (or Fusion Materials) the game doesn't run yet: no
    /// YGOScript for it (the database's `unimplemented` column, kept up to
    /// date by `ygoc`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unimplemented: bool,
    /// The set the card was released in (e.g. `vol1`); packs draw from it.
    #[serde(default)]
    pub set_code: String,
}

impl CardData {
    /// What stands for a sigil or curse in a Duel's card list.
    pub(crate) fn sigil(id: CardId, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            kind: CardKind::Sigil,
            subtypes: Vec::new(),
            attribute: None,
            race: None,
            level: 0,
            atk: 0,
            def: 0,
            text: String::new(),
            effects: Vec::new(),
            unimplemented: false,
            set_code: String::new(),
        }
    }

    /// The lasting effects (`continuous:`) of all its effects.
    pub fn continuous(&self) -> impl Iterator<Item = &Continuous> {
        self.effects.iter().flat_map(|e| &e.continuous)
    }

    pub fn is_monster(&self) -> bool {
        self.kind == CardKind::Monster
    }

    /// Extra Deck cards (Fusion Monsters) can't go in the main deck.
    pub fn is_extra_deck(&self) -> bool {
        self.subtypes.contains(&Subtype::Fusion)
    }

    /// Whether the game needs a YGOScript for this card to play it as
    /// printed: anything but a Normal Monster or a Token (a Fusion Monster
    /// needs its materials).
    pub fn needs_script(&self) -> bool {
        !(self.is_token() || (self.is_monster() && self.subtypes.contains(&Subtype::Normal) && !self.is_extra_deck() && !self.subtypes.contains(&Subtype::Ritual)))
    }

    /// A Token: it exists only on the field.
    pub fn is_token(&self) -> bool {
        self.subtypes.contains(&Subtype::Token)
    }

    /// Fusion, Ritual and Special-Summon-only monsters: revived only if
    /// properly summoned first (ygopro's STATUS_PROC_COMPLETE).
    pub fn needs_proper(&self) -> bool {
        self.is_extra_deck() || (self.is_monster() && self.subtypes.contains(&Subtype::Ritual))
    }

    /// Whether it can be Normal Summoned or Set (not a Special-Summon-only
    /// monster, nor a Fusion, Ritual Monster or Token).
    pub fn can_normal_summon(&self) -> bool {
        self.is_monster()
            && !self.is_extra_deck()
            && !self.is_token()
            && !self.subtypes.contains(&Subtype::Ritual)
    }

    /// Whether a filter's name part `part` (an archetype: "Toon") picks this
    /// card: its name contains it, or its text says it is "always treated
    /// as a "X" card" with X containing it (Manga Ryu-Ran is a "Toon" card;
    /// upstream gives such cards the archetype's setcode).
    pub fn in_archetype(&self, part: &str) -> bool {
        let part = part.to_lowercase();
        if self.name.to_lowercase().contains(&part) {
            return true;
        }
        ["always treated as a \"", "always treated as an \""].iter().any(|clause| {
            self.text.split(clause).skip(1).any(|rest| {
                rest.split_once("\" card").is_some_and(|(x, _)| !x.contains('"') && x.to_lowercase().contains(&part))
            })
        })
    }

    /// Monsters level 4 or lower can be Normal Summoned without tributes.
    pub fn tributes_required(&self) -> usize {
        match self.level {
            0..=4 => 0,
            5 | 6 => 1,
            _ => 2,
        }
    }
}

/// How one card relates to another (the trunk's Related list), most
/// specific first: the derive order of `Ord` is the list order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Link {
    /// Names it ("Dark Magician"), or is named by it.
    Name,
    /// Picks cards with a word of its name.
    Archetype,
    /// Picks its Monster Type.
    Race,
    /// Picks its Attribute.
    Attribute,
    /// Picks its Level.
    Level,
    /// Picks Normal Monsters.
    Normal,
    /// Picks its Spell/Trap kind (Field Spells, Continuous Traps).
    Kind,
    /// Counts or uses your Spells and Traps.
    SpellTrap,
    AnySpell,
    AnyTrap,
    /// Equips or boosts any monster.
    AnyMonster,
}

impl Link {
    pub fn from_db(s: &str) -> Option<Self> {
        Some(match s {
            "name" => Self::Name,
            "archetype" => Self::Archetype,
            "race" => Self::Race,
            "attribute" => Self::Attribute,
            "level" => Self::Level,
            "normal" => Self::Normal,
            "kind" => Self::Kind,
            "spell_trap" => Self::SpellTrap,
            "any_spell" => Self::AnySpell,
            "any_trap" => Self::AnyTrap,
            "any_monster" => Self::AnyMonster,
            _ => return None,
        })
    }
}

/// A card related to another (`card_relations`, built by
/// `tools/cards/relations.py`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relation {
    pub id: CardId,
    pub link: Link,
    /// What the link is about: the name, `spellcaster`, `dark`, `7`, `field`.
    pub param: Option<String>,
    /// Order inside the link, lower first.
    pub rank: i32,
    /// Words in this card's text that made the match, to light up.
    pub matched: Vec<String>,
}

/// A sigil's or curse's script, and its effects as the engine reads them.
#[derive(Debug, Clone)]
struct SigilScript {
    script: std::sync::Arc<crate::script::load::CardScript>,
    effects: Vec<EffectDecl>,
}

#[derive(Debug, Default, Clone)]
pub struct CardDb {
    cards: HashMap<CardId, CardData>,
    /// Card sets, in release order (see [`sort_sets`]).
    sets: Vec<CardSet>,
    /// What Spirit Mode's packs are made of ([`CardDb::load_halves`]).
    halves: Option<std::sync::Arc<crate::halves::Halves>>,
    /// Each card's related cards, in list order (link, rank, name).
    relations: HashMap<CardId, Vec<Relation>>,
    /// Cards' YGOScript code (`load_scripts`).
    scripts: HashMap<CardId, std::sync::Arc<crate::script::load::CardScript>>,
    /// Rogue Mode's sigils and curses with a script (`load_sigils`), by id
    /// (`script::file::amplified_key` for a curse's amplified version).
    sigils: HashMap<String, std::sync::Arc<SigilScript>>,
    /// The Tokens only sigils Summon (`rogue/tokens.json`): cards of a Duel
    /// with sigils, of nothing else.
    sigil_tokens: Vec<CardData>,
    /// The card whose name each card goes by, when not its own id: an
    /// alternate art's lowest id with its name, and a card whose name is
    /// always treated as another's (A Legendary Ocean: Umi). Only the
    /// name: each card keeps its own effects.
    alt_arts: HashMap<CardId, CardId>,
    /// The archetypes a card is always treated as part of, from its text
    /// ("(This card is always treated as an "Archfiend" card.)").
    archetypes: HashMap<CardId, Vec<String>>,
    /// Only ready content can be acquired (see [`CardDb::gate`]).
    gated: bool,
    /// Yu-Gi-Oh! GX era cards (`cards.era = 'gx'`): locked ([`CardDb::is_gx`]).
    gx: std::collections::HashSet<CardId>,
}

impl CardDb {
    pub fn from_cards(cards: impl IntoIterator<Item = CardData>) -> Self {
        let mut db = Self {
            cards: cards.into_iter().map(|c| (c.id, c)).collect(),
            sets: Vec::new(),
            halves: None,
            relations: HashMap::new(),
            scripts: HashMap::new(),
            sigils: HashMap::new(),
            sigil_tokens: Vec::new(),
            alt_arts: HashMap::new(),
            archetypes: HashMap::new(),
            gated: false,
            gx: std::collections::HashSet::new(),
        };
        db.index_alt_arts();
        db
    }

    /// Add (or replace) a card.
    pub fn insert(&mut self, card: CardData) {
        self.cards.insert(card.id, card);
        self.index_alt_arts();
    }

    fn index_alt_arts(&mut self) {
        let mut lowest: HashMap<&str, CardId> = HashMap::new();
        for c in self.cards.values() {
            let l = lowest.entry(c.name.as_str()).or_insert(c.id);
            *l = (*l).min(c.id);
        }
        self.alt_arts = self.cards.values().filter_map(|c| Some((c.id, lowest[c.name.as_str()])).filter(|(id, l)| id != l)).collect();
        // A card whose name is always treated as another's goes by that
        // name in the duel and in deck building (Cyber Harpie Lady is
        // "Harpie Lady"; A Legendary Ocean is "Umi"), with its own effects.
        let aliases: Vec<(CardId, CardId)> = self
            .cards
            .values()
            .filter_map(|c| {
                let rest = c.text.strip_prefix("(This card's name is always treated as \"")?;
                let (name, _) = rest.split_once("\".)")?;
                Some((c.id, *lowest.get(name)?))
            })
            .collect();
        self.alt_arts.extend(aliases);
        // "(This card is always treated as an "Archfiend" card.)" and
        // "(... as a "Phantom Beast" and "Archfiend" card.)": every name
        // quoted in it.
        self.archetypes = self
            .cards
            .values()
            .filter_map(|c| {
                let at = c.text.find("(This card is always treated as a")?;
                let rest = &c.text[at..];
                let sentence = &rest[..rest.find(".)").map_or(rest.len(), |e| e + 2)];
                let names: Vec<String> = sentence.split('"').skip(1).step_by(2).map(str::to_string).collect();
                (!names.is_empty()).then_some((c.id, names))
            })
            .collect();
    }

    /// Whether `id` is an "`archetype`" card: its name (or the name it is
    /// always treated as) contains it, or its text says it is always
    /// treated as one (rule `always-treated-as`). Case counts: "Toon"
    /// cards, not "Platoon".
    pub fn is_archetype(&self, id: CardId, archetype: &str) -> bool {
        let named = |i: CardId| self.get(i).is_some_and(|c| c.name.contains(archetype));
        named(id) || named(self.alt_art(id)) || self.archetypes.get(&crate::ridden::plain(id)).is_some_and(|a| a.iter().any(|n| n == archetype))
    }

    /// The card whose name `id` goes by: the lowest id with its name (Dark
    /// Magician's two arts are one card to "a card with that name"), or the
    /// card its name is always treated as (A Legendary Ocean: Umi), else
    /// `id`. Only the name: its effects are its own.
    pub fn alt_art(&self, id: CardId) -> CardId {
        let id = crate::ridden::plain(id);
        self.alt_arts.get(&id).copied().unwrap_or(id)
    }

    /// Add relations (for tests; [`CardDb::load`] reads them from the
    /// database). Each card's list is kept in order.
    pub fn with_relations(mut self, rels: impl IntoIterator<Item = (CardId, Relation)>) -> Self {
        for (id, r) in rels {
            self.relations.entry(id).or_default().push(r);
        }
        self.sort_relations();
        self
    }

    /// The cards related to `id`, most related first.
    pub fn related(&self, id: CardId) -> &[Relation] {
        self.relations.get(&crate::ridden::plain(id)).map(Vec::as_slice).unwrap_or(&[])
    }

    fn sort_relations(&mut self) {
        let cards = &self.cards;
        let name = |id: CardId| cards.get(&id).map(|c| c.name.as_str()).unwrap_or("");
        for list in self.relations.values_mut() {
            list.sort_by(|a, b| (a.link, a.rank, name(a.id)).cmp(&(b.link, b.rank, name(b.id))));
        }
    }

    /// Add (or replace) a booster set.
    pub fn with_set(mut self, set: CardSet) -> Self {
        self.sets.retain(|s| s.code != set.code);
        self.sets.push(set);
        sort_sets(&mut self.sets);
        self
    }

    /// Add (or replace) a set.
    pub fn add_set(&mut self, set: CardSet) {
        self.sets.retain(|s| s.code != set.code);
        self.sets.push(set);
        sort_sets(&mut self.sets);
    }

    /// Read the custom packs (`<dir>/*.json`, see [`CustomPack`]) and add
    /// them as sets. A missing folder adds none. Every card a pack draws
    /// must be in the database (its `pending` cards wait for that).
    pub fn load_custom_packs(&mut self, dir: impl AsRef<Path>) -> Result<(), DuelError> {
        let dir = dir.as_ref();
        if !dir.dir_on_disk() {
            return Ok(());
        }
        let mut files: Vec<_> = crate::plat::fs::read_dir(dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        let mut replaced = Vec::new();
        for f in files {
            let bad = |msg: String| DuelError::CustomPack(format!("{}: {msg}", f.display()));
            let pack: CustomPack = serde_json::from_str(&crate::plat::fs::read_to_string(&f)?).map_err(|e| bad(e.to_string()))?;
            // A promo listing (the few cards we carry from a product) gives
            // way to the whole pack, keeping its prints' art and numbers.
            let promo = match self.set(&pack.code) {
                Some(s) if s.kind == SetKind::Promo => Some(s.clone()),
                Some(_) => return Err(bad(format!("set code {:?} is used twice", pack.code))),
                None => None,
            };
            if let Some(c) = pack.cards.iter().find(|c| !self.cards.contains_key(&c.id)) {
                return Err(bad(format!("{} ({}) is not in the card database: move it to \"pending\"", c.name, c.id)));
            }
            replaced.extend(pack.replaces.iter().cloned());
            let mut set = pack.into_set();
            if let Some(old) = promo {
                set.arts = old.arts;
                set.numbers = old.numbers;
                set.released = set.released.or(old.released);
            }
            self.add_set(set);
        }
        for code in replaced {
            if let Some(s) = self.sets.iter_mut().find(|s| s.code == code) {
                s.shop = Some(false);
            }
        }
        Ok(())
    }

    /// Every set, packs and decks, oldest first.
    pub fn sets(&self) -> &[CardSet] {
        &self.sets
    }

    /// The booster sets with cards to sell, oldest first (decks, promos,
    /// OCG sets and partial sets are never sold as packs). Gated: only
    /// ready ones.
    pub fn pack_sets(&self) -> Vec<&CardSet> {
        self.sets.iter().filter(|s| s.on_sale() && self.set_ready(s)).collect()
    }

    /// Hand out only ready content from now on (the game does; tools and
    /// most tests see everything): [`CardDb::pack_sets`], [`CardDb::ready_sets`]
    /// and [`CardDb::acquirable_ids`] leave out what isn't ready.
    pub fn gate(&mut self) {
        self.gated = true;
    }

    /// Whether [`CardDb::gate`] was called.
    pub fn is_gated(&self) -> bool {
        self.gated
    }

    /// `id` plays as printed: it is in the database and needs no script it
    /// lacks (`unimplemented`), and it isn't a locked GX card
    /// ([`CardDb::is_gx`]). Ungated, any card in the database is.
    pub fn is_ready(&self, id: CardId) -> bool {
        self.cards.get(&id).is_some_and(|c| !self.gated || (!c.unimplemented && !self.is_gx(id)))
    }

    /// `id` is a Yu-Gi-Oh! GX era card (`cards.era = 'gx'`): the game is
    /// Duel Monsters only for now, so it is locked: never acquirable, and a
    /// set or deck holding it is never ready. Cards the old engine had stay
    /// unlocked though printed in a GX set (rule `gx-cards-locked`).
    pub fn is_gx(&self, id: CardId) -> bool {
        self.gx.contains(&id)
    }

    /// Mark `id` a GX card (tests; the database's `cards.era` otherwise).
    pub fn set_gx(&mut self, id: CardId) {
        self.gx.insert(id);
    }

    /// Every card of `ids` is ready.
    pub fn all_ready(&self, ids: impl IntoIterator<Item = CardId>) -> bool {
        ids.into_iter().all(|id| self.is_ready(id))
    }

    /// Every card of `set` is ready: no half packs.
    pub fn set_ready(&self, set: &CardSet) -> bool {
        self.all_ready(set.cards.iter().map(|c| c.0))
    }

    /// Every set (packs, decks, boosters) that is ready, oldest first.
    pub fn ready_sets(&self) -> impl Iterator<Item = &CardSet> {
        self.sets.iter().filter(|s| self.set_ready(s))
    }

    /// The cards that can be acquired: [`CardDb::ids`], ready ones only.
    pub fn acquirable_ids(&self) -> Vec<CardId> {
        let mut ids = self.ids();
        ids.retain(|&id| self.is_ready(id));
        ids
    }

    /// `id` was only ever printed in the OCG: it is in some set, and every
    /// set holding it is an OCG one.
    pub fn is_ocg_only(&self, id: CardId) -> bool {
        let mut holding = self.sets.iter().filter(|s| s.cards.iter().any(|(c, _)| *c == id)).peekable();
        holding.peek().is_some() && holding.all(CardSet::is_ocg)
    }

    /// The art key of `id` as printed in set `code` (`None`: standard art,
    /// or no such set).
    pub fn art(&self, code: &str, id: CardId) -> Option<&str> {
        self.set(code)?.art(id)
    }

    /// The set `code`: one of [`CardDb::sets`], or a pack of Spirit Mode's
    /// (`spirit:armory+veto`, see [`crate::halves`]).
    pub fn set(&self, code: &str) -> Option<&CardSet> {
        self.sets.iter().find(|s| s.code == code).or_else(|| self.halves.as_ref()?.set(code))
    }

    /// Read what Spirit Mode's packs are made of (its `packs.json`). A
    /// missing file adds none: its shops then sell the real sets.
    pub fn load_halves(&mut self, path: impl AsRef<Path>) -> Result<(), DuelError> {
        let path = path.as_ref();
        if path.file_on_disk() {
            self.halves = Some(std::sync::Arc::new(crate::halves::Halves::load(path, self)?));
        }
        Ok(())
    }

    pub fn halves(&self) -> Option<&crate::halves::Halves> {
        self.halves.as_deref()
    }

    /// Load every card from a SQLite card database (`assets/data/cards/cards.db`;
    /// schema in `tools/cards/schema.sql`) with their effects: the compiled
    /// YGOScript (`cards.dat`, `cards.idx`) beside it, if there is one.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        let path = path.as_ref();
        let mut db = Self::load_cards(path)?;
        if let Some(dir) = path.parent() {
            db.load_scripts_from(dir).map_err(DuelError::Scripts)?;
        }
        Ok(db)
    }

    /// The cards, sets and relations as one file for the game in a browser,
    /// which has no SQLite ([`CardDb::load_cards`] there reads it: the
    /// database's path, ending `.cbor`). For a database just loaded with
    /// [`CardDb::load_cards`]: effects aren't in it.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut cards: Vec<&CardData> = self.cards.values().collect();
        cards.sort_unstable_by_key(|c| c.id);
        let mut out = Vec::new();
        ciborium::into_writer(&(cards, &self.sets, &self.relations, &self.gx), &mut out).expect("written to memory");
        out
    }

    /// The cards of a [`CardDb::snapshot`].
    pub fn from_snapshot(bytes: &[u8]) -> Result<Self, DuelError> {
        type Snapshot = (Vec<CardData>, Vec<CardSet>, HashMap<CardId, Vec<Relation>>, std::collections::HashSet<CardId>);
        let (cards, sets, relations, gx): Snapshot = ciborium::from_reader(bytes).map_err(|e| DuelError::Scripts(format!("cards.cbor: {e}")))?;
        let mut db = Self::from_cards(cards);
        db.sets = sets;
        db.relations = relations;
        db.gx = gx;
        Ok(db)
    }

    /// See [`CardDb::snapshot`].
    #[cfg(target_family = "wasm")]
    pub fn load_cards(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        Self::from_snapshot(&crate::plat::fs::read(path.as_ref().with_extension("cbor"))?)
    }

    /// The cards of a card database without their effects (the compiler
    /// reads names from it). `subtypes` is a JSON array. The `effects`
    /// column (the old JSON effects) is kept as data but not read: card
    /// effects are YGOScript.
    #[cfg(not(target_family = "wasm"))]
    pub fn load_cards(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        use rusqlite::{Connection, OpenFlags};

        let path = path.as_ref();
        // Opening a missing file read-only fails cleanly instead of creating it.
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut stmt = conn.prepare(
            "SELECT id, name, kind, subtypes, attribute, race, level, atk, def, text, unimplemented, set_code
             FROM cards",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, CardId>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, u8>(6)?,
                r.get::<_, i32>(7)?,
                r.get::<_, i32>(8)?,
                r.get::<_, String>(9)?,
                r.get::<_, bool>(10)?,
                r.get::<_, String>(11)?,
            ))
        })?;
        let mut cards = Vec::new();
        for row in rows {
            let (id, name, kind, subtypes, attribute, race, level, atk, def, text, unimplemented, set_code) = row?;
            cards.push(CardData {
                id,
                name,
                kind: serde_json::from_value(serde_json::Value::String(kind))?,
                subtypes: serde_json::from_str(&subtypes)?,
                attribute,
                race,
                level,
                atk,
                def,
                text,
                effects: Vec::new(),
                unimplemented,
                set_code,
            });
        }
        let mut db = Self::from_cards(cards);
        db.gx = load_gx(&conn)?;
        db.sets = load_sets(&conn)?;
        db.relations = load_relations(&conn)?;
        db.relations.retain(|id, _| db.cards.contains_key(id));
        for list in db.relations.values_mut() {
            list.retain(|r| db.cards.contains_key(&r.id));
        }
        db.sort_relations();
        Ok(db)
    }

    /// Every card id, Tokens too, sorted (names for scripts: Multiply's
    /// "Kuriboh Token").
    pub fn all_ids(&self) -> Vec<CardId> {
        let mut ids: Vec<_> = self.cards.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// All card ids but Tokens, sorted (stable order for seeded deck
    /// building).
    pub fn ids(&self) -> Vec<CardId> {
        let mut ids: Vec<_> = self.cards.values().filter(|c| !c.is_token()).map(|c| c.id).collect();
        ids.sort_unstable();
        ids
    }

    /// Build a random deck of `size` cards from the whole pool, at most
    /// `max_copies` of each card (fewer if the pool is too small).
    pub fn random_deck(&self, size: usize, max_copies: usize, seed: u64) -> Vec<CardId> {
        use rand::SeedableRng;
        use rand::seq::SliceRandom;
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        let mut pool: Vec<CardId> = self
            .acquirable_ids()
            .into_iter()
            .filter(|id| !self.cards[id].is_extra_deck())
            .flat_map(|id| std::iter::repeat_n(id, max_copies))
            .collect();
        pool.shuffle(&mut rng);
        pool.truncate(size);
        pool
    }

    /// An Extra Deck for an AI: one of each Fusion Monster among `pool`
    /// (at most 15), sorted.
    pub fn extra_deck_from(&self, pool: impl IntoIterator<Item = CardId>) -> Vec<CardId> {
        let mut ids: Vec<CardId> =
            pool.into_iter().filter(|id| self.cards.get(id).is_some_and(|c| c.is_extra_deck())).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.truncate(crate::save::EXTRA_MAX);
        ids
    }

    /// The ids of every card in `set` (e.g. `vol1`), sorted.
    pub fn ids_in_set(&self, set: &str) -> Vec<CardId> {
        let mut ids: Vec<_> = self.cards.values().filter(|c| c.set_code == set).map(|c| c.id).collect();
        ids.sort_unstable();
        ids
    }

    pub fn get(&self, id: CardId) -> Option<&CardData> {
        self.cards.get(&id).or_else(|| crate::ridden::data(id))
    }

    /// The name `id` goes by when building a deck: the card its name is
    /// always treated as (Harpie Lady 1/2/3 and Cyber Harpie Lady: "Harpie
    /// Lady"), else its own. Copies are limited per name, so these share
    /// Harpie Lady's limit.
    pub fn name_key(&self, id: CardId) -> CardId {
        self.alt_art(id)
    }

    /// The card named `name` (case and surrounding spaces ignored). Errors
    /// when no card or more than one card has that name.
    pub fn find_by_name(&self, name: &str) -> Result<CardId, String> {
        let want = name.trim().to_lowercase();
        let mut hits: Vec<CardId> =
            self.cards.values().filter(|c| c.name.to_lowercase() == want).map(|c| c.id).collect();
        hits.sort_unstable();
        match hits.as_slice() {
            [id] => Ok(*id),
            [] => Err(format!("no card is named {name:?}")),
            _ => Err(format!("{} cards are named {name:?}: {hits:?}", hits.len())),
        }
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    /// Load compiled YGOScript (`cards.dat`, `cards.idx`): each scripted
    /// card's effects are the script's. The cards' stats stay this
    /// database's.
    pub fn load_scripts(&mut self, dat: Vec<u8>, idx: Vec<u8>) -> Result<(), String> {
        use crate::script::{file::DatFile, load};
        let file = DatFile::read(dat, idx, crate::script::file::game_version())?;
        for code in file.codes() {
            let bytes = file.entry(code).expect("listed");
            let script = load::read_card(bytes).map_err(|e| format!("card {code}: {e}"))?;
            let Some(card) = self.cards.get_mut(&code) else {
                return Err(format!("cards.dat has a script for card {code}, which isn't in the database"));
            };
            card.effects = load::shells(card, &script)?;
            card.unimplemented = false;
            self.scripts.insert(code, std::sync::Arc::new(script));
        }
        Ok(())
    }

    /// Load compiled sigils and curses (`sigils.dat`, `sigils.idx`).
    pub fn load_sigils(&mut self, dat: Vec<u8>, idx: Vec<u8>) -> Result<(), String> {
        use crate::script::{file::SigilFile, load};
        let file = SigilFile::read(dat, idx, crate::script::file::game_version())?;
        for id in file.ids() {
            let script = load::read_sigil(file.entry(id).expect("listed")).map_err(|e| format!("sigil {id}: {e}"))?;
            let effects = load::shells(&CardData::sigil(0, id), &script)?;
            self.sigils.insert(id.to_string(), std::sync::Arc::new(SigilScript { script: std::sync::Arc::new(script), effects }));
        }
        Ok(())
    }

    /// Whether the sigil or curse `id` has a script.
    pub fn sigil_scripted(&self, id: &str) -> bool {
        self.sigils.contains_key(id)
    }

    /// The archetypes scripts look for (`archetype("Harpie")`), each once.
    pub fn script_archetypes(&self) -> std::collections::BTreeSet<String> {
        let mut out = std::collections::BTreeSet::new();
        for s in self.scripts.values().map(|s| &**s).chain(self.sigils.values().map(|s| &*s.script)) {
            let mut at = 0;
            while at < s.bytes.len() {
                let Ok(i) = crate::script::load::decode(&s.bytes, &mut at) else { break };
                if let (crate::script::op::Op::Archetype, Some(crate::script::load::Arg::Str(a))) = (i.op, i.args.first()) {
                    out.insert(a.clone());
                }
            }
        }
        out
    }

    /// Put the sigil or curse scripted as `key` in this database as `id`
    /// (from `SIGIL_ID_BASE`), for a Duel: `false` if it has no script.
    pub fn insert_sigil(&mut self, id: CardId, key: &str, name: &str) -> bool {
        let Some(s) = self.sigils.get(key).cloned() else { return false };
        self.put_sigil(id, &s, name);
        true
    }

    /// [`Self::insert_sigil`] for one whose script is the YGOScript source
    /// `src` (Pure Chaos's rolled effect).
    pub fn insert_sigil_source(&mut self, id: CardId, src: &str, name: &str) -> Result<(), String> {
        let s = self.compile_sigil(src, name)?;
        self.put_sigil(id, &s, name);
        Ok(())
    }

    /// Whether the sigil source `src` compiles with these cards; an error
    /// says why not.
    pub fn check_sigil_source(&self, src: &str) -> Result<(), String> {
        self.compile_sigil(src, "sigil").map(|_| ())
    }

    fn compile_sigil(&self, src: &str, name: &str) -> Result<SigilScript, String> {
        let bytes = crate::script::compile_sigil(src, &crate::script::Idents::from_db(self)).map_err(|e| e.to_string())?;
        let script = crate::script::load::read_sigil(&bytes)?;
        let effects = crate::script::load::shells(&CardData::sigil(0, name), &script)?;
        Ok(SigilScript { script: std::sync::Arc::new(script), effects })
    }

    fn put_sigil(&mut self, id: CardId, s: &SigilScript, name: &str) {
        self.scripts.insert(id, s.script.clone());
        self.cards.insert(id, CardData { effects: s.effects.clone(), ..CardData::sigil(id, name) });
        for t in std::mem::take(&mut self.sigil_tokens) {
            self.cards.insert(t.id, t);
        }
    }

    /// [`Self::load_scripts`] and [`Self::load_sigils`] from the `.dat` and
    /// `.idx` files in `dir`; nothing for a pair that isn't there.
    pub fn load_scripts_from(&mut self, dir: impl AsRef<Path>) -> Result<(), String> {
        let dir = dir.as_ref();
        let read = |n: &str| {
            let p = dir.join(n);
            crate::plat::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))
        };
        if dir.join("cards.dat").on_disk() {
            self.load_scripts(read("cards.dat")?, read("cards.idx")?)?;
        }
        if dir.join("sigils.dat").on_disk() {
            self.load_sigils(read("sigils.dat")?, read("sigils.idx")?)?;
            // Beside the cards: `cards/`, `rogue/`.
            self.sigil_tokens = crate::rogue::custom_tokens(dir.join("../rogue")).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// A card's YGOScript code, if it has some.
    pub fn script(&self, id: CardId) -> Option<&crate::script::load::CardScript> {
        self.scripts.get(&id).map(|s| &**s).or_else(|| crate::ridden::script(id))
    }

    /// [`Self::script`], shared.
    pub fn script_arc(&self, id: CardId) -> Option<std::sync::Arc<crate::script::load::CardScript>> {
        self.scripts.get(&id).cloned().or_else(|| crate::ridden::script_arc(id))
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }
}

/// The GX era cards (`cards.era = 'gx'`); none in a database without the
/// column.
#[cfg(not(target_family = "wasm"))]
fn load_gx(conn: &rusqlite::Connection) -> Result<std::collections::HashSet<CardId>, DuelError> {
    let has_era: bool =
        conn.query_row("SELECT EXISTS (SELECT 1 FROM pragma_table_info('cards') WHERE name = 'era')", [], |r| r.get(0))?;
    if !has_era {
        return Ok(Default::default());
    }
    let mut stmt = conn.prepare("SELECT id FROM cards WHERE era = 'gx'")?;
    let ids = stmt.query_map([], |r| r.get::<_, CardId>(0))?.collect::<Result<_, _>>()?;
    Ok(ids)
}

/// Booster sets and their card lists. A database without the `sets` table
/// (older card files) simply has no sets.
#[cfg(not(target_family = "wasm"))]
fn load_sets(conn: &rusqlite::Connection) -> Result<Vec<CardSet>, DuelError> {
    let has_sets: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'set_cards')",
        [],
        |r| r.get(0),
    )?;
    if !has_sets {
        return Ok(Vec::new());
    }
    // Pack odds columns came later: older databases use the defaults.
    let has_odds: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('sets') WHERE name = 'rare_odds')",
        [],
        |r| r.get(0),
    )?;
    let odds_cols = if has_odds { "short_print_chance, rare_odds" } else { "NULL, NULL" };
    let has_column = |table: &str, column: &str| -> Result<bool, rusqlite::Error> {
        conn.query_row(
            &format!("SELECT EXISTS (SELECT 1 FROM pragma_table_info('{table}') WHERE name = ?)"),
            [column],
            |r| r.get(0),
        )
    };
    // Set kinds, dates and art came later still.
    let kind_cols = if has_column("sets", "kind")? { "kind, released" } else { "'pack', NULL" };
    let art_col = if has_column("set_cards", "art")? { "art" } else { "NULL" };
    // And regions after those.
    let region_cols = if has_column("sets", "region")? { "region, complete" } else { "'tcg', 1" };
    // And eras after those.
    let era_col = if has_column("sets", "era")? { "era" } else { "NULL" };
    let mut stmt = conn.prepare(&format!(
        "SELECT code, name, pack_image, price, pack_size, {odds_cols}, {kind_cols}, {region_cols}, {era_col} FROM sets"
    ))?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                CardSet {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    pack_image: r.get(2)?,
                    pack_over: None,
                    price: r.get(3)?,
                    pack_size: r.get::<_, u32>(4)? as usize,
                    cards: Vec::new(),
                    odds: PackOdds::default(),
                    kind: match r.get::<_, String>(7)?.as_str() {
                        "deck" => SetKind::Deck,
                        "promo" => SetKind::Promo,
                        _ => SetKind::Pack,
                    },
                    released: r.get(8)?,
                    arts: Vec::new(),
                    weights: Vec::new(),
                    numbers: Vec::new(),
                    region: if r.get::<_, String>(9)? == "ocg" { Region::Ocg } else { Region::Tcg },
                    incomplete: r.get::<_, i64>(10)? == 0,
                    shop: None,
                    shop_chance: None,
                    gx: r.get::<_, Option<String>>(11)?.as_deref() == Some("gx"),
                },
                r.get::<_, Option<f64>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut sets = Vec::new();
    for (mut set, short_print, rare) in rows {
        if let Some(c) = short_print {
            set.odds.short_print_chance = c;
        }
        if let Some(json) = rare {
            let map: std::collections::BTreeMap<String, u32> = serde_json::from_str(&json)?;
            let odds: Vec<(Rarity, u32)> =
                map.iter().filter_map(|(k, &w)| Some((Rarity::from_db(k)?, w))).filter(|(_, w)| *w > 0).collect();
            if !odds.is_empty() {
                set.odds.rare_odds = odds;
            }
        }
        sets.push(set);
    }
    let mut stmt =
        conn.prepare(&format!("SELECT card_id, rarity, {art_col}, number FROM set_cards WHERE set_code = ? ORDER BY number"))?;
    for set in &mut sets {
        let rows = stmt.query_map([&set.code], |r| {
            Ok((
                r.get::<_, CardId>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (id, rarity, art, number) = row?;
            if let Some(rarity) = Rarity::from_db(&rarity) {
                set.cards.push((id, rarity));
                set.numbers.push((id, number));
            }
            if let Some(art) = art.filter(|a| !a.is_empty()) {
                set.arts.push((id, art));
            }
        }
    }
    sort_sets(&mut sets);
    Ok(sets)
}

/// The `card_relations` table; none in a database without it.
#[cfg(not(target_family = "wasm"))]
fn load_relations(conn: &rusqlite::Connection) -> Result<HashMap<CardId, Vec<Relation>>, DuelError> {
    let has: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'card_relations')",
        [],
        |r| r.get(0),
    )?;
    let mut out: HashMap<CardId, Vec<Relation>> = HashMap::new();
    if !has {
        return Ok(out);
    }
    let mut stmt = conn.prepare("SELECT card_id, related_id, link, param, rank, match FROM card_relations")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, CardId>(0)?,
            r.get::<_, CardId>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<String>>(3)?,
            r.get::<_, i32>(4)?,
            r.get::<_, Option<String>>(5)?,
        ))
    })?;
    for row in rows {
        let (card, id, link, param, rank, matched) = row?;
        let Some(link) = Link::from_db(&link) else { continue };
        let matched = matched.map(|m| m.split('|').filter(|w| !w.is_empty()).map(String::from).collect()).unwrap_or_default();
        out.entry(card).or_default().push(Relation { id, link, param, rank, matched });
    }
    Ok(out)
}

/// Oldest first; sets without a date last; then by code.
fn sort_sets(sets: &mut [CardSet]) {
    sets.sort_by(|a, b| {
        (a.released.is_none(), &a.released, &a.code).cmp(&(b.released.is_none(), &b.released, &b.code))
    });
}

/// A custom pack file (`assets/data/cards/packs/<code>.json`): a duelist's
/// own booster (`tools/rogue/import_character_pack.py`, see
/// `docs/rogue/CHARACTERS.md`), or a booster the shops sell, kind `pack`
/// (`tools/rogue/import_shop_packs.py`).
#[derive(Debug, Clone, Deserialize)]
pub struct CustomPack {
    pub code: String,
    pub name: String,
    #[serde(default = "character_kind")]
    pub kind: SetKind,
    pub pack_image: String,
    pub pack_size: usize,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub short_print_chance: Option<f64>,
    /// Rare-slot weights by rarity (`{"rare": 80, "ultra": 20}`).
    #[serde(default)]
    pub rare_odds: Option<std::collections::BTreeMap<Rarity, u32>>,
    /// The cards it draws, in list order.
    pub cards: Vec<CustomPackCard>,
    /// Cards it will draw once they are in the database (never drawn now).
    #[serde(default)]
    pub pending: Vec<CustomPackCard>,
    /// First release, `YYYY-MM-DD` (where it is listed).
    #[serde(default)]
    pub released: Option<String>,
    #[serde(default)]
    pub region: Region,
    /// See [`CardSet::shop_chance`].
    #[serde(default)]
    pub shop_chance: Option<f64>,
    /// Sets this pack takes off sale (the Tournament Pack Collection: TP1-TP5).
    #[serde(default)]
    pub replaces: Vec<String>,
}

fn character_kind() -> SetKind {
    SetKind::Character
}

#[derive(Debug, Clone, Deserialize)]
pub struct CustomPackCard {
    pub id: CardId,
    #[serde(default)]
    pub name: String,
    pub rarity: Rarity,
    /// Upstream's card weight: may be a fraction (1.5).
    #[serde(default = "one")]
    pub weight: f64,
}

fn one() -> f64 {
    1.0
}

impl CustomPack {
    pub fn into_set(self) -> CardSet {
        let mut odds = PackOdds::default();
        if let Some(c) = self.short_print_chance {
            odds.short_print_chance = c;
        }
        if let Some(r) = self.rare_odds.filter(|r| r.values().any(|w| *w > 0)) {
            odds.rare_odds = r.into_iter().filter(|(_, w)| *w > 0).collect();
        }
        CardSet {
            weights: self.cards.iter().filter(|c| c.weight != 1.0).map(|c| (c.id, c.weight)).collect(),
            cards: self.cards.iter().map(|c| (c.id, c.rarity)).collect(),
            code: self.code,
            name: self.name,
            shop: (self.kind == SetKind::Pack).then_some(true),
            kind: self.kind,
            released: self.released,
            pack_image: self.pack_image,
            pack_over: None,
            price: self.price,
            pack_size: self.pack_size.max(1),
            odds,
            arts: Vec::new(),
            numbers: Vec::new(),
            region: self.region,
            incomplete: false,
            shop_chance: self.shop_chance,
            gx: false,
        }
    }
}

/// A deck list: card ids in the main deck.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckList {
    pub name: String,
    pub main: Vec<CardId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckFile {
    pub decks: Vec<DeckList>,
}

impl DeckFile {
    pub fn from_json_str(s: &str) -> Result<Self, DuelError> {
        Ok(serde_json::from_str(s)?)
    }

    pub fn load_json(path: impl AsRef<Path>) -> Result<Self, DuelError> {
        let s = crate::plat::fs::read_to_string(path)?;
        Self::from_json_str(&s)
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod snapshot_tests {
    use super::*;

    /// A browser reads the cards from a snapshot: the same cards, in the
    /// same sets, with the same relations and names.
    #[test]
    fn a_snapshot_holds_the_whole_database() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/data/cards");
        let db = CardDb::load_cards(dir.join("cards.db")).unwrap();
        let back = CardDb::from_snapshot(&db.snapshot()).unwrap();
        assert!(db.cards.len() > 2000);
        assert_eq!(db.cards.len(), back.cards.len());
        for (id, card) in &db.cards {
            assert_eq!(format!("{card:?}"), format!("{:?}", back.cards[id]));
        }
        assert_eq!(format!("{:?}", db.sets), format!("{:?}", back.sets));
        assert_eq!(db.relations.len(), back.relations.len());
        for (id, relations) in &db.relations {
            assert_eq!(format!("{relations:?}"), format!("{:?}", back.relations[id]));
        }
        assert_eq!(db.gx, back.gx);
        assert_eq!(db.alt_arts, back.alt_arts);
        assert_eq!(db.archetypes, back.archetypes);
    }
}
