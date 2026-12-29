use serde::{Deserialize, Serialize};

use crate::card::{CardData, CardKind, Subtype};

/// A sigil: a lasting boost for the rest of the run to the player's
/// face-up monsters (those of some races, attributes, names, Levels...; see
/// [`StatBoost`] for how they combine).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SigilDef {
    /// Stable id, kept in saves.
    pub id: String,
    pub name: String,
    /// Image file name (in the UI's sigil image directory).
    #[serde(default)]
    pub icon: String,
    /// Its shop price in coins, before any discount (upstream's relic price).
    #[serde(default = "default_price")]
    pub price: u32,
    /// Monster races it boosts (as in `CardData::race`).
    #[serde(default)]
    pub races: Vec<String>,
    /// Monster attributes it boosts (as in `CardData::attribute`).
    #[serde(default)]
    pub attributes: Vec<String>,
    /// Monsters whose name contains one of these (e.g. `Dark Magician`).
    #[serde(default)]
    pub names: Vec<String>,
    /// Normal Monsters.
    #[serde(default)]
    pub normal: bool,
    /// Effect Monsters.
    #[serde(default)]
    pub effect: bool,
    /// Fusion Monsters.
    #[serde(default)]
    pub fusion_monsters: bool,
    #[serde(default)]
    pub level_min: Option<u8>,
    #[serde(default)]
    pub level_max: Option<u8>,
    /// Monsters with an Equip Card attached.
    #[serde(default)]
    pub equipped: bool,
    /// Monsters with one of these subtypes (Ritual Vestment: `ritual`;
    /// Token Regiment: `token`).
    #[serde(default)]
    pub subtypes: Vec<Subtype>,
    /// Trap Cards that are monsters on the field (Trap Weaver).
    #[serde(default)]
    pub trap_monster: bool,
    #[serde(default)]
    pub atk: i32,
    #[serde(default)]
    pub def: i32,
    /// The main boost is given once per this (see [`BoostPer`]).
    #[serde(default)]
    pub per: Option<BoostPer>,
    /// The most the main boost gives with `per`.
    #[serde(default)]
    pub max: Option<i32>,
    /// What `per` counts, if not the boosted monsters (see [`CountOf`]).
    #[serde(default)]
    pub count: Option<CountOf>,
    /// The main boost applies only while all of these hold.
    #[serde(default, rename = "while")]
    pub while_: Vec<BoostWhile>,
    /// Further boosts on top of the main one (each its own sentence: "...
    /// gain 300 more ATK.").
    #[serde(default)]
    pub extra: Vec<StatBoost>,
    /// Older ids of this sigil (saves from before a rename).
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Owning every sigil listed here turns them into this one. A fusion
    /// sigil is never sold or offered.
    #[serde(default)]
    pub fusion: Vec<String>,
    /// It fuses once this many of `fusion` are owned, not all of them
    /// (upstream's `NEEDED`: Attribute Mutation, any 3 of the 6 Surgeries).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fusion_needed: Option<usize>,
    /// Pieces of `fusion` it always needs; `fusion_needed` counts them
    /// (upstream's `REQUIRED`: Unstable DNA). Such a fusion is made before
    /// the others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fusion_required: Vec<String>,
    /// What it did in a duel beyond stats, as the old JSON effects: kept as
    /// data, not run (duels run only YGOScript).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<serde_json::Value>,
    /// What it did as each duel started, as old JSON: kept, not run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start: Vec<serde_json::Value>,
    /// Its YGOScript source, for one written in the run (Pure Chaos's rolled
    /// effect). The others' are in `core/scripts/rogue`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    /// Those effects in words, after the stat sentences.
    #[serde(default)]
    pub effect_text: Option<String>,
    /// LP healed after each won duel (Jade Pendant).
    #[serde(default)]
    pub heal: i32,
    /// After-duel healing past the limit becomes 3 coins per 100 LP
    /// (Silver Chalice).
    #[serde(default)]
    pub overflow_coins: bool,
    /// LP gained when it is gained (Diamond Ankh).
    #[serde(default)]
    pub gain_lp: i32,
    /// Raises the after-duel healing limit (Diamond Ankh).
    #[serde(default)]
    pub cap_up: i32,
    /// LP healed after a win for every 10 coins held before its payout
    /// (Red Medicine).
    #[serde(default)]
    pub coin_heal: i32,
    /// Coins after a win below 2,000 LP, before healing (Phoenix IOU).
    #[serde(default)]
    pub clutch_coins: u32,
    /// Coins after a win in which a `survive_at` sigil saved its owner
    /// (Sacred Phoenix).
    #[serde(default)]
    pub saved_coins: u32,
    /// Every duel starts at exactly this many LP, and coins are doubled
    /// (Glass Shard).
    #[serde(default)]
    pub start_lp: Option<i32>,
    /// Both players start each duel with exactly this many LP, whatever
    /// the round, boss, Challenge level or curses say (Sudden Death).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub both_lp: Option<i32>,
    /// A won duel's coins times `[n, fast, turn]`: `fast` times instead if
    /// won by turn `turn` (a turn later going second), after Speed
    /// Duelist's (Sudden Death: `[3, 6, 6]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coins_times: Option<[u32; 3]>,
    /// The opponent starts each duel with this many fewer LP (Broken Seal).
    #[serde(default)]
    pub enemy_lp: i32,
    /// After each duel, the LP lost to your own cards come back (Ring of
    /// Defense).
    #[serde(default)]
    pub refund_self_loss: bool,
    /// Coins for every time you lost LP, paid after a win (No Pain No Gain).
    #[serde(default)]
    pub coins_per_loss: u32,
    /// Coins for each monster in your GY at the end, paid after a win
    /// (Golden Grave).
    #[serde(default)]
    pub coins_per_grave_monster: u32,
    /// Coins after each win (Loaded Purse, Blind Fortune).
    #[serde(default)]
    pub win_coins: u32,
    /// More coins after each won Shadow Duel (a boss: Bottomless Purse).
    #[serde(default)]
    pub boss_win_coins: u32,
    /// You start each duel with this many fewer LP, at least 1 (Wounded
    /// Merchant).
    #[serde(default)]
    pub start_lp_less: i32,
    /// You can't gain LP, in a duel or between them (Zombie's Bargain; its
    /// duel half is a `no_lp_gain` static).
    #[serde(default)]
    pub no_lp_gain: bool,
    /// No healing between duels (Glass Treasury).
    #[serde(default)]
    pub no_heal_between: bool,
    /// A won duel's coins grow by this many percent, rounded down, after
    /// Glass Shard's (Glass Treasury).
    #[serde(default)]
    pub coins_pct: u32,
    /// A win by turn 8 doubles the duel's coins, one after turn 12 halves
    /// them, a turn later going second (Speed Duelist).
    #[serde(default)]
    pub speed_coins: bool,
    /// You always go first (`true`: Premature Triumph) or second (Blind
    /// Fortune).
    #[serde(default)]
    pub go_first: Option<bool>,
    /// Your opening hand is this many cards smaller (Premature Triumph).
    #[serde(default)]
    pub opening_less: usize,
    /// Your hand size limit is this (Starving Library: 3).
    #[serde(default)]
    pub hand_limit: Option<usize>,
    /// Your hand size limit is this much smaller (Empty-Hand Pact: 2).
    #[serde(default)]
    pub hand_limit_less: usize,
    /// Shop prices in percent: everything, cards, packs (Wounded Merchant:
    /// 50).
    #[serde(default)]
    pub price_pct: Option<u32>,
    #[serde(default)]
    pub card_price_pct: Option<u32>,
    #[serde(default)]
    pub pack_price_pct: Option<u32>,
    /// Once per duel, LP that would reach 0 become this instead; the sigil
    /// is used up (Phoenix Feather). Its duel half is a `survive_at` static.
    #[serde(default)]
    pub consumed_on_save: bool,
    /// A cursed sigil (upstream's shadow relics): offered only after a won
    /// Shadow Duel, never sold; its upside and drawback are `boon` and
    /// `curse` (see docs/rogue/CURSED_RELICS.md).
    #[serde(default)]
    pub cursed: bool,
    #[serde(default)]
    pub boon: Option<String>,
    #[serde(default)]
    pub curse: Option<String>,
    /// Whether this game does what it says yet: one that doesn't is never
    /// offered (cursed sigils are added before their effects).
    #[serde(default = "yes")]
    pub implemented: bool,
    /// What it does outside the duel (coins, the shop, the card pool...).
    #[serde(default)]
    pub run: Vec<super::RunEffect>,
    /// Spirit Mode (`docs/spirit/SPIRIT_MODE.md`): what it is there.
    #[serde(default, skip_serializing_if = "SigilKind::is_sigil")]
    pub kind: SigilKind,
    /// The groups a sigil belongs to (ids).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<String>,
    /// The groups whose effects a sigil only changes (ids): it does nothing
    /// without them, so the shop seldom sells it until they were active in a
    /// Duel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// A group's effect at each Rank, I first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ranks: Vec<String>,
    /// What a group does outside the duel at each Rank, I first, one adding
    /// to the last (Treasury, Pot Luck).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rank_run: Vec<Vec<super::RunEffect>>,
    /// A buff's or passive's Duel Spirit (`None`: any Spirit's buff).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spirit: Option<String>,
    /// More sigil slots (Wider Circuit).
    #[serde(default, skip_serializing_if = "no_slots")]
    pub slots: usize,
    /// A buff offered only once this many Shadow Duels are won.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub after_bosses: u32,
    /// The symbol its icon is drawn with, and its colour
    /// (`tools/spirit/make_icons.py`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub glyph: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
}

