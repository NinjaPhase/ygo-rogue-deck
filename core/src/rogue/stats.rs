use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::action::AttackTarget;
use crate::card::{CardData, CardDb, CardId, CardKind, Subtype};
use crate::engine::{Duel, TOP_RANK, opponent};
use crate::event::Event;
use crate::state::{CardRef, MONSTER_ZONES, PlayerId};

/// "Dark Magician" and "Dark Magician Girl".
const MAGICIANS: [CardId; 2] = [46986414, 38033121];

/// What brought a player's LP to 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinalBlow {
    /// The attacking monster, or the card whose effect it was (`None`:
    /// not known).
    pub card: Option<CardId>,
    pub damage: u32,
    pub battle: bool,
    /// A direct attack.
    pub direct: bool,
}

/// How a lost run ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fate {
    pub opponent: String,
    /// The round lost (0-based).
    pub round: u32,
    pub shadow: bool,
    pub final_blow: Option<FinalBlow>,
    /// The opponent's LP when the duel ended.
    pub opponent_lp_left: i32,
}

/// A run's totals over its duels, for the run's end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunStats {
    pub duels: u32,
    /// Turns over all duels (both players' turns count).
    pub turns: u32,
    pub damage: u32,
    pub largest_hit: u32,
    pub summons: u32,
    /// Opponent cards destroyed.
    pub destroyed: u32,
    /// Damage dealt and attacks declared, per card.
    pub damage_by: BTreeMap<CardId, u32>,
    pub attacks_by: BTreeMap<CardId, u32>,
}

impl RunStats {
    pub fn add(&mut self, d: &DuelStats) {
        self.duels += 1;
        self.turns += d.turn;
        self.damage = self.damage.saturating_add(d.damage);
        self.largest_hit = self.largest_hit.max(d.largest_hit);
        self.summons += d.summons;
        self.destroyed += d.destroyed();
        for (c, n) in &d.damage_by {
            *self.damage_by.entry(*c).or_default() += n;
        }
        for (c, n) in &d.attacks_by {
            *self.attacks_by.entry(*c).or_default() += n;
        }
    }

    /// The run's best card: its id, damage and attacks.
    pub fn mvp(&self) -> Option<(CardId, u32, u32)> {
        mvp_of(&self.damage_by, &self.attacks_by)
    }
}

/// The card with the most damage (the lowest id on a tie).
fn mvp_of(
    damage: &BTreeMap<CardId, u32>,
    attacks: &BTreeMap<CardId, u32>,
) -> Option<(CardId, u32, u32)> {
    let (&card, &dmg) = damage
        .iter()
        .filter(|(_, d)| **d > 0)
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))?;
    Some((card, dmg, attacks.get(&card).copied().unwrap_or(0)))
}

