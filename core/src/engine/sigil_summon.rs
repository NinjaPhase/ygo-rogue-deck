//! Rogue sigils' summoning procedures (ygo-rogue-duelist's relics:
//! Illusionary Tribute, Tribute Free, Fusion Time, Spiritual Retribution,
//! Corpse Ritual, Silent Rite, Ritual Archive, Soul Fusion, Tainted Goddess
//! Blessing, Mimicry, Ritual Incense), kept apart from the rest of the
//! engine, which calls these hooks.

use super::*;
use super::ops::OpFlow;
use crate::action::SPELL_TRAP_TRIBUTE;

/// What these sigils keep track of during a duel.
#[derive(Debug, Clone, Default)]
pub(super) struct SigilSummonState {
    /// Each player's once-per-Duel Spell/Trap Tributes are used
    /// (Illusionary Tribute).
    spell_trap_tributed: [bool; 2],
    /// Names monsters have until the end of a turn: (where, which card, the
    /// name, that turn, whether it replaces the card's own name) (Tainted
    /// Goddess Blessing: also treated as; Mimicry: becomes).
    names: Vec<(CardRef, CardId, CardId, u32, bool)>,
    /// Original ATK/DEF monsters have until the end of a turn: (where,
    /// which card, ATK, DEF, that turn) (Mimicry).
    base_stats: Vec<(CardRef, CardId, i32, i32, u32)>,
    /// The turn each player last Normal Summoned without Tributing by a
    /// `no_tribute_once_for` (Court Audience).
    no_tribute_used: [Option<u32>; 2],
    /// The turn each player's `summon_instead_of_add` last summoned
    /// (Gadget Call).
    summon_instead_used: [Option<u32>; 2],
}

impl Duel {
    /// Whether `p` holds a sigil (or other card) with a static like `s`.
    fn ss_holds(&self, p: PlayerId, s: impl Fn(&Static) -> bool) -> bool {
        self.any_static(|owner, _, x| owner == p && s(x))
    }

    /// `p`'s card slots in `zones`, in that order (Monster and Spell & Trap
    /// Zones whether or not they hold a card).
    pub(super) fn ss_own_refs(&self, p: PlayerId, zones: &[Zone]) -> Vec<CardRef> {
        let pl = &self.players[p];
        let mut out = Vec::new();
        for z in zones {
            match z {
                Zone::Hand => out.extend((0..pl.hand.len()).map(|i| CardRef::hand(p, i))),
                Zone::Monster => out.extend((0..MONSTER_ZONES).map(|i| CardRef::monster(p, i))),
                Zone::SpellTrap => out.extend((0..SPELL_TRAP_ZONES).map(|i| CardRef::spell_trap(p, i))),
                Zone::Field => out.push(CardRef::field_zone(p)),
                Zone::Grave => out.extend((0..pl.graveyard.len()).map(|i| CardRef::new(p, Location::Grave, i))),
                Zone::Deck => out.extend((0..pl.deck.len()).map(|i| CardRef::new(p, Location::Deck, i))),
                Zone::Extra => out.extend((0..pl.extra.len()).map(|i| CardRef::extra(p, i))),
                Zone::Banished => out.extend((0..pl.banished.len()).map(|i| CardRef::new(p, Location::Banished, i))),
                Zone::Sigil => out.extend((0..pl.sigils.len()).map(|i| CardRef::sigil(p, i))),
            }
        }
        out
    }

    /// Banish a card just taken from `r` (owned by `owner`) by `me`'s
    /// effect.
    pub(super) fn ss_banish_taken(&mut self, me: PlayerId, r: CardRef, card: CardId, owner: PlayerId, ev: &mut Vec<Event>) {
        self.players[owner].banished.push(card);
        ev.push(Event::Banished { player: r.player, card, by: me });
        self.ioc_banished(owner, card);
    }

    // ------------------------------------------------------------ Tributes

    /// Court Audience: whether `p` can Normal Summon the monster in hand
    /// slot `hand_idx` without Tributing by a `no_tribute_once_for` now
    /// (one that needs Tributes, once per turn).
    pub(super) fn ss_no_tribute_once(&self, p: PlayerId, hand_idx: usize) -> bool {
        if self.sigs.no_tribute_used[p] == Some(self.turn) {
            return false;
        }
        let r = CardRef::hand(p, hand_idx);
        let Some(id) = self.card_at(r) else { return false };
        let Some(card) = self.card(id) else { return false };
        let level = self.level_at(r, id);
        if self.tributes_needed(p, &CardData { level, ..card.clone() }) == 0 {
            return false;
        }
        self.statics().into_iter().any(|(owner, src, s)| match s {
            Static::NoTributeOnceFor { filter } => {
                owner == p && self.matches(&CardFilter { zone: Vec::new(), ..*filter }, p, r, Some(src))
            }
            _ => false,
        })
    }