/// What a [`SigilDef`] of Spirit Mode is: only sigils are sold and go in
/// slots, the rest act for the run's Duel Spirit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SigilKind {
    #[default]
    Sigil,
    /// Active while enough sigils of it are in slots.
    Group,
    /// A Duel Spirit's own effect.
    Passive,
    /// Gained after a won Shadow Duel.
    Buff,
}

impl SigilKind {
    pub fn is_sigil(&self) -> bool {
        *self == SigilKind::Sigil
    }
}

fn no_slots(n: &usize) -> bool {
    *n == 0
}

fn yes() -> bool {
    true
}

fn default_price() -> u32 {
    super::SIGIL_PRICE
}

impl SigilDef {
    pub fn is_fusion(&self) -> bool {
        !self.fusion.is_empty()
    }

    /// How many of its pieces it takes to fuse.
    pub fn pieces_needed(&self) -> usize {
        self.fusion_needed.unwrap_or(self.fusion.len())
    }

    /// Its effect, in the standard wording: "Warrior and Beast-Warrior
    /// monsters you control gain 300 ATK." A cursed sigil's is its boon,
    /// then its curse.
    pub fn text(&self) -> String {
        if let Some((boon, curse)) = self.parts() {
            return format!("{boon} {curse}");
        }
        self.has_boost()
            .then(|| self.boost().sentence(""))
            .into_iter()
            // "200 more ATK" adds to the main boost; one that applies at
            // other times (Sun and Moon Dial) doesn't.
            .chain(self.extra.iter().map(|b| b.sentence(if b.while_.is_empty() { "more " } else { "" })))
            .chain(self.effect_text.clone())
            // A group of Spirit Mode: each Rank's, one adding to the last.
            .chain(self.ranks.iter().zip(["I", "II", "III"]).map(|(t, n)| format!("Rank {n}: {t}")))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A cursed sigil's boon and curse (`None`: not cursed).
    pub fn parts(&self) -> Option<(&str, &str)> {
        match (&self.boon, &self.curse) {
            (Some(b), Some(c)) if self.cursed => Some((b, c)),
            _ => None,
        }
    }

    /// Whether it gives ATK or DEF at all (an effect-only sigil doesn't).
    pub fn has_boost(&self) -> bool {
        self.atk != 0 || self.def != 0
    }

    /// Whether it does something in a duel besides stats.
    pub fn has_effects(&self) -> bool {
        !self.effects.is_empty() || !self.start.is_empty() || self.script.is_some()
    }

    /// It in a Duel: `None` with no script (all it does is the run's, or
    /// Pure Chaos with nothing rolled).
    /// With what was chosen for it, `RogueRun::duel_card`.
    pub fn duel_card(&self, db: &crate::card::CardDb) -> Option<crate::engine::SigilCard> {
        (self.script.is_some() || db.sigil_scripted(&self.id)).then(|| crate::engine::SigilCard { id: self.id.clone(), name: self.name.clone(), choice: None, carried: 0, place: 0, script: self.script.clone() })
    }

    /// Whether what it does in a Duel is all there: nothing, or scripted.
    pub fn works_in_duel(&self, db: &crate::card::CardDb) -> bool {
        !self.duel_half() || db.sigil_scripted(&self.id)
    }

    /// Whether it needs a script for part of what it does: stat boosts,
    /// card effects, what it does as a duel starts, the opening hand and
    /// hand size, Phoenix Feather's save, weighted coins and dice. Duels run
    /// only YGOScript, so without one such a sigil doesn't work (see
    /// [`super::RogueData::gate`]). Pure Chaos brings its own, written as it
    /// is rolled. LP, coins, prices, turn order
    /// and the shop are the run's, and work.
    pub fn duel_half(&self) -> bool {
        self.has_effects()
            || self.has_boost()
            || !self.extra.is_empty()
            || self.opening_less > 0
            || self.hand_limit.is_some()
            || self.hand_limit_less > 0
            || self.consumed_on_save
            || self.run.iter().any(|r| match r {
                super::RunEffect::Choose { pick: super::ChoiceKind::Archetype | super::ChoiceKind::Race, .. } => true,
                super::RunEffect::Choose { weight, .. } => *weight > 0,
                _ => false,
            })
    }

    /// The cards it puts in the card pool or the shop (its `gain_cards` and
    /// `shop_stock`).
    pub fn cards_brought(&self) -> Vec<crate::card::CardId> {
        self.run
            .iter()
            .flat_map(|r| match r {
                super::RunEffect::GainCards { cards, .. } => cards.clone(),
                super::RunEffect::ShopStock { cards, missing_first, .. } => cards.iter().chain(missing_first).copied().collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// Whether `card` (with no Equip Card) is one of the monsters its main
    /// boost applies to.
    pub fn matches(&self, card: &CardData) -> bool {
        self.has_boost() && self.boost().matches(card, false)
    }

    /// The ATK and DEF it adds to `card` off the field (no Equip Card; a
    /// Trap is no monster there).
    pub fn bonus_for(&self, card: &CardData) -> (i32, i32) {
        self.boosts()
            .iter()
            .filter(|b| card.is_monster() && b.is_fixed() && b.matches(card, false))
            .fold((0, 0), |(a, d), b| (a + b.atk, d + b.def))
    }

    /// Its main boost.
    pub fn boost(&self) -> StatBoost {
        StatBoost {
            races: self.races.clone(),
            attributes: self.attributes.clone(),
            names: self.names.clone(),
            normal: self.normal,
            effect: self.effect,
            fusion_monsters: self.fusion_monsters,
            level_min: self.level_min,
            level_max: self.level_max,
            equipped: self.equipped,
            subtypes: self.subtypes.clone(),
            trap_monster: self.trap_monster,
            atk: self.atk,
            def: self.def,
            atk_pct: 0,
            def_pct: 0,
            per: self.per,
            max: self.max,
            count: self.count.clone(),
            while_: self.while_.clone(),
            count_base: 0,
        }
    }

    /// Every boost it gives: the main one, then the extra ones.
    pub fn boosts(&self) -> Vec<StatBoost> {
        self.has_boost()
            .then(|| self.boost())
            .into_iter()
            .chain(self.extra.iter().cloned())
            .collect()
    }
}

/// "beast-warrior" → "Beast-Warrior", "sea serpent" → "Sea Serpent",
/// "winged" → "Winged Beast".
pub fn race_label(race: &str) -> String {
    if race.eq_ignore_ascii_case("winged") {
        return "Winged Beast".into();
    }
    let mut out = String::with_capacity(race.len());
    let mut upper = true;
    for ch in race.chars() {
        if upper {
            out.extend(ch.to_uppercase());
        } else {
            out.push(ch);
        }
        upper = ch == ' ' || ch == '-';
    }
    out
}

/// "Ritual", "Token"...: how a subtype names its monsters.
fn subtype_label(s: Subtype) -> String {
    match s {
        Subtype::QuickPlay => "Quick-Play".into(),
        s => format!("{s:?}"),
    }
}

/// "A", "A and B", "A, B and C".
fn join_and(items: &[String]) -> String {
    join_with(items, "and")
}

/// "A", "A or B", "A, B or C".
fn join_or(items: &[String]) -> String {
    join_with(items, "or")
}

fn join_with(items: &[String], word: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} {word} {last}", rest.join(", ")),
    }
}

/// +`atk`/+`def` to one player's face-up monsters, for the whole duel.
/// A monster gets it if it meets any one of the conditions given: its race
/// is in `races`, its attribute in `attributes`, its name contains one of
/// `names`, it is a Normal Monster (`normal`), its Level is within
/// `level_min`..=`level_max` (if either is set), it has an Equip Card
/// (`equipped`), it has one of `subtypes`, or it is a Trap Card on the field
/// as a monster (`trap_monster`). With no conditions at all, every monster
/// gets it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatBoost {
    #[serde(default)]
    pub races: Vec<String>,
    #[serde(default)]
    pub attributes: Vec<String>,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub normal: bool,
    #[serde(default)]
    pub effect: bool,
    #[serde(default)]
    pub fusion_monsters: bool,
    #[serde(default)]
    pub level_min: Option<u8>,
    #[serde(default)]
    pub level_max: Option<u8>,
    #[serde(default)]
    pub equipped: bool,
    #[serde(default)]
    pub subtypes: Vec<Subtype>,
    #[serde(default)]
    pub trap_monster: bool,
    #[serde(default)]
    pub atk: i32,
    #[serde(default)]
    pub def: i32,
    /// Also this percentage of the monster's original ATK / DEF (at least
    /// 0, rounded down: Duelist Kingdom Rules).
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub atk_pct: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub def_pct: i32,
    /// Given once for each of these (none: once).
    #[serde(default)]
    pub per: Option<BoostPer>,
    /// With `per`, the most it gives (in ATK or DEF points).
    #[serde(default)]
    pub max: Option<i32>,
    /// With `per`, what counts instead of the boosted monsters.
    #[serde(default)]
    pub count: Option<CountOf>,
    /// It applies only while all of these hold.
    #[serde(default, rename = "while")]
    pub while_: Vec<BoostWhile>,
    /// With `per: ritual_summon`, the count from earlier duels (the run
    /// sets it).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub count_base: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn is_zero_i32(n: &i32) -> bool {
    *n == 0
}

/// What a boost is counted by. "Matching" monsters are those the boost
/// itself applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoostPer {
    /// Each different Attribute among their face-up monsters (Four Elements).
    Attribute,
    /// Each different Type among their face-up monsters (Prismatic Menagerie).
    Race,
    /// Each Normal Monster in their GY (Commoner's Epitaph).
    NormalInGrave,
    /// Each monster in their GY (Grave Lantern).
    MonsterInGrave,
    /// Each face-up Spell/Trap on the field, either side (Arcane Resonance).
    FaceUpSpellTrap,
    /// Each banished monster, either player's (Exile Standard).
    BanishedMonster,
    /// Each banished card, either player's (Dimensional Sovereign).
    Banished,
    /// Each face-up matching monster on the field, either side, the boosted
    /// one included (Harpies of a Feather).
    Matching,
    /// Each other face-up matching monster they control (Overcharge).
    OtherMatching,
    /// Each other face-up monster they control of the boosted one's Type
    /// (Kindred Bond).
    OtherSameRace,
    /// Each Ritual Summon they made since getting the sigil, across the run
    /// (Ritual Scar: the boost's `count_base` holds earlier duels').
    RitualSummon,
    /// Each Union monster card equipped to the boosted one (Unionize).
    UnionEquipped,
    /// Each monster card equipped to it (Union Buster).
    MonsterEquipped,
    /// Each Spell Counter on cards they control (Counterweight).
    SpellCounter,
    /// Each other face-up matching monster on the field, either side
    /// (All for One Terrorking).
    OtherOnField,
    /// Each face-up matching monster on the field, either side, and each
    /// matching monster in their GY (Dark Scorpion Squad).
    MatchingWithGrave,
}

