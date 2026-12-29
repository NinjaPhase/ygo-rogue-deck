//! Dragonriders (Spirit Mode, `docs/spirit/sigils/12_dragons.md`): focus
//! monsters equipped to Dragon monsters, which gain their effects (rules
//! `dragonriders-...`, CARD_INTERPRETATIONS.md section 14; `ridden.rs`).

use super::ctx::Ctx;
use super::sigils::News;
use super::types::Picking;
use super::*;
use crate::script::op::{event, players_rule, summon_rule};

/// "Gaia The Fierce Knight" and "Curse of Dragon".
const GAIA: CardId = 6368038;
const HIS_DRAGON: CardId = 28279543;

impl Duel {
    /// "Gaia The Fierce Knight" rides "Curse of Dragon" whatever their Levels:
    /// a secret, that no text in the game tells (rule `gaia-rides-his-dragon`).
    fn old_friends(&self, dragon: CardRef, rider: CardRef) -> bool {
        self.holds(dragon, HIS_DRAGON) && self.holds(rider, GAIA) && self.riders_of(dragon).is_empty()
    }

    /// The Rank of `p`'s Dragonriders: 0 while it isn't active.
    fn rider_rank(&self, p: PlayerId) -> u32 {
        (0..self.players[p].sigils.len()).map(|i| CardRef::sigil(p, i)).find(|&r| self.sigil_card(r).is_some_and(|s| s.id == "dragonriders")).map_or(0, |r| self.rank_at(r))
    }

    /// Whether the card at `r` is `card`, whoever rides it.
    pub(super) fn holds(&self, r: CardRef, card: CardId) -> bool {
        self.card_at(r).is_some_and(|c| crate::ridden::same(c, card))
    }

    /// The focus monsters that ride the monster at `r`.
    pub(super) fn riders_of(&self, r: CardRef) -> Vec<CardRef> {
        if r.loc != Location::Monster {
            return Vec::new();
        }
        self.equips_of(r).into_iter().map(|(_, at)| at).filter(|&at| self.field_card(at).is_some_and(|f| f.rider)).collect()
    }