    /// `p` Normal Summons the monster in hand slot `hand_idx` with
    /// `tributes`: Court Audience's summon is used if it is one.
    pub(super) fn ss_note_normal_summon(&mut self, p: PlayerId, hand_idx: usize, tributes: &[usize]) {
        if tributes.is_empty() && self.ss_no_tribute_once(p, hand_idx) {
            self.sigs.no_tribute_used[p] = Some(self.turn);
        }
    }

    /// Gadget Call: of the cards an `AddToHand` of the effect of `source`
    /// (a card id) is about to add for `me`, the one a
    /// `summon_instead_of_add` of its controller Special Summons instead.
    /// None unless exactly 1 card qualifies, it can be summoned, and the
    /// sigil is unused this turn.
    pub(super) fn ss_summon_instead(&self, source: CardId, cards: &[CardRef]) -> Option<CardRef> {
        let src_card = self.card(source).filter(|c| c.is_monster())?;
        let fits = |f: &CardFilter, id: CardId, name: &str| {
            self.card_matches(f, id) && f.name_has.as_ref().is_none_or(|n| name.to_lowercase().contains(&n.to_lowercase()))
        };
        let mut found = None;
        for (owner, sigil, s) in self.statics() {
            let Static::SummonInsteadOfAdd { source: sf, filter } = s else { continue };
            if self.sigs.summon_instead_used[owner] == Some(self.turn) || !fits(&sf, source, &src_card.name) {
                continue;
            }
            let ours: Vec<CardRef> = cards
                .iter()
                .copied()
                .filter(|&r| r.player == owner && r.loc != Location::Hand && !is_field(r.loc))
                .filter(|&r| self.card_at(r).is_some_and(|id| id != source))
                .filter(|&r| self.matches(&CardFilter { zone: Vec::new(), ..CardFilter::clone(&filter) }, owner, r, Some(sigil)))
                .collect();
            let [r] = ours[..] else { continue };
            let id = self.card_at(r)?;
            if self.players[owner].free_monster_zone().is_some()
                && self.may_summon(owner, id, true)
                && self.can_special_summon_from(id, r.loc)
                && self.may_be_summoned_by(id, source, false)
            {
                found = Some(r);
                break;
            }
        }
        found
    }

    /// Gadget Call: Special Summon the card just taken (from an
    /// `AddToHand` of `ctx`'s effect) in face-up Attack Position instead.
    pub(super) fn ss_summon_instead_of_add(&mut self, taken: (CardRef, CardId, bool, PlayerId), ctx: &mut Ctx, ev: &mut Vec<Event>) {
        let (from, card, proper, owner) = taken;
        let p = from.player;
        self.sigs.summon_instead_used[p] = Some(self.turn);
        let Some(zone) = self.players[p].free_monster_zone() else {
            self.put_in_hand(owner, card, true, ev);
            return;
        };
        let at = self.place_special(p, zone, card, proper, owner, Position::FaceUpAttack, ev);
        self.spawn_summon_window(at);
        self.spawn_trigger(at, card, Trigger::SpecialSummoned, None);
        ctx.summoned.push(at);
        if from.loc == Location::Deck {
            self.shuffle_deck(p);
            ev.push(Event::DeckShuffled { player: p });
        }
    }

    /// Tribute Free: how many fewer Tributes `p`'s monster of Level `level`
    /// needs.
    pub(super) fn ss_fewer_tributes(&self, p: PlayerId, level: u8) -> usize {
        self.statics()
            .into_iter()
            .filter_map(|(owner, _, s)| match s {
                Static::FewerTributes { level_min, by } if owner == p && level >= level_min => Some(by as usize),
                _ => None,
            })
            .sum()
    }