/// What the player did in a duel, for the coin scorecard ([`scorecard`](super::scorecard)).
/// Events are counted by [`DuelStats::tally`]; what is on the field by
/// [`DuelStats::observe`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DuelStats {
    /// The turn number (both players' turns count).
    pub turn: u32,
    /// Monsters summoned in any way (not set).
    pub summons: u32,
    pub normal_summons: u32,
    pub tribute_summons: u32,
    pub flip_summons: u32,
    /// Special Summons, Fusion Summons included.
    pub special_summons: u32,
    pub fusion_summons: u32,
    pub ritual_summons: u32,
    pub normal_monsters: u32,
    pub effect_monsters: u32,
    pub level5_summons: u32,
    pub level8_summons: u32,
    pub monster_ids: BTreeSet<CardId>,
    pub races: BTreeSet<String>,
    pub attributes: BTreeSet<String>,
    /// Most face-up monsters controlled at once.
    pub most_face_up: u32,
    pub attacks: u32,
    /// Damage dealt to the opponent (battle and effects).
    pub damage: u32,
    pub largest_hit: u32,
    pub effect_damage: u32,
    pub highest_atk: u32,
    pub highest_def: u32,
    /// Opponent cards destroyed by battle / otherwise.
    pub destroyed_battle: u32,
    pub destroyed_other: u32,
    /// Cards banished by the player's effects.
    pub banished: u32,
    pub recovered: u32,
    pub spells: u32,
    pub traps: u32,
    pub monster_effects: u32,
    pub monsters_set: u32,
    pub spell_traps_set: u32,
    /// Cards drawn after the opening hands.
    pub draws: u32,
    pub took_damage: bool,
    /// The player's LP as last seen (`None`: not yet seen).
    pub my_lp: Option<i32>,
    /// Times the player lost LP (No Pain No Gain).
    pub lp_losses: u32,
    /// LP the player lost to their own card effects and costs (Ring of
    /// Defense), as last seen.
    pub self_lp_lost: i32,
    /// The player's sigils that kept them in the Duel at 0 LP, by their id
    /// (Phoenix Feather, Sacred Phoenix).
    pub saved_by: Vec<String>,
    /// Monsters in the player's GY, as last seen (Golden Grave).
    pub grave_monsters: u32,
    /// The most there were at once.
    pub most_grave_monsters: u32,
    /// The player's Ritual Summons this duel (Ritual Scar).
    pub rituals: u32,
    /// Coins the player paid during the duel, as last seen (Treasury).
    pub coins_paid: u32,
    /// Coins their sigils give them if they win, by the sigil's id, as last
    /// seen (Prize Belt, Pawn Ticket, Wanted Poster).
    pub coins_if_won: Vec<(String, u32)>,
    /// Dice rolled and coins tossed for the player's effects (Duke
    /// Devlin's unlock).
    pub dice_rolled: u32,
    pub coins_tossed: u32,
    /// The opponent took the first turn (Speed Duelist).
    pub went_second: bool,
    /// Damage past the opponent's 0 LP by the final blow.
    pub overkill: u32,
    /// The opponent's LP as last seen (LP events are clamped at 0, so the
    /// overkill needs the LP before the final blow).
    pub opponent_lp: i32,
    pub opponent_start_lp: i32,
    /// The opponent went from full LP to 0 in one of the player's turns.
    pub one_turn_kill: bool,
    /// Three face-up monsters with the same name at once.
    pub triple_threat: bool,
    /// Monsters on each side (the player's, the opponent's) as last seen.
    pub monsters: (u32, u32),
    /// Damage each of the player's cards dealt (its attacks, its effects),
    /// and the attacks each monster declared.
    pub damage_by: BTreeMap<CardId, u32>,
    pub attacks_by: BTreeMap<CardId, u32>,
    /// What brought the player's LP to 0, if something did.
    pub final_blow: Option<FinalBlow>,
    /// Spirit Mode (`Profile::note_spirit_duel`): the best Rank each group
    /// had, the most groups active and at Rank III at the same time...
    pub group_ranks: BTreeMap<String, u32>,
    pub most_groups: u32,
    pub most_top_groups: u32,
    /// ... "Dark Magician" and "Dark Magician Girl" controlled at the same
    /// time, and whether a monster with the Duel Spirit's name is, as last
    /// seen.
    pub magicians: bool,
    pub own_spirit: bool,
    /// The most "Pumpkin Tokens" controlled at the same time.
    pub most_pumpkins: u32,
    /// Times each card was Summoned, Set or activated by the player
    /// (Golden Card Sleeve).
    pub used_by: BTreeMap<CardId, u32>,
    /// Most monsters controlled at once, face-up or not (Bounty List).
    pub most_monsters: u32,
    /// The card in each monster zone, as summoned (attacks name a zone).
    zones: [[Option<CardId>; MONSTER_ZONES]; 2],
    /// The attack being made: its player, card and target.
    attack: Option<(PlayerId, Option<CardId>, AttackTarget)>,
    /// The card each player activated last, and who activated last.
    activated: [Option<CardId>; 2],
    last_activator: Option<PlayerId>,
    /// The opponent's LP when the player's current turn began (`None`: it
    /// is not the player's turn).
    turn_start_opponent_lp: Option<i32>,
    /// The player has tributed since their last Normal Summon.
    tributed: bool,
    /// A turn has begun (draws before it are the opening hands).
    started: bool,
}

impl DuelStats {
    pub fn new(opponent_lp: i32) -> Self {
        Self {
            opponent_lp,
            opponent_start_lp: opponent_lp,
            ..Default::default()
        }
    }