    fn mounts(&self, p: PlayerId) -> Vec<CardRef> {
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up()) && self.is_dragon(r)).collect()
    }

    /// The Levels fit: the Dragon's is equal to, or up to 2 higher than, the
    /// riders' together. With Stirrups, a single rider's may be 1 higher. One
    /// that rides any Dragon (`None`: Born to Ride) counts for nothing.
    fn levels_fit(&self, p: PlayerId, dragon: CardRef, riders: &[Option<i32>], stirrups: bool) -> bool {
        let most = if self.has_players_rule(p, players_rule::TWO_RIDERS) { 2 } else { 1 };
        let counted: Vec<i32> = riders.iter().copied().flatten().collect();
        let (level, total) = (i32::from(self.level_of(dragon)), counted.iter().sum::<i32>());
        if riders.is_empty() || riders.len() > most {
            return false;
        }
        counted.is_empty()
            || counted.iter().all(|&l| l > 0)
                && ((total..=total + 2).contains(&level) || stirrups && riders.len() == 1 && total == level + 1 && self.has_players_rule(p, players_rule::RIDER_LEVEL_ABOVE))
    }

    /// The Level the rider at `r` counts for: none if it can ride any Dragon
    /// (Born to Ride: a Level 5 or higher Warrior).
    fn riding_level(&self, r: CardRef, p: PlayerId) -> Option<i32> {
        let level = i32::from(self.level_of(r));
        let free = level >= 5 && self.has_players_rule(p, players_rule::WARRIORS_RIDE_ANY) && self.races_of(r).iter().any(|t| t.eq_ignore_ascii_case("warrior"));
        (!free).then_some(level)
    }

    fn levels_riding(&self, dragon: CardRef, p: PlayerId) -> Vec<Option<i32>> {
        self.riders_of(dragon).into_iter().map(|r| self.riding_level(r, p)).collect()
    }

    /// `riders` can all be equipped to the Dragon at `dragon` now.
    fn riders_fit(&self, p: PlayerId, dragon: CardRef, riders: &[CardRef]) -> bool {
        let mut levels = self.levels_riding(dragon, p);
        levels.extend(riders.iter().map(|&r| self.riding_level(r, p)));
        let tributes = self.riding_tributes(p, riders);
        !riders.is_empty() && riders.len() <= self.players[p].free_spell_trap_zones() && (tributes == 0 || tributes <= self.tributes_to_ride(p, dragon, riders).len()) && (self.levels_fit(p, dragon, &levels, true) || matches!(riders, [r] if self.old_friends(dragon, *r)))
    }

    /// The focus monsters `p`'s Dragonriders can equip.
    fn rider_sources(&self, p: PlayerId) -> Vec<CardRef> {
        let mut out: Vec<CardRef> = (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.field_card(r).is_some_and(|m| m.position.is_face_up())).collect();
        if self.rider_rank(p) >= 2 {
            out.extend((0..self.players[p].hand.len()).map(|i| CardRef::hand(p, i)));
        }
        let no_dragons = self.has_players_rule(p, players_rule::DRAGONS_NEVER_RIDE);
        out.retain(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster() && !c.is_token()) && self.is_focus(r, p) && !(no_dragons && self.is_dragon(r)));
        out
    }

    /// The riders that can be chosen next for the Dragon at `dragon`, after
    /// `picked`: each leaves a way to finish.
    fn next_riders(&self, p: PlayerId, dragon: CardRef, picked: &[CardRef]) -> Vec<CardRef> {
        let all: Vec<CardRef> = self.rider_sources(p).into_iter().filter(|r| *r != dragon && !picked.contains(r)).collect();
        let with = |more: &[CardRef]| self.riders_fit(p, dragon, &[picked, more].concat());
        all.iter().copied().filter(|&a| with(&[a]) || all.iter().any(|&b| b != a && with(&[a, b]))).collect()
    }

    fn mounts_to_ride(&self, p: PlayerId) -> Vec<CardRef> {
        self.mounts(p).into_iter().filter(|&d| !self.next_riders(p, d, &[]).is_empty()).collect()
    }

    /// The Dragons the monster at `r` can ride by `p`'s Dragonriders, whether
    /// or not it was used this turn (for the monster's own menu).
    pub fn mounts_for(&self, p: PlayerId, r: CardRef) -> Vec<CardRef> {
        if self.rider_rank(p) == 0 {
            return Vec::new();
        }
        self.mounts(p).into_iter().filter(|&d| self.next_riders(p, d, &[]).contains(&r)).collect()
    }

    pub(super) fn can_mount(&self, p: PlayerId) -> bool {
        !self.mounts_to_ride(p).is_empty()
    }

    /// `mount_rider()`: the user picks a Dragon, then who rides it. `false`:
    /// it waits for a pick.
    pub(super) fn mount_rider(&mut self, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let me = ctx.me;
        let Some((&dragon, riders)) = ctx.picked.split_first() else {
            let options = self.mounts_to_ride(me);
            if options.is_empty() {
                return true;
            }
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, "Choose the Dragon monster to equip".into(), options, 1, 1) });
            return false;
        };
        let fits = self.riders_fit(me, dragon, riders);
        let more = self.next_riders(me, dragon, riders);
        if !ctx.pick_done && !more.is_empty() {
            let (min, prompt) = if fits { (0, "Choose another focus monster to equip, or Done") } else { (1, "Choose the focus monster to equip to it") };
            self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, prompt.into(), more, min, 1) });
            return false;
        }
        if fits {
            let tributes = self.riding_tributes(me, riders);
            if ctx.aside.len() < tributes {
                let options = self.tributes_to_ride(me, dragon, riders);
                let what = if tributes == 1 { "1 monster".to_string() } else { format!("{tributes} monsters") };
                self.picking = Some(Picking { aside: true, ..Picking::new(me, ctx.card, format!("Choose {what} to Tribute, to equip from your hand"), options, tributes, tributes) });
                return false;
            }
            let riders: Vec<Tracked> = riders.iter().filter_map(|&r| self.tracked(r)).collect();
            let tributed = std::mem::take(&mut ctx.aside);
            if !tributed.is_empty() {
                self.tribute_cards(&tributed, ev);
            }
            for t in riders {
                if let Some(r) = self.find(t).filter(|_| self.field_card(dragon).is_some()) {
                    self.mount(r, dragon, me, ev);
                }
            }
        }
        true
    }

    /// The focus monster at `r` becomes an Equip Card on the Dragon at `to`.
    fn mount(&mut self, r: CardRef, to: CardRef, me: PlayerId, ev: &mut Vec<Event>) {
        let half = self.original_atk_of(r) / 2;
        let gemini = self.field_card(r).is_some_and(|m| m.gemini);
        let (owner, was_monster) = (self.owner_of(r), r.loc == Location::Monster);
        let warrior = self.races_of(r).iter().any(|t| t.eq_ignore_ascii_case("warrior"));
        let gaia = self.holds(r, GAIA) && self.holds(to, HIS_DRAGON);
        let Some((moved, proper)) = self.take(r, ev) else { return };
        let card = moved.id;
        if was_monster {
            self.not_to_grave(card);
            if let Some(i) = self.leaving_monsters.iter().position(|&(c, _)| c == card) {
                self.leaving_monsters.remove(i);
            }
        }
        let Some(zone) = self.players[me].free_spell_trap_zone() else {
            self.put_in_grave(owner, moved, proper);
            ev.push(Event::SentToGrave { player: owner, card });
            return;
        };
        let at = CardRef::spell_trap(me, zone);
        let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
        f.owner = (owner != me).then_some(owner);
        f.equipped_to = self.tracked(to);
        f.script_equip = [half, 0];
        // Raised by Graverise: it hasn't left the field.
        if let Some(i) = self.lasting.banish_leaving.iter().position(|&u| u == moved.uid) {
            self.lasting.banish_leaving.remove(i);
            f.banish_leaving = true;
        }
        (f.rider, f.gemini, f.proper) = (true, gemini, proper);
        self.players[me].spell_traps[zone] = Some(f);
        if warrior {
            self.deed(me, "warrior_rode_dragon");
        }
        if gaia {
            self.deed(me, "gaia_rode_curse");
        }
        self.sync_riders();
        ev.push(Event::Equip { player: me, card, to });
        if let Some(m) = self.card_at(to) {
            self.spawn_trigger(to, m, Trigger::Equipped, Some(at));
            self.happenings.push(Happening::Equipped { at: to, card: m });
        }
        self.equip_news(me, card, false);
    }

    // ---- Gaia the Dragon Champion's passive: Warriors only ride ----

    /// `p` can't Summon the monster `card`: a Warrior, which only rides
    /// Dragons (`warriors_only_ride()`), but for Dragonriders' Rank III.
    pub(super) fn only_rides(&self, p: PlayerId, card: CardId) -> bool {
        !self.players[p].sigils.is_empty()
            && self.card(card).is_some_and(|c| c.is_monster() && c.race.as_deref().is_some_and(|t| t.eq_ignore_ascii_case("warrior")))
            && self.has_players_rule(p, players_rule::WARRIORS_ONLY_RIDE)
    }

    /// The Tributes it takes to equip `riders`: 1 for each Level 5 or higher
    /// Warrior from the hand.
    fn riding_tributes(&self, p: PlayerId, riders: &[CardRef]) -> usize {
        riders.iter().filter(|&&r| r.loc == Location::Hand && self.level_of(r) >= 5 && self.card_at(r).is_some_and(|id| self.only_rides(p, id))).count()
    }

    /// What can be Tributed for `riders` of the Dragon at `dragon`.
    fn tributes_to_ride(&self, p: PlayerId, dragon: CardRef, riders: &[CardRef]) -> Vec<CardRef> {
        if self.no_tributes() {
            return Vec::new();
        }
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|r| self.field_card(*r).is_some() && *r != dragon && !riders.contains(r) && self.can_be_tributed(*r)).collect()
    }

    /// The Dragons a Warrior of `p`'s can ride instead of being Ritual or
    /// Fusion Summoned, once the cards at `gone` have left: any Level, with a
    /// seat free (rule `ritual-and-fusion-riders`).
    pub(super) fn seats(&self, p: PlayerId, gone: &[CardRef]) -> Vec<CardRef> {
        if self.players[p].free_spell_trap_zone().is_none() || self.rider_rank(p) == 0 {
            return Vec::new();
        }
        let most = if self.has_players_rule(p, players_rule::TWO_RIDERS) { 2 } else { 1 };
        self.mounts(p).into_iter().filter(|&d| !gone.contains(&d) && self.riders_of(d).len() < most).collect()
    }

    /// `p`'s field takes the monster `card`, Ritual or Fusion Summoned, once
    /// the cards at `gone` have left it: a zone for it, or a Dragon to ride.
    pub(super) fn takes(&self, p: PlayerId, card: CardId, gone: &[CardRef]) -> bool {
        if self.only_rides(p, card) {
            return !self.seats(p, gone).is_empty();
        }
        self.has_room(p, gone.iter().filter(|r| r.loc == Location::Monster && r.player == p).count()) && !self.cannot_place(p, card, true, gone)
    }

    /// `card` is about to be Ritual or Fusion Summoned with the cards at
    /// `gone`: if it rides a Dragon instead, the user picks which (kept for
    /// `fuse` and `ritual_out`). `false`: it waits for the pick.
    pub(super) fn take_seat(&mut self, card: CardId, gone: &[CardRef], ctx: &mut Ctx) -> bool {
        self.lasting.sigils.seat = None;
        if !self.only_rides(ctx.me, card) {
            return true;
        }
        let options = self.seats(ctx.me, gone);
        let picked = ctx.aside.first().copied().filter(|r| options.contains(r));
        if picked.is_none() && options.len() > 1 {
            self.picking = Some(Picking { good: true, aside: true, ..Picking::new(ctx.me, ctx.card, "Choose the Dragon monster to equip it to".into(), options, 1, 1) });
            return false;
        }
        ctx.aside.clear();
        self.lasting.sigils.seat = picked.or(options.first().copied());
        true
    }

    /// The Ritual or Fusion Monster at `r` rides the Dragon at `dragon`. It
    /// counts as Summoned properly, for Rank III.
    pub(super) fn ride_instead(&mut self, r: CardRef, dragon: CardRef, me: PlayerId, ev: &mut Vec<Event>) {
        let before = self.riders_of(dragon);
        self.mount(r, dragon, me, ev);
        if let Some(at) = self.riders_of(dragon).into_iter().find(|at| !before.contains(at))
            && let Some(f) = self.field_card_mut(at)
        {
            f.proper = true;
        }
    }

    // ---- Reins ----

    /// The other Dragons the rider at `r` could be equipped to.
    fn other_mounts(&self, r: CardRef, p: PlayerId) -> Vec<CardRef> {
        if r.loc != Location::SpellTrap || r.player != p || !self.field_card(r).is_some_and(|f| f.rider) {
            return Vec::new();
        }
        let Some(host) = self.equipped_monster(r).filter(|h| h.player == p) else { return Vec::new() };
        // Reins' own text has the Levels, whoever rides.
        let own = Some(i32::from(self.level_of(r)));
        let fits = |&d: &CardRef| {
            let mut levels = self.levels_riding(d, p);
            levels.push(own);
            d != host && (self.levels_fit(p, d, &levels, false) || self.old_friends(d, r))
        };
        self.mounts(p).into_iter().filter(fits).collect()
    }

    pub(super) fn can_change_mount(&self, r: CardRef, p: PlayerId) -> bool {
        !self.other_mounts(r, p).is_empty()
    }

    /// `change_mount(card)`: the user picks the Dragon that rider goes to.
    /// `false`: it waits for the pick.
    pub(super) fn change_mount(&mut self, r: CardRef, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let options = self.other_mounts(r, ctx.me);
        if options.is_empty() {
            return true;
        }
        let Some(to) = ctx.picked.first().copied().filter(|t| options.contains(t)) else {
            self.picking = Some(Picking { good: true, ..Picking::new(ctx.me, ctx.card, "Choose the Dragon monster to equip it to".into(), options, 1, 1) });
            return false;
        };
        self.regear(r, to, ev);
        self.sync_riders();
        true
    }

    // ---- The effects gained ----

    /// Every monster is the card its riders make it: after one came or went.
    pub(super) fn sync_riders(&mut self) {
        for r in (0..2).flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z))) {
            let Some(m) = self.field_card(r) else { continue };
            let up = m.position.is_face_up();
            let now: Vec<(crate::pile::Uid, CardId, bool)> =
                if up { self.riders_of(r).into_iter().filter_map(|at| self.field_card(at)).map(|f| (f.uid, f.card, f.gemini || !self.is_gemini(f.card))).collect() } else { Vec::new() };
            if m.riders.is_empty() && now.is_empty() {
                continue;
            }
            // Those that stay keep their places.
            let mut list: Vec<_> = m.riders.iter().copied().filter(|x| now.contains(x)).collect();
            list.extend(now.into_iter().filter(|x| !m.riders.contains(x)));
            if list == m.riders {
                continue;
            }
            let base = crate::ridden::plain(m.card);
            let own = self.card(base).map_or(0, |c| c.effects.len());
            let spans = |list: &[(crate::pile::Uid, CardId, bool)]| {
                let mut at = own;
                let mut out = Vec::new();
                for &(uid, card, gives) in list {
                    let n = if gives { crate::ridden::gained(&self.db, card).len() } else { 0 };
                    out.push((uid, at..at + n));
                    at += n;
                }
                out
            };
            let (before, after) = (spans(&m.riders), spans(&list));
            // What was used of each effect goes with it.
            let place = |k: u16| -> Option<u16> {
                let i = usize::from(k);
                if i < own || i >= 0x100 {
                    return Some(k);
                }
                let (uid, was) = before.iter().find(|(_, s)| s.contains(&i))?;
                let (_, is) = after.iter().find(|(u, _)| u == uid)?;
                Some((is.start + i - was.start) as u16)
            };
            let used_turn = m.used_turn.iter().filter_map(|&(k, t)| Some((place(k)?, t))).collect();
            let used_once = m.used_once.iter().filter_map(|&k| place(k)).collect();
            let riders: Vec<CardId> = list.iter().filter(|x| x.2).map(|x| x.1).collect();
            let card = crate::ridden::compose(&self.db, base, &riders);
            if let Some(m) = self.field_card_mut(r) {
                (m.card, m.riders, m.used_turn, m.used_once) = (card, list, used_turn, used_once);
            }
        }
    }

    // ---- Rank III ----

    /// The rider at `r` can be Special Summoned by its player now.
    fn can_dismount(&self, r: CardRef) -> bool {
        let p = r.player;
        let Some(f) = self.field_card(r) else { return false };
        let Some(c) = self.card(f.card) else { return false };
        let rule = |k| self.summon_rule(f.card, k).is_some();
        self.players[p].free_monster_zone().is_some()
            && !self.special_locked(p, 0)
            && !self.summon_barred(p, f.card)
            && !self.cannot_place(p, f.card, true, &[])
            && !(self.prohibitions() && self.prohibited_at(r))
            && !rule(summon_rule::NO_SPECIAL_SUMMON)
            && !rule(summon_rule::NO_REVIVAL)
            && !rule(summon_rule::OWN_PROCEDURE_ONLY)
            && !rule(summon_rule::FUSION_SUMMON_ONLY)
            && (f.proper || !c.needs_proper() && !self.special_only(f.card))
    }

    /// The Dragon the rider at `r` was on has just been destroyed: its player
    /// is asked about it, and until then it stays where it is. `false`: it
    /// goes to the GY.
    pub(super) fn dismounts(&mut self, r: CardRef) -> bool {
        if !self.lasting.sigils.mount_destroyed || !self.field_card(r).is_some_and(|f| f.rider) || self.rider_rank(r.player) < 3 || !self.can_dismount(r) {
            return false;
        }
        let Some((card, is)) = self.card_at(r).zip(self.tracked(r)) else { return false };
        let found = self.sigils_answering(event::RIDER_DISMOUNTED, r.player, 0, Some(r), News::default());
        if found.is_empty() {
            return false;
        }
        if let Some(f) = self.field_card_mut(r) {
            f.equipped_to = None;
            f.rider = false;
            f.script_equip = [0; 2];
        }
        self.equip_news(r.player, card, true);
        self.lasting.sigils.held.push(is);
        self.sigils_trigger(found);
        true
    }
}