/// The cards a counted boost counts, when not the monsters it boosts: those
/// whose name contains one of `names` or whose id is in `ids` ("Archfiend"
/// monsters), called `label` in its text ("Archfiend monster").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountOf {
    pub label: String,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub ids: Vec<u32>,
}

impl CountOf {
    pub fn matches(&self, card: &CardData) -> bool {
        card.is_monster() && (self.ids.contains(&card.id) || self.names.iter().any(|n| card.name.contains(n.as_str())))
    }
}

impl BoostPer {
    /// "for each different Attribute among monsters you control" (`who`:
    /// the matching monsters, "Harpie monster").
    fn words(self, who: &str) -> String {
        match self {
            BoostPer::Attribute => "for each different Attribute among monsters you control".into(),
            BoostPer::Race => "for each different Type among face-up monsters you control".into(),
            BoostPer::NormalInGrave => "for each Normal Monster in your GY".into(),
            BoostPer::MonsterInGrave => "for each monster in your GY".into(),
            BoostPer::FaceUpSpellTrap => "for each face-up Spell/Trap on the field".into(),
            BoostPer::BanishedMonster => "for each banished monster".into(),
            BoostPer::Banished => "for each banished card".into(),
            BoostPer::Matching => format!("for each face-up {who} on the field"),
            BoostPer::OtherMatching => format!("for each other face-up {who} you control"),
            BoostPer::OtherSameRace => "for each other face-up monster you control with the same Type".into(),
            BoostPer::RitualSummon => "for each time you Ritual Summon a monster after getting this relic".into(),
            BoostPer::UnionEquipped => "for each Union monster equipped to them".into(),
            BoostPer::MonsterEquipped => "for each monster equipped to them".into(),
            BoostPer::SpellCounter => "for each Spell Counter on your field".into(),
            BoostPer::OtherOnField => format!("for each other face-up {who} on the field"),
            BoostPer::MatchingWithGrave => format!("for each face-up {who} on the field and each one in your GY"),
        }
    }
}

