//! Sigils that ask for a choice when gained (upstream's `choice_relics.py`
//! and DNA Rewrite's `monster_type`): Relic Picker, Card Picker, Name
//! Changer, DNA Rewrite, Weighted Coins, Weighted Dice and Golden Card
//! Sleeve. A sigil with a [`RunEffect::Choose`] queues a [`PendingChoice`]
//! on the run wherever it is gained (the shop, the starting sigil, a
//! duelist's relic, a fusion, another choice), and the run waits for it
//! before play goes on ([`RogueRun::pending_choice`]). The answer is kept
//! per sigil in [`RogueRun::chosen`].

use serde::{Deserialize, Serialize};

use crate::card::{CardDb, CardId, Subtype};
use crate::engine::{Luck, TreatAs};

use super::sigil::SigilDef;
use super::{RogueData, RogueRun, RunEffect};

/// What a choice sigil asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoiceKind {
    /// 1 of a few sigils offered (Relic Picker).
    Sigil,
    /// Any card in the game, added to the card pool (Card Picker).
    Card,
    /// An archetype the player's monsters also count as (Name Changer).
    Archetype,
    /// The Type the player's monsters become (DNA Rewrite).
    Race,
    /// Heads or tails (Weighted Coins).
    Coin,
    /// A die number, 1 to 6 (Weighted Dice).
    Die,
    /// A card of the current Deck (Golden Card Sleeve).
    DeckCard,
    /// The held sigil to copy in the next duel (Copycat Mirror); asked
    /// before each duel, not when gained.
    CopySigil,
    /// A card of the beaten opponent's Deck, added to the card pool (Lucky
    /// Loot); asked after a win. The options are card ids.
    LootCard,
}

impl ChoiceKind {
    /// What the choice screen asks.
    pub fn prompt(self) -> &'static str {
        match self {
            ChoiceKind::Sigil => "Choose 1 sigil to gain",
            ChoiceKind::Card => "Choose any card to add to your card pool",
            ChoiceKind::Archetype => "Choose an archetype",
            ChoiceKind::Race => "Choose a monster Type",
            ChoiceKind::Coin => "Choose the face your coins will favour",
            ChoiceKind::Die => "Choose the number your dice will favour",
            ChoiceKind::DeckCard => "Choose a card from your Deck",
            ChoiceKind::CopySigil => "Choose a sigil to copy this Duel",
            ChoiceKind::LootCard => "Choose a card from your opponent's Deck",
        }
    }
}

/// A sigil's choice, kept for the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chosen {
    /// An archetype (a name part such as `Harpie`).
    Archetype(String),
    /// A Type, as in [`crate::effects::RACES`].
    Race(String),
    /// Heads (true) or tails.
    Coin(bool),
    /// 1 to 6.
    Die(u8),
    /// A card (Golden Card Sleeve's).
    Card(CardId),
}

impl Chosen {
    /// The choice in words ("Heads", "Dragon", "4", "\"Harpie\"").
    pub fn label(&self, db: Option<&CardDb>) -> String {
        match self {
            Chosen::Archetype(a) => format!("\"{a}\""),
            Chosen::Race(r) => super::race_label(r),
            Chosen::Coin(h) => if *h { "Heads" } else { "Tails" }.into(),
            Chosen::Die(n) => n.to_string(),
            Chosen::Card(id) => db.and_then(|db| db.get(*id)).map_or_else(|| id.to_string(), |c| format!("\"{}\"", c.name)),
        }
    }
}

/// A choice waiting for the player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingChoice {
    /// The sigil that asks.
    pub sigil: String,
    pub kind: ChoiceKind,
    /// The sigils on offer (Relic Picker), rolled by
    /// [`crate::save::SaveData::prepare_run`]; empty until then.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// How many sigils to offer at once.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub count: u32,
    /// Rerolls left.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rerolls: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Every [`RunEffect::Choose`] of `s`: (kind, consumed, options, rerolls, weight).
fn chooses(s: &SigilDef) -> impl Iterator<Item = (ChoiceKind, bool, u32, u32, u32)> + '_ {
    s.run.iter().filter_map(|e| match e {
        RunEffect::Choose { pick, consumed, options, rerolls, weight } => Some((*pick, *consumed, *options, *rerolls, *weight)),
        _ => None,
    })
}