    /// Count `events` from `me`'s point of view.
    pub fn tally(&mut self, events: &[Event], me: PlayerId, db: &CardDb) {
        let card = |id: &CardId| db.get(*id);
        for e in events {
            self.note_zone(e);
            self.note_use(e, me);
            match e {
                Event::TurnStart { turn, player } => {
                    self.turn = *turn;
                    self.started = true;
                    self.tributed = false;
                    self.turn_start_opponent_lp = (*player == me).then_some(self.opponent_lp);
                }
                Event::Draw { player, .. } if *player == me && self.started => self.draws += 1,
                Event::DiceRolled { player, .. } if *player == me => self.dice_rolled += 1,
                Event::CoinToss { player, results } if *player == me => self.coins_tossed += results.len() as u32,
                Event::Tribute { player, .. } if *player == me => self.tributed = true,
                Event::Summon {
                    player,
                    card: c,
                    set,
                    ..
                } if *player == me => {
                    if *set {
                        self.monsters_set += 1;
                    } else {
                        self.normal_summons += 1;
                        if self.tributed {
                            self.tribute_summons += 1;
                        }
                        self.summoned(card(c));
                    }
                    self.tributed = false;
                }
                Event::FlipSummon {
                    player, card: c, ..
                } if *player == me => {
                    self.flip_summons += 1;
                    self.summoned(card(c));
                }
                Event::SpecialSummon {
                    player, card: c, ..
                } if *player == me => {
                    self.special_summons += 1;
                    self.summoned(card(c));
                }
                Event::FusionSummon {
                    player, card: c, ..
                } if *player == me => {
                    self.special_summons += 1;
                    self.fusion_summons += 1;
                    self.summoned(card(c));
                }
                Event::SetSpellTrap { player, .. } if *player == me => self.spell_traps_set += 1,
                Event::Attack {
                    player,
                    attacker,
                    target,
                }
                | Event::AttackChanged {
                    player,
                    attacker,
                    target,
                    ..
                } => {
                    let c = self
                        .zones
                        .get(*player)
                        .and_then(|z| z.get(*attacker))
                        .copied()
                        .flatten();
                    if *player == me && matches!(e, Event::Attack { .. }) {
                        self.attacks += 1;
                        if let Some(c) = c {
                            *self.attacks_by.entry(c).or_default() += 1;
                        }
                    }
                    self.attack = Some((*player, c, *target));
                }
                Event::Activate {
                    player, card: c, ..
                } => {
                    if let Some(slot) = self.activated.get_mut(*player) {
                        *slot = Some(*c);
                    }
                    self.last_activator = Some(*player);
                    if *player != me {
                        continue;
                    }
                    match card(c).map(|c| c.kind) {
                        Some(CardKind::Spell) => self.spells += 1,
                        Some(CardKind::Trap) => self.traps += 1,
                        Some(CardKind::Monster) => self.monster_effects += 1,
                        Some(CardKind::Sigil) | None => {}
                    }
                }
                Event::FieldActivated { player, .. } if *player == me => self.spells += 1,
                Event::Destroyed { player, battle, .. } if *player != me => {
                    if *battle {
                        self.destroyed_battle += 1
                    } else {
                        self.destroyed_other += 1
                    }
                }
                Event::Banished { by, .. } if *by == me => self.banished += 1,
                // The blow wasn't the last one.
                Event::SavedAtZero { player, sigil, lp, .. } => {
                    if *player == me {
                        self.saved_by.push(sigil.clone());
                        self.final_blow = None;
                        self.my_lp = Some(*lp);
                    } else {
                        self.overkill = 0;
                        self.one_turn_kill = false;
                        self.opponent_lp = *lp;
                    }
                }
                Event::LpChanged {
                    player,
                    delta,
                    lp,
                    battle,
                    ..
                } if *player == me => {
                    if *delta < 0 {
                        self.took_damage = true;
                        self.lp_losses += 1;
                        if *lp == 0 {
                            let them = opponent(me);
                            let (card, direct) = if *battle {
                                match self.attack {
                                    Some((p, c, target)) if p == them => {
                                        (c, target == AttackTarget::Direct)
                                    }
                                    _ => (None, false),
                                }
                            } else {
                                (
                                    self.activated[them]
                                        .filter(|_| self.last_activator == Some(them)),
                                    false,
                                )
                            };
                            self.final_blow = Some(FinalBlow {
                                card,
                                damage: delta.unsigned_abs(),
                                battle: *battle,
                                direct,
                            });
                        }
                    } else {
                        self.recovered += *delta as u32;
                    }
                    self.my_lp = Some(*lp);
                }
                Event::LpChanged {
                    delta, lp, battle, ..
                } => {
                    if *delta < 0 {
                        let hit = delta.unsigned_abs();
                        self.damage += hit;
                        self.largest_hit = self.largest_hit.max(hit);
                        if !battle {
                            self.effect_damage += hit;
                        }
                        // Whose damage: the attacker's, else the card the
                        // player activated last (if theirs was the last).
                        let source = if *battle {
                            self.attack.and_then(|(p, c, _)| c.filter(|_| p == me))
                        } else {
                            self.activated[me].filter(|_| self.last_activator == Some(me))
                        };
                        if let Some(c) = source {
                            *self.damage_by.entry(c).or_default() += hit;
                        }
                    }
                    if *lp == 0 && *delta < 0 {
                        self.overkill = (-(self.opponent_lp + delta)).max(0) as u32;
                        if self.turn_start_opponent_lp == Some(self.opponent_start_lp) {
                            self.one_turn_kill = true;
                        }
                    }
                    self.opponent_lp = *lp;
                }
                _ => {}
            }
        }
    }