/// When a boost applies, on its owner's side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "if", rename_all = "snake_case")]
pub enum BoostWhile {
    /// They have no cards in their hand (Last Word).
    HandEmpty,
    /// They control exactly this many monsters (Lone Champion).
    Monsters { count: usize },
    /// They control this many monsters or more (Solitary Tyrant).
    MonstersAtLeast { count: usize },
    /// Their GY holds a monster of each of these Attributes (Eclipse Locket).
    GraveAttributes { attributes: Vec<String> },
    YourTurn,
    OpponentsTurn,
    /// Their LP are lower than their opponent's.
    LpBehind,
    /// They control fewer monsters than their opponent.
    FewerMonsters,
    /// They control exactly 2 face-up monsters, of different Types, and no
    /// other monsters (Twin Banner).
    TwoTypes,
    /// They control no face-up Field Spell (Anime Rule #3).
    NoFieldSpell,
    /// Their Jester's Coin's last toss came up heads (`heads`) or tails.
    Jester { heads: bool },
    /// A Field Spell is face-up on the field, either side (Cold Blood).
    FieldSpell,
    /// They control a face-up Field Spell (Duelist Kingdom Rules).
    OwnFieldSpell,
}

impl BoostWhile {
    fn words(&self) -> String {
        match self {
            BoostWhile::HandEmpty => "you have no cards in your hand".into(),
            BoostWhile::Monsters { count: 1 } => "you control exactly 1 monster".into(),
            BoostWhile::Monsters { count } => format!("you control exactly {count} monsters"),
            BoostWhile::MonstersAtLeast { count } => format!("you control {count} or more monsters"),
            BoostWhile::GraveAttributes { attributes } => {
                let a: Vec<String> = attributes.iter().map(|a| format!("a {}", a.to_uppercase())).collect();
                format!("you have {} monster in your GY", join_and(&a))
            }
            BoostWhile::YourTurn => "it is your turn".into(),
            BoostWhile::OpponentsTurn => "it is your opponent's turn".into(),
            BoostWhile::LpBehind => "your LP are lower than your opponent's".into(),
            BoostWhile::FewerMonsters => "you control fewer monsters than your opponent".into(),
            BoostWhile::TwoTypes => "you control exactly 2 face-up monsters with different Types and no other monsters".into(),
            BoostWhile::NoFieldSpell => "you control no face-up Field Spell".into(),
            BoostWhile::Jester { heads: true } => "your last Jester's Coin toss was heads".into(),
            BoostWhile::Jester { heads: false } => "your last Jester's Coin toss was tails".into(),
            BoostWhile::FieldSpell => "a Field Spell is face-up on the field".into(),
            BoostWhile::OwnFieldSpell => "you control a face-up Field Spell".into(),
        }
    }
}