/// Whether sigil `s` is used up by its choice (Relic Picker, Card Picker):
/// it is never kept.
pub fn consumed_by_choice(s: &SigilDef) -> bool {
    chooses(s).any(|(_, consumed, ..)| consumed)
}

/// Whether sigil `s` asks for a choice when gained.
pub fn asks_choice(s: &SigilDef) -> bool {
    chooses(s).next().is_some()
}

/// The archetypes Name Changer offers: every name part a card effect or a
/// sigil looks for (`name_contains`, `name_has`; sigils' `names` and
/// counted names), so each has something in the game that checks for it
/// (upstream offers only archetypes with support). Sorted, each once.
pub fn archetypes(db: &CardDb, data: &RogueData) -> Vec<String> {
    fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(m) => {
                for (k, x) in m {
                    if let ("name_contains" | "name_has", serde_json::Value::String(s)) = (k.as_str(), x) {
                        out.push(s.clone());
                    }
                    walk(x, out);
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    // Toon cards look for Toon World or the Toon subtype, not a name:
    // choosing "Toon" adds the subtype (upstream's set code 0x62 and
    // TYPE_TOON).
    let mut out: Vec<String> = vec!["Toon".into()];
    for id in db.ids() {
        let Some(c) = db.get(id) else { continue };
        if c.effects.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::to_value(&c.effects) {
            walk(&v, &mut out);
        }
    }
    for s in &data.sigils {
        out.extend(s.boosts().iter().flat_map(|b| b.names.iter().cloned().chain(b.count.iter().flat_map(|c| c.names.clone()))));
        if let Ok(v) = serde_json::to_value(&s.effects) {
            walk(&v, &mut out);
        }
    }
    // Only names a monster in the game carries (a name part, not a word
    // looked for in a Spell's name), at least 3 letters.
    let monsters: Vec<String> = db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| c.is_monster()).map(|c| c.name.to_lowercase()).collect();
    let mut out: Vec<String> = out
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| s.chars().filter(|c| c.is_alphanumeric()).count() >= 3)
        .filter(|s| {
            let low = s.to_lowercase();
            monsters.iter().any(|m| m.contains(&low))
        })
        .collect();
    out.sort_by_key(|s| s.to_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out
}

impl RogueRun {
    /// Queue the choices sigil `s` asks for when gained. Golden Card
    /// Sleeve's card is marked in the trunk instead, whenever the player
    /// likes ([`RogueRun::unmarked_sleeve`]): nothing waits for it.
    pub(super) fn queue_choices(&mut self, s: &SigilDef) {
        for (kind, _, count, rerolls, _) in chooses(s).filter(|c| c.0 != ChoiceKind::DeckCard) {
            self.pending.push(PendingChoice { sigil: s.id.clone(), kind, options: Vec::new(), count, rerolls });
        }
    }

    /// The choice the run waits for (the oldest first), if any. Nothing
    /// else should happen until it is answered.
    pub fn pending_choice(&self) -> Option<&PendingChoice> {
        self.pending.first()
    }

    /// A held sigil whose Deck card isn't marked yet (Golden Card Sleeve).
    pub fn unmarked_sleeve<'a>(&self, data: &'a RogueData) -> Option<&'a SigilDef> {
        self.sigils
            .iter()
            .filter_map(|id| data.sigil(id))
            .find(|s| chooses(s).any(|c| c.0 == ChoiceKind::DeckCard) && !self.chosen.contains_key(&s.id))
    }

    /// The card Golden Card Sleeve marked, if any (with the sigil).
    pub fn marked_card<'a>(&self, data: &'a RogueData) -> Option<(&'a SigilDef, CardId)> {
        self.sigils.iter().filter_map(|id| data.sigil(id)).find_map(|s| match self.chosen.get(&s.id) {
            Some(Chosen::Card(c)) if chooses(s).any(|c| c.0 == ChoiceKind::DeckCard) => Some((s, *c)),
            _ => None,
        })
    }

    /// Mark card `card` for Golden Card Sleeve, for good. `Err`: no
    /// unmarked sleeve.
    #[allow(clippy::result_unit_err)]
    pub fn mark_card(&mut self, data: &RogueData, card: CardId) -> Result<(), ()> {
        let s = self.unmarked_sleeve(data).ok_or(())?;
        self.chosen.insert(s.id.clone(), Chosen::Card(card));
        Ok(())
    }

    /// The answer kept for sigil `id`'s choice.
    pub fn chosen(&self, id: &str) -> Option<&Chosen> {
        self.chosen.get(id)
    }

    /// Answer the waiting choice with `value` (an archetype, a Type, a coin
    /// face, a die number or a Deck card; Relic Picker and Card Picker
    /// have their own calls in [`crate::save::SaveData`]). `Err`: nothing
    /// waits, or `value` doesn't answer it.
    #[allow(clippy::result_unit_err)]
    pub fn answer_choice(&mut self, value: Chosen) -> Result<(), ()> {
        let p = self.pending.first().ok_or(())?;
        let fits = match (&p.kind, &value) {
            (ChoiceKind::Archetype, Chosen::Archetype(a)) => !a.trim().is_empty(),
            (ChoiceKind::Race, Chosen::Race(r)) => crate::effects::RACES.contains(&r.as_str()),
            (ChoiceKind::Coin, Chosen::Coin(_)) => true,
            (ChoiceKind::Die, Chosen::Die(n)) => (1..=6).contains(n),
            _ => false,
        };
        if !fits {
            return Err(());
        }
        let p = self.pending.remove(0);
        self.chosen.insert(p.sigil, value);
        Ok(())
    }

    /// The waiting Relic Picker choice: take `sigil` from its offer. It is
    /// gained (and may ask for a choice of its own). `Err`: no such offer.
    #[allow(clippy::result_unit_err)]
    pub fn take_offered_sigil(&mut self, data: &RogueData, sigil: &str) -> Result<Option<super::Fusion>, ()> {
        let p = self.pending.first().ok_or(())?;
        if p.kind != ChoiceKind::Sigil || !p.options.iter().any(|o| o == sigil) {
            return Err(());
        }
        if !data.obtainable(&self.sigils).iter().any(|o| o == sigil) {
            return Err(());
        }
        self.pending.remove(0);
        Ok(self.add_sigil(data, sigil))
    }

    /// The sigils a Relic Picker may offer now: obtainable, never another
    /// choice sigil nor Golden Card Sleeve (upstream's `relic_pool`), and
    /// not in `exclude`.
    pub fn picker_pool(&self, data: &RogueData, offerable: Vec<String>, exclude: &[String]) -> Vec<String> {
        offerable
            .into_iter()
            .filter(|id| !exclude.contains(id))
            .filter(|id| data.sigil(id).is_some_and(|s| !asks_choice(s) && !s.is_fusion()))
            .collect()
    }

    /// What the given sigils' choices change in a duel: the Type and
    /// archetypes the player's monsters are treated as, and their weighted
    /// coins and dice.
    pub fn duel_rules_of(&self, sigils: &[&SigilDef]) -> (TreatAs, Luck) {
        let mut treat = TreatAs::default();
        let mut luck = Luck::default();
        for s in sigils {
            for (kind, _, _, _, weight) in chooses(s) {
                let weight = weight.max(1);
                match (kind, self.chosen.get(&s.id)) {
                    (ChoiceKind::Race, Some(Chosen::Race(r))) => treat.race = Some(r.clone()),
                    (ChoiceKind::Archetype, Some(Chosen::Archetype(a))) => {
                        if !treat.archetypes.contains(a) {
                            treat.archetypes.push(a.clone());
                        }
                        // "Choosing Toon also makes them Toon monsters."
                        if a.eq_ignore_ascii_case("toon") && !treat.subtypes.contains(&Subtype::Toon) {
                            treat.subtypes.push(Subtype::Toon);
                        }
                    }
                    (ChoiceKind::Coin, Some(Chosen::Coin(h))) => luck.coin = Some((*h, weight)),
                    (ChoiceKind::Die, Some(Chosen::Die(n))) => luck.die = Some((*n, weight)),
                    _ => {}
                }
            }
        }
        (treat, luck)
    }

    /// [`RogueRun::duel_rules_of`] for the sigils in force (see
    /// [`RogueRun::owned`]).
    pub fn duel_rules(&self, data: &RogueData) -> (TreatAs, Luck) {
        let active: Vec<&SigilDef> = self.owned(data).collect();
        self.duel_rules_of(&active)
    }
}