    /// Illusionary Tribute: the Spells/Traps `p` may Tribute for a Tribute
    /// Summon or Set now, as `Action::NormalSummon` tributes.
    pub(super) fn ss_spell_trap_tributes(&self, p: PlayerId) -> Vec<usize> {
        if self.sigs.spell_trap_tributed[p] || !self.ss_holds(p, |s| *s == Static::SpellTrapTributes) {
            return Vec::new();
        }
        let pl = &self.players[p];
        let mut out: Vec<usize> =
            (0..SPELL_TRAP_ZONES).filter(|&z| pl.spell_traps[z].is_some()).map(|z| SPELL_TRAP_TRIBUTE + z).collect();
        if pl.field_zone.is_some() {
            out.push(SPELL_TRAP_TRIBUTE + SPELL_TRAP_ZONES);
        }
        out
    }

    /// Illusionary Tribute: `p` Tributes `refs`; a Spell/Trap among them
    /// uses it up.
    pub(super) fn ss_spell_trap_tributed(&mut self, p: PlayerId, refs: &[CardRef]) {
        if refs.iter().any(|r| matches!(r.loc, Location::SpellTrap | Location::FieldZone)) {
            self.sigs.spell_trap_tributed[p] = true;
        }
    }

    /// Spiritual Retribution: each monster in `me`'s hand the effect's first
    /// choice allows that they could Tribute Summon now, then as many
    /// monsters in their GY as it needs Tributes.
    pub(super) fn ss_banish_tribute_options(&self, eff: &EffectDecl, me: PlayerId, source: CardRef) -> Vec<Vec<CardRef>> {
        let mut out = Vec::new();
        let pl = &self.players[me];
        if pl.normal_summoned_this_turn
            || self.normal_summons_blocked(me)
            || !self.hand_cost_payable(me)
            || pl.free_monster_zone().is_none()
            || self.monster_capped(me, 0)
            || !self.can_tribute()
            || !self.can_banish_from_grave(me)
            || self.tribute_summons_barred(me)
        {
            return out;
        }
        let Some(first) = eff.choose.first() else { return out };
        let grave: Vec<CardRef> = self
            .ss_own_refs(me, &[Zone::Grave])
            .into_iter()
            .filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()))
            .filter(|&r| !self.grave_locked(r, false))
            .collect();
        for m in self.candidates(&first.filter, me, Some(source)) {
            let Some(id) = self.card_at(m) else { continue };
            let Some(card) = self.card(id) else { continue };
            if m.loc != Location::Hand
                || !card.can_normal_summon()
                || self.prohibited(id)
                || !self.may_summon(me, id, false)
                || self.set_only(id)
            {
                continue;
            }
            let level = self.level_at(m, id);
            let n = self.tributes_needed(me, &CardData { level, ..card.clone() });
            if n == 0 {
                continue;
            }
            // Tribute Payment.
            let n = n + self.extra_tributes(me);
            for set in combinations(&grave, n) {
                let mut v = vec![m];
                v.extend(set);
                out.push(v);
                if out.len() >= MAX_OPTIONS {
                    return out;
                }
            }
        }
        out
    }

    // ------------------------------------------------------------- Rituals

    /// Where `p`'s Ritual Summons take material from: the hand and field
    /// (and the GY, banished: Corpse Ritual).
    pub(super) fn ss_ritual_material_zones(&self, p: PlayerId) -> Vec<Zone> {
        let mut out = vec![Zone::Hand, Zone::Monster];
        // Thousand-Hand Rite: for its Extra Deck Ritual Monsters.
        let grave = self.ss_holds(p, |s| *s == Static::RitualGraveMaterial) || self.ss_holds(p, |s| *s == Static::RitualsInExtra);
        if grave && self.can_banish_from_grave(p) {
            out.push(Zone::Grave);
        }
        out
    }

    /// Whether `p`'s Ritual Summon of the Ritual Monster at `ritual` can
    /// use their GY monsters as material (banished): Corpse Ritual, or one
    /// in the Extra Deck (Thousand-Hand Rite).
    pub(super) fn ss_ritual_grave_ok(&self, p: PlayerId, ritual: CardRef) -> bool {
        self.can_banish_from_grave(p)
            && (self.ss_holds(p, |s| *s == Static::RitualGraveMaterial)
                || (ritual.loc == Location::Extra && self.ss_holds(p, |s| *s == Static::RitualsInExtra)))
    }

    /// Unbound Rite: whether `me`'s Ritual Summon from `source` (a Ritual
    /// Spell they activate) Tributes nothing.
    pub(super) fn ss_ritual_free(&self, me: PlayerId, source: CardRef) -> bool {
        let spell = source.loc != Location::Sigil
            && self.card_at(source).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell);
        spell && self.ss_holds(me, |s| *s == Static::RitualSpellsFree)
    }

    /// Thousand-Hand Rite: each holder's Ritual Monsters in their Main Deck
    /// go to their Extra Deck.
    pub(super) fn ss_rituals_to_extra(&mut self) {
        for p in 0..2 {
            if !self.ss_holds(p, |s| *s == Static::RitualsInExtra) {
                continue;
            }
            let deck = std::mem::take(&mut self.players[p].deck);
            let (rituals, rest): (Vec<CardId>, Vec<CardId>) = deck
                .into_iter()
                .partition(|&id| self.card(id).is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Ritual)));
            self.players[p].deck = rest;
            self.players[p].extra.extend(rituals);
        }
    }

    /// The Ritual Monsters a Ritual Summon by `me` from `source` can summon,
    /// as `filter` (its first choice) allows; a Ritual Spell's from the Deck
    /// too (Ritual Archive).
    pub(super) fn ss_ritual_candidates(&self, filter: &CardFilter, me: PlayerId, source: CardRef) -> Vec<CardRef> {
        let spell = source.loc != Location::Sigil
            && self.card_at(source).and_then(|id| self.card(id)).is_some_and(|c| c.kind == CardKind::Spell);
        // Unbound Rite: any Ritual Monster in the hand, Deck or Extra Deck.
        if self.ss_ritual_free(me, source) {
            let any = CardFilter {
                zone: vec![Zone::Hand, Zone::Deck, Zone::Extra],
                controller: Controller::You,
                kind: Some(CardKind::Monster),
                subtype: Some(Subtype::Ritual),
                ..Default::default()
            };
            return self.candidates(&any, me, Some(source));
        }
        let mut out = self.candidates(filter, me, Some(source));
        if spell
            && filter.zone.contains(&Zone::Hand)
            && !filter.zone.contains(&Zone::Deck)
            && self.ss_holds(me, |s| *s == Static::RitualFromDeck)
        {
            let deck = CardFilter { zone: vec![Zone::Deck], ..filter.clone() };
            out.extend(self.candidates(&deck, me, Some(source)));
        }
        // Thousand-Hand Rite: from the Extra Deck too.
        if spell
            && filter.zone.contains(&Zone::Hand)
            && !filter.zone.contains(&Zone::Extra)
            && self.ss_holds(me, |s| *s == Static::RitualsInExtra)
        {
            let extra = CardFilter { zone: vec![Zone::Extra], ..filter.clone() };
            out.extend(self.candidates(&extra, me, Some(source)));
        }
        out
    }

    // ------------------------------------------------------------- names

    /// The name the monster at `r` has (or is also treated as) until the end
    /// of this turn, and whether it replaces its own (Tainted Goddess
    /// Blessing, Mimicry).
    pub(super) fn ss_name(&self, r: CardRef) -> Option<(CardId, bool)> {
        // Scapegoat Pasture, Perfect Adaptation: the name it copied.
        if let Some(c) = self.sigf_copied(r) {
            return Some((c.name, true));
        }
        let id = self.card_at(r)?;
        self.sigs
            .names
            .iter()
            .rev()
            .find(|(at, card, _, turn, _)| *at == r && *card == id && *turn == self.turn)
            .map(|&(_, _, name, _, replaces)| (name, replaces))
    }

    /// Mimicry: the original ATK/DEF of the monster at `r` until the end of
    /// this turn.
    pub(super) fn ss_base_stats(&self, r: CardRef) -> Option<(i32, i32)> {
        if let Some(c) = self.sigf_copied(r) {
            return Some((c.atk, c.def));
        }
        let id = self.card_at(r)?;
        self.sigs
            .base_stats
            .iter()
            .rev()
            .find(|(at, card, _, _, turn)| *at == r && *card == id && *turn == self.turn)
            .map(|&(_, _, atk, def, _)| (atk, def))
    }

    /// The parts of a filter these sigils added (see `CardFilter`), and
    /// Mimicry's name, which replaces the monster's own.
    pub(super) fn ss_matches(&self, f: &CardFilter, r: CardRef) -> bool {
        if let Some(n) = f.named_materials {
            let Some(id) = self.card_at(r) else { return false };
            let named = self
                .effect(id, Trigger::Fusion)
                .is_some_and(|e| e.materials.len() == n && e.materials.iter().all(|m| !m.ids.is_empty()));
            if !named {
                return false;
            }
        }
        if !f.ids.is_empty()
            && r.loc == Location::Monster
            && let Some((name, true)) = self.ss_name(r)
            && !f.ids.contains(&name)
        {
            return false;
        }
        true
    }

    // ------------------------------------------------------------ operations

    pub(super) fn ss_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::BanishTributeSummon => {
                let refs: Vec<CardRef> = ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).collect();
                let Some((&m, tributes)) = refs.split_first() else { return OpFlow::Next(0) };
                let Some(card) = self.card_at(m).filter(|_| m.loc == Location::Hand && m.player == me) else {
                    return OpFlow::Next(0);
                };
                let mut banished = Vec::new();
                for (r, id, _, owner) in self.take_all(tributes, ev) {
                    self.ss_banish_taken(me, r, id, owner, ev);
                    banished.push(id);
                }
                if self.players[me].free_monster_zone().is_none() || self.card_at(m) != Some(card) {
                    return OpFlow::Next(0);
                }
                let zone = self.summon(me, m.idx, &[], Position::FaceUpAttack, true, ev);
                let r = CardRef::monster(me, zone);
                if let Some(f) = self.field_card_mut(r) {
                    f.tributes = banished.len() as u32;
                    f.materials = banished;
                }
                self.spawn_summoning(r, card, SummonKind::Normal);
                OpFlow::Next(1)
            }
            Operation::TreatAsMaterials { of, .. } => {
                let Some(fusion) = self.select(of, ctx).first().and_then(|&r| self.card_at(r)) else {
                    return OpFlow::Next(0);
                };
                ev.push(Event::Revealed { player: me, card: fusion });
                let names: Vec<CardId> = self
                    .effect(fusion, Trigger::Fusion)
                    .map(|e| e.materials.iter().filter_map(|m| m.ids.first().copied()).collect())
                    .unwrap_or_default();
                let turn = self.turn;
                let mut done = 0;
                for (r, name) in picked.into_iter().zip(names) {
                    let Some(f) = self.field_card(r).filter(|f| r.loc == Location::Monster && f.position.is_face_up()) else {
                        continue;
                    };
                    let card = f.card;
                    self.sigs.names.push((r, card, name, turn, false));
                    done += 1;
                }
                OpFlow::Next(done)
            }
            Operation::CopyNameAndStats { of, level, race, attribute, forever, .. }
                if *level || *race || *attribute || *forever =>
            {
                let Some(src) = self.select(of, ctx).first().copied() else { return OpFlow::Next(0) };
                let Some(from) = self.card_at(src) else { return OpFlow::Next(0) };
                let Some(c) = self.card(from) else { return OpFlow::Next(0) };
                // Its original ATK/DEF where it is (on the field: as effects
                // set them).
                let (atk, def) = if src.loc == Location::Monster {
                    (self.base_atk(src).max(0), self.base_def(src).max(0))
                } else {
                    (c.atk.max(0), c.def.max(0))
                };
                let name = self.treated_as(src).filter(|_| src.loc == Location::Monster).unwrap_or(from);
                let copied = crate::state::Copied {
                    name,
                    atk,
                    def,
                    level: level.then(|| self.level_of(src)),
                    race: if *race { self.race_of(src) } else { None },
                    attribute: if *attribute { self.attribute_of(src) } else { None },
                    until: (!forever).then_some(self.turn),
                };
                let mut done = 0;
                for r in picked {
                    let Some(f) = self.field_card_mut(r).filter(|f| r.loc == Location::Monster && f.position.is_face_up()) else {
                        continue;
                    };
                    f.copied = Some(copied.clone());
                    done += 1;
                }
                OpFlow::Next(done)
            }
            Operation::CopyNameAndStats { of, .. } => {
                let Some(from) = self.select(of, ctx).first().and_then(|&r| self.card_at(r)) else {
                    return OpFlow::Next(0);
                };
                let Some(c) = self.card(from) else { return OpFlow::Next(0) };
                let (atk, def) = (c.atk.max(0), c.def.max(0));
                let turn = self.turn;
                let mut done = 0;
                for r in picked {
                    let Some(f) = self.field_card(r).filter(|f| r.loc == Location::Monster && f.position.is_face_up()) else {
                        continue;
                    };
                    let card = f.card;
                    self.sigs.names.push((r, card, from, turn, true));
                    self.sigs.base_stats.push((r, card, atk, def, turn));
                    done += 1;
                }
                OpFlow::Next(done)
            }
            _ => OpFlow::Skip,
        }
    }
}