impl StatBoost {
    /// The same for every matching monster wherever it is (not counted or
    /// conditional), so it can be shown off the field.
    pub fn is_fixed(&self) -> bool {
        self.per.is_none() && self.while_.is_empty()
    }

    fn has_level(&self) -> bool {
        self.level_min.is_some() || self.level_max.is_some()
    }

    fn unconditional(&self) -> bool {
        self.races.is_empty()
            && self.attributes.is_empty()
            && self.names.is_empty()
            && !self.normal
            && !self.effect
            && !self.fusion_monsters
            && !self.has_level()
            && !self.equipped
            && self.subtypes.is_empty()
            && !self.trap_monster
    }

    /// Whether it applies to `card`; `equipped`: it has an Equip Card.
    pub fn matches(&self, card: &CardData, equipped: bool) -> bool {
        self.matches_as(card, equipped, None)
    }

    /// `matches`, with the card's Attributes `attributes` if given instead
    /// of its own (the Transplant sigils give monsters others).
    pub fn matches_as(&self, card: &CardData, equipped: bool, attributes: Option<&[String]>) -> bool {
        self.matches_traits(card, equipped, attributes, None, None)
    }

    /// [`StatBoost::matches_as`], with the monster's Types (`races`) and
    /// Level as they are on the field, if given (a Token copying another
    /// monster, a monster with every Type).
    pub fn matches_traits(
        &self,
        card: &CardData,
        equipped: bool,
        attributes: Option<&[String]>,
        races: Option<&[String]>,
        level: Option<u8>,
    ) -> bool {
        let printed: Vec<String> = card.attribute.iter().cloned().collect();
        let attributes = attributes.unwrap_or(&printed);
        let own_race: Vec<String> = card.race.iter().cloned().collect();
        let races = races.unwrap_or(&own_race);
        let level = level.unwrap_or(card.level);
        (card.kind == CardKind::Monster || (self.trap_monster && card.kind == CardKind::Trap))
            && (self.unconditional()
                || races.iter().any(|r| self.races.iter().any(|x| x.eq_ignore_ascii_case(r)))
                || attributes.iter().any(|a| self.attributes.iter().any(|x| x.eq_ignore_ascii_case(a)))
                || self.names.iter().any(|n| card.name.contains(n.as_str()))
                || (self.normal && card.subtypes.contains(&Subtype::Normal))
                || (self.effect && card.subtypes.contains(&Subtype::Effect))
                || (self.fusion_monsters && card.subtypes.contains(&Subtype::Fusion))
                || (self.has_level()
                    && self.level_min.is_none_or(|l| level >= l)
                    && self.level_max.is_none_or(|l| level <= l))
                || (self.equipped && equipped)
                || self.subtypes.iter().any(|s| card.subtypes.contains(s))
                || (self.trap_monster && card.kind == CardKind::Trap))
    }