    /// Note the card a summon (or a change of control) put in a zone.
    fn note_zone(&mut self, e: &Event) {
        let (player, zone, card) = match e {
            Event::Summon {
                player, card, zone, ..
            }
            | Event::FlipSummon { player, card, zone }
            | Event::SpecialSummon { player, card, zone }
            | Event::FusionSummon { player, card, zone }
            | Event::RitualSummon { player, card, zone }
            | Event::ControlChanged { player, card, zone } => (*player, *zone, *card),
            _ => return,
        };
        if let Some(z) = self.zones.get_mut(player).and_then(|z| z.get_mut(zone)) {
            *z = Some(card);
        }
    }

    /// Count a Summon, Set or activation of `me`'s for the card (Golden
    /// Card Sleeve; upstream's `summon`, `set` and `activate` events).
    fn note_use(&mut self, e: &Event, me: PlayerId) {
        let (player, card) = match e {
            Event::Summon { player, card, .. }
            | Event::FlipSummon { player, card, .. }
            | Event::SpecialSummon { player, card, .. }
            | Event::FusionSummon { player, card, .. }
            | Event::RitualSummon { player, card, .. }
            | Event::SetSpellTrap { player, card, .. }
            // A Field Spell's activation is an `Activate` too (after its
            // `FieldActivated`).
            | Event::Activate { player, card, .. } => (*player, *card),
            _ => return,
        };
        if player == me && card != 0 {
            *self.used_by.entry(card).or_default() += 1;
        }
    }

    /// Cards and effects the player activated.
    pub fn activations(&self) -> u32 {
        self.spells + self.traps + self.monster_effects
    }

    /// The card that dealt the most damage: its id, damage and attacks.
    pub fn mvp(&self) -> Option<(CardId, u32, u32)> {
        mvp_of(&self.damage_by, &self.attacks_by)
    }

    fn summoned(&mut self, card: Option<&CardData>) {
        self.summons += 1;
        let Some(c) = card else { return };
        self.monster_ids.insert(c.id);
        if let Some(r) = &c.race {
            self.races.insert(r.clone());
        }
        if let Some(a) = &c.attribute {
            self.attributes.insert(a.clone());
        }
        let has = |s: Subtype| c.subtypes.contains(&s);
        if has(Subtype::Normal) {
            self.normal_monsters += 1;
        }
        if has(Subtype::Effect) || has(Subtype::Flip) {
            self.effect_monsters += 1;
        }
        if has(Subtype::Ritual) {
            self.ritual_summons += 1;
        }
        if c.level >= 5 {
            self.level5_summons += 1;
        }
        if c.level >= 8 {
            self.level8_summons += 1;
        }
    }

    /// Note what `me` has on the field now (call after each [`tally`]).
    ///
    /// [`tally`]: DuelStats::tally
    pub fn observe(&mut self, duel: &Duel, me: PlayerId) {
        let mut face_up: Vec<CardId> = Vec::new();
        for z in 0..MONSTER_ZONES {
            let r = CardRef::monster(me, z);
            if let Some(m) = duel.field_card(r).filter(|m| m.position.is_face_up()) {
                face_up.push(m.card);
                self.highest_atk = self.highest_atk.max(duel.atk(r).max(0) as u32);
                self.highest_def = self.highest_def.max(duel.def(r).max(0) as u32);
            }
        }
        self.most_face_up = self.most_face_up.max(face_up.len() as u32);
        if face_up
            .iter()
            .any(|c| face_up.iter().filter(|d| *d == c).count() >= 3)
        {
            self.triple_threat = true;
        }
        let count = |p: PlayerId| duel.players[p].monsters.iter().flatten().count() as u32;
        self.monsters = (count(me), count(opponent(me)));
        self.most_monsters = self.most_monsters.max(self.monsters.0);
        self.my_lp = Some(duel.players[me].lp);
        self.went_second = duel.first_player() != me;
        self.coins_paid = duel.coins_paid(me);
        self.coins_if_won = duel.coins_if_won(me);
        if duel.spirit(me).is_some() {
            let groups = duel.active_groups(me);
            self.most_groups = self.most_groups.max(groups.len() as u32);
            self.most_top_groups = self.most_top_groups.max(groups.iter().filter(|g| g.1 >= TOP_RANK).count() as u32);
            for (id, rank) in groups {
                let best = self.group_ranks.entry(id).or_default();
                *best = (*best).max(rank);
            }
            self.magicians |= duel.controls_all(me, &MAGICIANS);
            self.own_spirit = duel.controls_own_spirit(me);
            self.most_pumpkins = self.most_pumpkins.max(duel.pumpkins(me));
        }
        self.grave_monsters = duel.players[me].graveyard.iter().filter(|&&id| duel.card(id).is_some_and(|c| c.is_monster())).count() as u32;
        self.most_grave_monsters = self.most_grave_monsters.max(self.grave_monsters);
    }

    pub fn cards_set(&self) -> u32 {
        self.monsters_set + self.spell_traps_set
    }

    pub fn destroyed(&self) -> u32 {
        self.destroyed_battle + self.destroyed_other
    }
}

