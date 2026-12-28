//! Ritual Summons, by a Ritual Spell Card or a sigil: where the Ritual
//! Monster comes from, and what is Tributed or banished for it (rule
//! `ritual-sigils`).

use super::*;
use crate::card::Subtype;
use crate::script::op::players_rule;

impl Duel {
    pub(super) fn ritual_monster(&self, p: PlayerId, r: CardRef) -> bool {
        r.player == p
            && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Ritual) && !self.summon_barred(p, c.id))
            && !(self.prohibitions() && self.prohibited_at(r))
    }

    /// The cards a Ritual Spell Card `p` activates finds its Ritual Monster
    /// among: their hand, their Deck (Ritual Archive) and their Extra Deck
    /// (Thousand-Hand Rite).
    pub(super) fn ritual_sources(&self, p: PlayerId) -> Vec<CardRef> {
        let pl = &self.players[p];
        let mut out: Vec<CardRef> = (0..pl.hand.len()).map(|i| CardRef::hand(p, i)).collect();
        if self.has_players_rule(p, players_rule::RITUALS_FROM_DECK) {
            out.extend((0..pl.deck.len()).map(|i| CardRef::new(p, Location::Deck, i)));
        }
        if self.has_players_rule(p, players_rule::RITUALS_IN_EXTRA) && !self.extra_locked(p) {
            out.extend((0..pl.extra.len()).map(|i| CardRef::extra(p, i)));
        }
        out
    }

    /// What `p` could use for the Ritual Monster at `monster`: their other
    /// monsters in the hand and on the field with a Level, Tributed, and
    /// those in their GY their sigils let them banish. `spell`: by a Ritual
    /// Spell Card.
    fn ritual_materials(&self, p: PlayerId, monster: CardRef, spell: bool) -> Vec<CardRef> {
        let rite = self.ritual_banishes(monster, spell);
        let leveled = |r: &CardRef| self.card_at(*r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster() && !c.is_token()) && self.level_of(*r) > 0;
        let mut out: Vec<CardRef> = (0..self.players[p].hand.len()).map(|k| CardRef::hand(p, k)).filter(|&r| r != monster && leveled(&r)).collect();
        // None is Tributed under Mask of Restrict.
        let tributes = !self.no_tributes();
        if !rite {
            out.retain(|&r| tributes && self.can_be_tributed(r));
        }
        if tributes {
            // Soul Exchange's face-up monsters too (a face-down one's Level
            // isn't known).
            let field = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.field_card(r).is_some());
            out.extend(field.chain(self.ritual_extras(p)).filter(|r| leveled(r) && self.can_be_tributed(*r)));
        }
        if (rite || self.has_players_rule(p, players_rule::RITUAL_GRAVE)) && !self.grave_banish_banned(p) && !self.grave_locked(p) {
            out.extend((0..self.players[p].graveyard.len()).map(|i| CardRef::grave(p, i)).filter(leveled));
        }
        out
    }

    /// The monsters in the hand used for the Ritual Monster at `monster` are
    /// banished, not Tributed: it comes from the Extra Deck by a Ritual
    /// Spell Card (Thousand-Hand Rite).
    fn ritual_banishes(&self, monster: CardRef, spell: bool) -> bool {
        spell && monster.loc == Location::Extra
    }

    /// The opponent's face-up monsters `p` may Tribute for a Ritual Summon
    /// as their own (Soul Exchange).
    fn ritual_extras(&self, p: PlayerId) -> Vec<CardRef> {
        self.tributable_extras(p).into_iter().filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up())).collect()
    }

    /// Whether `set` is what a Ritual Summon takes for Level `level`: their
    /// Levels make `level` or more, and none is more than needed (without
    /// any one, they would be short).
    pub(super) fn ritual_fine(&self, p: PlayerId, set: &[CardRef], level: i32) -> bool {
        let (ritual, exact) = (self.lasting.ritual, self.lasting.ritual_exact);
        let levels: Vec<i32> = set.iter().map(|&r| self.level_of(r) as i32).collect();
        let total: i32 = levels.iter().sum();
        let least = levels.iter().copied().min().unwrap_or(0);
        !set.is_empty() && total >= level && (!exact || total == level) && total - least < level && self.ritual_field_fine(p, set, ritual)
    }

    /// The Monster Zones allow `ritual` once those of `set` on the field are
    /// gone: a zone for it, Kaiser Colosseum, Rivalry of Warlords. And `p`
    /// must Tribute one of Soul Exchange's monsters when they can.
    fn ritual_field_fine(&self, p: PlayerId, set: &[CardRef], ritual: Option<CardId>) -> bool {
        let freed = set.iter().filter(|r| r.loc == Location::Monster && r.player == p).count();
        let extras = self.ritual_extras(p);
        ritual.map_or_else(|| self.has_room(p, freed), |id| self.takes(p, id, set)) && (extras.is_empty() || set.iter().any(|r| extras.contains(r)))
    }

    /// Whether `picked` (among `cands`) can grow into what a Ritual Summon
    /// takes for Level `level` (see [`Duel::ritual_fine`]).
    pub(super) fn ritual_completes(&self, p: PlayerId, cands: &[CardRef], picked: &[CardRef], level: i32) -> bool {
        self.ritual_completes_for(p, cands, picked, level, self.lasting.ritual, self.lasting.ritual_exact)
    }

    /// [`Self::ritual_completes`] for the Ritual Monster `ritual`. Which
    /// monsters leave the field matters, so each way is tried; of the
    /// others only the Levels do, however many there are (a whole GY).
    fn ritual_completes_for(&self, p: PlayerId, cands: &[CardRef], picked: &[CardRef], level: i32, ritual: Option<CardId>, exact: bool) -> bool {
        let (field, other): (Vec<CardRef>, Vec<CardRef>) = cands.iter().copied().filter(|r| !picked.contains(r)).partition(|r| r.loc == Location::Monster);
        let others: Vec<i32> = other.iter().map(|&r| self.level_of(r) as i32).filter(|&l| l > 0).collect();
        (0u32..1 << field.len()).any(|mask| {
            let mut set = picked.to_vec();
            set.extend(field.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, &r)| r));
            let total: i32 = set.iter().map(|&r| self.level_of(r) as i32).sum();
            let least = set.iter().map(|&r| self.level_of(r) as i32).min().unwrap_or(i32::MAX);
            let top = if set.is_empty() { others.iter().copied().max().unwrap_or(0) } else { least };
            // With none below Level `m`: what those others can add up to.
            let reaches = (1..=top).any(|m| {
                let sums = others.iter().filter(|&&l| (m..64).contains(&l)).fold(1u64, |s, &l| s | s << l);
                (0..64).any(|s| sums >> s & 1 == 1 && total + s >= level && (!exact || total + s == level) && total + s - m < level)
            });
            reaches && self.ritual_field_fine(p, &set, ritual)
        })
    }

    /// The Ritual Monsters of `from` that `p` has what it takes for.
    fn rituals_ready(&self, p: PlayerId, from: &[CardRef], spell: bool, exact: bool) -> Vec<CardRef> {
        if self.summons_shut(p) {
            return Vec::new();
        }
        let ready = |&r: &CardRef| {
            self.ritual_monster(p, r)
                && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| self.ritual_completes_for(p, &self.ritual_materials(p, r, spell), &[], c.level as i32, Some(c.id), exact))
        };
        // Copies in one pile are alike.
        let mut seen: Vec<(Location, CardId)> = Vec::new();
        let mut out = Vec::new();
        for &r in from {
            let key = (r.loc, self.card_at(r).unwrap_or_default());
            if !seen.contains(&key) && ready(&r) {
                seen.push(key);
                out.push(r);
            }
        }
        out
    }

    /// The monsters `code` that `p` can Ritual Summon now by a Ritual Spell
    /// Card.
    pub(super) fn rituals_named(&self, p: PlayerId, code: CardId) -> Vec<CardRef> {
        let from: Vec<CardRef> = self.ritual_sources(p).into_iter().filter(|&r| self.holds(r, code)).collect();
        self.rituals_ready(p, &from, true, false)
    }

    pub(super) fn ritual_possible(&self, p: PlayerId, code: CardId) -> bool {
        !self.rituals_named(p, code).is_empty()
    }

    /// The Ritual Monster at `r` can be Ritual Summoned by a Ritual Spell
    /// Card, for exactly its Level (Contract with the Abyss).
    pub(super) fn ritual_ready(&self, p: PlayerId, r: CardRef) -> bool {
        self.ritual_monster(p, r) && self.ritual_sources(p).contains(&r) && !self.rituals_ready(p, &[r], true, true).is_empty()
    }

    /// `can_ritual_summon(<cards>)`.
    pub(super) fn can_ritual_summon(&self, p: PlayerId, from: &[CardRef]) -> bool {
        !self.rituals_ready(p, from, false, false).is_empty()
    }

    /// `ritual_summon_from(<cards>)`: the player picks a Ritual Monster
    /// among the cards, what is Tributed for it, then its position. The
    /// monster, or `None` while they are asked.
    pub(super) fn ritual_from(&mut self, from: &[CardRef], ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<CardRef>> {
        let options = self.rituals_ready(ctx.me, from, false, false);
        self.ritual_with(options, true, false, false, ctx, ev)
    }

    /// A Ritual Spell Card's: one of `from`, asked which only when there is
    /// a difference (one in the hand, one in the Deck).
    pub(super) fn ritual_by_spell(&mut self, from: &[CardRef], exact: bool, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<CardRef>> {
        let options = self.rituals_ready(ctx.me, from, true, exact);
        self.ritual_with(options, false, true, exact, ctx, ev)
    }

    fn ritual_with(&mut self, options: Vec<CardRef>, ask: bool, spell: bool, exact: bool, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<CardRef>> {
        let me = ctx.me;
        let ask = ask || options.len() > 1;
        let Some(&first) = options.first() else { return Some(Vec::new()) };
        let monster = match ctx.picked.first() {
            Some(&m) if ask => m,
            None if ask => {
                ctx.positions.clear();
                self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, "Choose a Ritual Monster to Ritual Summon".into(), options, 1, 1) });
                return None;
            }
            _ => first,
        };
        let id = self.card_at(monster).unwrap_or_default();
        let (name, level) = self.card(id).map(|c| (c.name.clone(), c.level as i32)).unwrap_or_default();
        self.lasting.ritual = Some(id);
        self.lasting.ritual_exact = exact;
        let cands = self.ritual_materials(me, monster, spell);
        let rite = self.ritual_banishes(monster, spell);
        // All of them, then Done.
        if !ctx.pick_done {
            if !ask {
                ctx.positions.clear();
            }
            let most = cands.len();
            let how = match (rite, cands.iter().any(|r| r.loc == Location::Grave)) {
                (true, _) => "to banish from your hand or GY, or Tribute from the field,",
                (_, true) => "to Tribute, or to banish from your GY,",
                _ => "to Tribute",
            };
            let total = if exact { format!("Levels exactly {level}") } else { format!("Levels {level} or more") };
            let prompt = format!("Choose monsters {how} for \"{name}\" ({total})");
            self.picking = Some(Picking { ritual: Some(level), ..Picking::new(me, ctx.card, prompt, cands, 1, most) });
            return None;
        }
        let picked: Vec<CardRef> = ctx.picked[usize::from(ask)..].iter().copied().filter(|r| cands.contains(r)).collect();
        if !self.ritual_fine(me, &picked, level) {
            ctx.picked.clear();
            ctx.pick_done = false;
            return Some(Vec::new());
        }
        // Then its position, face-up Attack or Defense
        // (`Action::ChoosePosition` resumes here, the picks kept), or the
        // Dragon it rides instead.
        if !self.take_seat(id, &picked, ctx) {
            return None;
        }
        let rides = self.only_rides(me, id);
        if !rides && ctx.positions.is_empty() {
            self.choosing_position = Some((me, ctx.card, id));
            return None;
        }
        let defense = !rides && ctx.positions.remove(0);
        ctx.picked.clear();
        ctx.pick_done = false;
        let is = self.tracked(monster);
        // They go first, then the monster comes out.
        let (banished, mut tributed): (Vec<CardRef>, Vec<CardRef>) = picked.into_iter().partition(|r| r.loc == Location::Grave || rite && r.loc == Location::Hand);
        for (r, moved, _, owner) in self.take_all(&banished, ev) {
            self.put_in_banished(owner, moved, r, me, ev);
        }
        // The hand's from the last, so the others keep their places (with
        // some of the hand banished, none of it is Tributed).
        tributed.sort_by_key(|r| (r.loc == Location::Hand, std::cmp::Reverse(r.idx)));
        for r in tributed {
            self.tribute_cards(&[r], ev);
        }
        let at = is.and_then(|t| self.find(t));
        Some(at.and_then(|at| self.ritual_out(me, at, defense, ctx.card, ctx.procedure, ev)).into_iter().collect())
    }

    /// The Ritual Monsters in the Deck of a player whose sigil keeps them in
    /// the Extra Deck go there (Thousand-Hand Rite).
    pub(super) fn rituals_to_extra(&mut self) -> Vec<(PlayerId, CardId)> {
        let mut out = Vec::new();
        for p in 0..2 {
            if !self.has_players_rule(p, players_rule::RITUALS_IN_EXTRA) {
                continue;
            }
            for i in (0..self.players[p].deck.len()).rev() {
                let r = CardRef::new(p, Location::Deck, i);
                if self.owner_of(r) == p && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Ritual)) {
                    let card = self.players[p].deck.remove(i);
                    self.players[p].extra.push(card);
                    out.push((p, card.id));
                }
            }
        }
        out
    }
}