    /// Whether `card` is one it counts with `per` (`count`, else the ones it
    /// boosts).
    pub fn counts(&self, card: &CardData) -> bool {
        match &self.count {
            Some(c) if !c.ids.is_empty() || !c.names.is_empty() => c.matches(card),
            _ => self.matches(card, false),
        }
    }

    /// "Warrior monsters you control gain 300 ATK." (`more`: "300 more ATK").
    pub fn sentence(&self, more: &str) -> String {
        let level = match (self.level_min, self.level_max) {
            (Some(a), Some(b)) if a == b => Some(format!("Level {a}")),
            (Some(a), Some(b)) => Some(format!("Level {a} to {b}")),
            (Some(a), None) => Some(format!("Level {a} or higher")),
            (None, Some(b)) => Some(format!("Level {b} or lower")),
            (None, None) => None,
        };
        let labels: Vec<String> = self
            .races
            .iter()
            .map(|r| race_label(r))
            .chain(self.names.iter().map(|n| format!("\"{n}\"")))
            .chain(self.attributes.iter().map(|a| a.to_uppercase()))
            .chain(self.normal.then(|| "Normal".to_string()))
            .chain(self.effect.then(|| "Effect".to_string()))
            .chain(self.fusion_monsters.then(|| "Fusion".to_string()))
            .chain(level)
            .chain(self.equipped.then(|| "Equipped".to_string()))
            .chain(self.subtypes.iter().map(|s| subtype_label(*s)))
            .chain(self.trap_monster.then(|| "Trap".to_string()))
            .collect();
        let who = match labels.as_slice() {
            [] => "Monsters".to_string(),
            [only] if only == "Normal" || only == "Effect" || only == "Ritual" || only == "Trap" => format!("{only} Monsters"),
            [only] if only == "Token" => "Tokens".to_string(),
            _ => format!("{} monsters", join_and(&labels)),
        };
        let gain = match (self.atk, self.def) {
            (a, d) if a == d => format!("{a} {more}ATK/DEF"),
            (a, 0) => format!("{a} {more}ATK"),
            (0, d) => format!("{d} {more}DEF"),
            (a, d) => format!("{a} {more}ATK and {d} {more}DEF"),
        };
        let one = match (&self.count, labels.as_slice()) {
            (Some(c), _) => c.label.clone(),
            (None, []) => "monster".to_string(),
            (None, _) => format!("{} monster", join_or(&labels)),
        };
        let mut out = format!("{who} you control gain {gain}");
        if let Some(per) = self.per {
            out = format!("{out} {}", per.words(&one));
        }
        if let Some(max) = self.max {
            out = format!("{out} (max. {max})");
        }
        out.push('.');
        let lead = match self.while_.as_slice() {
            [] => return out,
            [BoostWhile::YourTurn] => "During your turn".to_string(),
            [BoostWhile::OpponentsTurn] => "During your opponent's turn".to_string(),
            w => format!("While {}", join_and(&w.iter().map(BoostWhile::words).collect::<Vec<_>>())),
        };
        // "While ..., monsters you control gain ..." ("Warrior monsters" keeps its capital).
        let out = match out.strip_prefix("Monsters ") {
            Some(rest) => format!("monsters {rest}"),
            None => out,
        };
        format!("{lead}, {out}")
    }
}

