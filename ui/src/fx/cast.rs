//! Activations, negations and the chain, as they are shown (the mockup's
//! Stand up, Snap, Bolt, Reticle, Wave, Stamp and Chained cards, see
//! `docs/design/ui-themes/card-fx.html`; drawn by `scene::clash::cast`).
//! Moments are in ms of each one's own motion.

use super::*;

/// What is being activated: each has its colour and its way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastKind {
    Spell,
    Trap,
    /// A monster's effect.
    Monster,
    /// A Field Spell: the field changes as it resolves ([`FieldTurn`]).
    Field,
}

/// A card (or its effect) being activated.
#[derive(Debug, Clone, PartialEq)]
pub struct Cast {
    pub kind: CastKind,
    pub card: CardId,
    /// Its zone, its slot in the hand, or its GY.
    pub at: CardRef,
    pub defense: bool,
    /// It lay Set: it turns over as it rises.
    pub was_set: bool,
    /// How many cards its player's hand held (for one shown from there).
    pub hand: usize,
    /// What it targets, where that can be pointed at.
    pub targets: Vec<(CardRef, CardId)>,
    /// Its chain link, from 1. 0: it starts none, its effect only applies.
    pub link: usize,
    /// The hand slot it leaves, and how many copies of it came earlier in
    /// that hand. `None`: it was there already.
    pub from: Option<(usize, usize)>,
    /// Discarded from the hand for its own effect (Kuriboh): it stays up,
    /// and goes to its pile from there.
    pub spent: bool,
}

/// Where a card is shown: any card of a pile is its top one.
pub(super) fn seen(r: CardRef) -> CardRef {
    match r.loc {
        Location::Grave | Location::Banished => CardRef::new(r.player, r.loc, 0),
        _ => r,
    }
}

/// Whether the last of `events`, a card's effect applying, goes on from
/// before: only damage since then (Skull Invitation, for each card sent to
/// the GY).
pub(super) fn goes_on(events: &[Event]) -> bool {
    let Some((Event::Applies { card, at, .. }, before)) = events.split_last() else { return false };
    before
        .iter()
        .rev()
        .take_while(|e| matches!(e, Event::Applies { .. } | Event::LpChanged { burn: true, .. }))
        .any(|e| matches!(e, Event::Applies { card: c, at: a, .. } if c == card && a == at))
}

impl Cast {
    /// A monster's bolt leaves it, and hits.
    pub const FLIES: f32 = 460.0;
    pub const BOLT: f32 = 640.0;
    /// With no target, it bursts out over the whole field instead.
    pub const BURST: f32 = 440.0;
    /// The opponent's is held here, to be read.
    const READ: f32 = 330.0;

    /// When the reticles close on its targets.
    pub fn lock(&self) -> f32 {
        if self.kind == CastKind::Monster { Self::BOLT } else { 740.0 }
    }

    /// Whether it ends dropped into its zone, as a Summon does (not back
    /// into the hand or a pile).
    pub fn drops(&self) -> bool {
        matches!(self.at.loc, Location::Monster | Location::SpellTrap | Location::FieldZone)
    }

    /// From when to when it goes back down.
    pub fn settles(&self) -> (f32, f32) {
        match (self.kind, self.targets.is_empty()) {
            (_, true) if self.spent => (560.0, 700.0),
            (_, false) if self.spent => (self.lock() + 80.0, self.lock() + 220.0),
            _ if !self.drops() => (600.0, 800.0),
            (_, false) => (self.lock() + 200.0, self.lock() + 310.0),
            (CastKind::Trap, _) => (560.0, 670.0),
            (CastKind::Monster, _) => (640.0, 750.0),
            (CastKind::Spell | CastKind::Field, _) => (620.0, 730.0),
        }
    }

    fn end(&self) -> f32 {
        // The dust settles, or the pulses run on a little.
        self.settles().1 + if self.spent { 0.0 } else if self.drops() { 380.0 } else { 180.0 }
    }

    fn pause(&self) -> f32 {
        if self.at.player == HUMAN { 0.0 } else { THEIRS }
    }

    pub fn motion(&self, ms: f32) -> f32 {
        if ms < Self::READ { ms } else { (ms - self.pause()).max(Self::READ) }
    }

    fn seen(&self, t: f32) -> f32 {
        if t > Self::READ { t + self.pause() } else { t }
    }

    pub fn dur(&self) -> Duration {
        Duration::from_secs_f32(self.seen(self.end()) / 1000.0)
    }

    pub(super) fn jolts(&self) -> [(f32, f32); 2] {
        let shown = match self.kind {
            CastKind::Spell | CastKind::Field => (210.0, 3.0),
            CastKind::Trap => (150.0, 8.0),
            CastKind::Monster if self.targets.is_empty() => (Self::BURST, 6.0),
            CastKind::Monster => (Self::BOLT, 5.0),
        };
        [shown, (self.settles().1, if self.drops() { 5.0 } else { 0.0 })]
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        // Each link higher than the one before.
        let up = 1.0 + 0.08 * (self.link.clamp(1, 7) - 1) as f32;
        let mut out = match self.kind {
            CastKind::Spell | CastKind::Field => vec![(0.0, Sfx::Activate, 1.0, up)],
            CastKind::Trap => vec![(0.0, Sfx::Flip2, 0.9, 1.0), (120.0, Sfx::Activate, 1.0, 1.12 * up)],
            CastKind::Monster => vec![(0.0, Sfx::Activate, 1.0, up)],
        };
        if self.kind == CastKind::Monster && self.targets.is_empty() {
            out.push((self.seen(Self::BURST - 10.0), Sfx::PackBoom, 0.45, 1.5));
        }
        if !self.targets.is_empty() {
            if self.kind == CastKind::Monster {
                out.push((self.seen(Self::FLIES), Sfx::Whoosh, 0.8, 1.2));
            }
            out.push((self.seen(self.lock() - 20.0), Sfx::Target, 1.0, 1.0));
        }
        if self.drops() {
            out.push((self.seen(self.settles().1 - 30.0), Sfx::Summon, 0.9, 1.0));
        }
        if self.link > 1 {
            out.push((self.seen(self.settles().0), Sfx::Chain, 0.9, 1.0));
        }
        out
    }
}

/// A Field Spell's activation resolved: the field changes behind a wave.
/// Negated (or gone) instead: the old field only goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldTurn {
    pub player: PlayerId,
    /// `None`: no new field.
    pub card: Option<CardId>,
}

impl FieldTurn {
    /// When the wave starts, and is past the farthest corner.
    pub const RUNS: (f32, f32) = (80.0, 1080.0);

    pub(super) fn dur(&self, over: bool) -> Duration {
        Duration::from_millis(match self.card {
            Some(_) => 1200,
            None if over => 320,
            None => 0,
        })
    }
}

/// A card, effect or Summon negated: stamped, then (if it leaves the field
/// for it) broken, its lights running to its pile.
#[derive(Debug, Clone, PartialEq)]
pub struct Stamp {
    pub card: CardId,
    pub at: CardRef,
    pub defense: bool,
    /// The zone of what negated it.
    pub by: Option<CardRef>,
    /// The sigil or curse that did: its medal clamps it, a little later.
    pub sigil: Option<Medal>,
    /// Its chain link (0: none).
    pub link: usize,
    /// It breaks. `None`: it stays where it is.
    pub wreck: Option<Wreck>,
}

impl Stamp {
    const HIT: f32 = 420.0;
    const BREAK: f32 = 900.0;

    /// How much later a medal is.
    pub fn late(&self) -> f32 {
        if self.sigil.is_some() { 140.0 } else { 0.0 }
    }

    /// Solemn Relic judges it, which takes longer.
    pub fn verdict(&self) -> bool {
        self.sigil.as_ref().is_some_and(|m| m.is(Own::Verdict))
    }

    pub fn hit(&self) -> f32 {
        if self.verdict() {
            return 820.0;
        }
        Self::HIT + self.late()
    }

    pub fn breaks(&self) -> f32 {
        if self.verdict() {
            return 1350.0;
        }
        Self::BREAK + self.late() + if self.sigil.is_some() { 20.0 } else { 0.0 }
    }

    pub fn dur(&self) -> Duration {
        if self.verdict() {
            return Duration::from_millis(2500);
        }
        Duration::from_millis(if self.wreck.is_some() { 1680 } else { 1220 } + self.late() as u64 + if self.sigil.is_some() { 30 } else { 0 })
    }

    pub(super) fn jolts(&self) -> [(f32, f32); 2] {
        [(self.hit(), if self.verdict() { 13.0 } else { 10.0 }), (self.breaks(), if self.wreck.is_some() { 7.0 } else { 0.0 })]
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        if self.verdict() {
            // (The clap's hit is half a second in.)
            let mut out = vec![(0.0, Sfx::PopIn, 0.7, 1.0), (300.0, Sfx::ThunderClap, 0.7, 0.95), (350.0, Sfx::PackRise, 0.6, 0.9), (self.hit(), Sfx::PackBoom, 1.0, 0.7), (1900.0, Sfx::RemoveCounter, 0.8, 0.7)];
            if self.wreck.is_some() {
                out.push((self.breaks(), Sfx::PackBoom, 0.4, 1.2));
            }
            return out;
        }
        let mut out = vec![(if self.sigil.is_some() { 240.0 } else { 0.0 }, Sfx::Whoosh, 0.6, 1.0), (self.hit() - 10.0, Sfx::PackBoom, 0.7, 1.3), (self.hit() + 10.0, Sfx::PackClank, 1.0, 1.0)];
        if self.wreck.is_some() {
            out.push((self.breaks(), Sfx::Destroyed, 1.0, 1.0));
        }
        out
    }
}

/// A chain link waiting to resolve.
#[derive(Debug, Clone, PartialEq)]
pub struct Linked {
    pub n: usize,
    pub player: PlayerId,
    pub card: CardId,
    /// `None`: nowhere on the field (a sigil).
    pub at: Option<CardRef>,
    pub targets: Vec<(CardRef, CardId)>,
}

/// One of the chain's links as it is drawn now.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkView {
    pub n: usize,
    pub at: CardRef,
    pub targets: Vec<(CardRef, CardId)>,
    /// Whether its number and chain show (a chain of one has neither).
    pub chained: bool,
    /// How far it is chained on (0..1).
    pub grow: f32,
    /// Ms since it began to break.
    pub snap: Option<f32>,
}

/// How long a link takes to break as it resolves.
pub const UNLINK: Duration = Duration::from_millis(360);

impl Fx {
    /// What kind of card `card` is, for its activation's look.
    pub fn learn(&mut self, card: CardId, kind: CardKind) {
        self.kinds.insert(card, kind);
    }

    /// `card`, whose effect `p` activated in the hand, if it was discarded
    /// for that: its way to its pile, from where the activation leaves it.
    /// (Its cost is paid before `events[i]`, the activation, or just after.)
    pub(super) fn spent(&mut self, first: usize, events: &[Event], i: usize, before: &[Player; 2], after: &[Player; 2], p: PlayerId, card: CardId, used: &mut Vec<CardRef>) -> Option<Ghost> {
        let is = |e: &Event| matches!(e, Event::Discard { player, card: c } if *player == p && *c == card);
        let link = |e: &&Event| !matches!(e, Event::Activate { .. } | Event::ChainResolving { .. });
        if let Some(n) = (first..self.queue.len()).rev().find(|&n| matches!(self.queue[n].kind, CueKind::ToGrave(g) if duel_core::ridden::same(g.card, card) && g.at.loc == Location::Hand && g.at.player == p && !g.aloft)).filter(|_| events[..i].iter().rev().take_while(link).any(is)) {
            let Some(Cue { kind: CueKind::ToGrave(g), .. }) = self.queue.remove(n) else { return None };
            return Some(Ghost { aloft: true, ..g });
        }
        let n = i + 1 + events[i + 1..].iter().take_while(link).position(is)?;
        self.paid = Some(n);
        let to = pile_of(before, after, p, card).unwrap_or(pile(p, Location::Grave));
        travel::in_hand(before, after, p, card, used, to, false).map(|g| Ghost { aloft: true, ..g })
    }

    /// The chain on the field now: activated and shown, not yet resolved.
    pub fn chain_view(&self, now: Instant) -> Vec<LinkView> {
        let playing = self.current_ms(now);
        let casting = match playing {
            Some((CueKind::Cast(c), ms)) => {
                let (from, to) = c.settles();
                Some((c.link, ((c.motion(ms) - from) / (to - from)).clamp(0.0, 1.0)))
            }
            _ => None,
        };
        let gone = |n: usize| matches!(playing, Some((CueKind::Stamp(s), _)) if s.link == n);
        self.shown
            .iter()
            .filter(|l| !gone(l.n))
            .filter_map(|l| {
                let grow = match casting {
                    // The first gets its number with the second.
                    Some((n, k)) if n == l.n || (n == 2 && l.n == 1) => k,
                    _ => 1.0,
                };
                Some(LinkView {
                    n: l.n,
                    at: l.at?,
                    // The one being activated aims for itself.
                    targets: if casting.is_some_and(|(n, _)| n == l.n) { Vec::new() } else { l.targets.clone() },
                    chained: self.chained,
                    grow,
                    snap: match playing {
                        Some((CueKind::Unlink { link }, ms)) if *link == l.n => Some(ms),
                        _ => None,
                    },
                })
            })
            .collect()
    }

    /// Where `player`'s `card` activates from, a monster's effect: on the
    /// field, in the hand (or discarded from it for this), or in the GY.
    pub(super) fn monster_at(before: &[Player; 2], after: &[Player; 2], player: PlayerId, card: CardId) -> Option<CardRef> {
        let on = |pl: &Player| field_zone_of(pl, player, card, &[]).map(|(r, _)| r);
        on(&after[player])
            .or_else(|| on(&before[player]))
            .or_else(|| before[player].hand.iter().position(|&c| c == card).map(|i| CardRef::hand(player, i)))
            .or_else(|| after[player].hand.iter().position(|&c| c == card).map(|i| CardRef::hand(player, i)))
            .or_else(|| after[player].graveyard.contains(&card).then(|| CardRef::new(player, Location::Grave, 0)))
    }

    /// `player`'s `card` negated by `by`'s effect.
    pub(super) fn stamp(&mut self, before: &[Player; 2], after: &[Player; 2], player: PlayerId, card: CardId, by: Option<CardId>) -> Option<Cue> {
        let link = self.links.iter().rev().find(|l| duel_core::ridden::same(l.card, card) && l.player == player && l.at.is_some());
        let n = link.map_or(0, |l| l.n);
        let at = link
            .and_then(|l| l.at)
            .or_else(|| field_zone_of(&after[player], player, card, &[]).map(|(r, _)| r))
            .or_else(|| field_zone_of(&before[player], player, card, &[]).map(|(r, _)| r))
            .unwrap_or(CardRef::hand(player, 0));
        if self.stamped.contains(&(at, card)) {
            return None;
        }
        let sigil = by.and_then(|c| self.medals.get(&c)).cloned();
        let relic = by;
        let by = by.and_then(|c| {
            let linked = self.links.iter().rev().find(|l| duel_core::ridden::same(l.card, c) && l.n != n).and_then(|l| l.at);
            linked.or_else(|| (0..2).find_map(|q| field_zone_of(&after[q], q, c, &[]).map(|(r, _)| r)))
        });
        // Its medal turns to stone there and then.
        self.used_up.retain(|c| Some(*c) != relic || !self.medals.get(c).is_some_and(|m| m.is(Own::Verdict)));
        let mut stamp = Stamp { card, at, defense: lies_defense(before, after, at), by, sigil, link: n, wreck: None };
        // Already in its GY (discarded for its effect): it breaks there.
        if matches!(at.loc, Location::Hand | Location::Grave) && after[player].graveyard.contains(&card) {
            let grave = CardRef::new(player, Location::Grave, 0);
            stamp.at = grave;
            let ghost = Ghost { card, at: grave, defense: false, face_down: false, nth: 0, token: false, token_from: None, aloft: false, to: grave };
            stamp.wreck = Some(Wreck { ghost, pile: Some(grave) });
        } else {
            self.stamped.push((at, card));
        }
        let dur = stamp.dur();
        Some(Cue::new(CueKind::Stamp(stamp), dur, None))
    }

    /// `ghost` leaves the field after being negated: its stamp breaks it,
    /// or (already played) it breaks up on its own. `None`: not negated.
    pub(super) fn broken(&mut self, ghost: Ghost, pile: Option<CardRef>) -> Option<Option<Cue>> {
        let k = self.stamped.iter().position(|&s| s == (ghost.at, ghost.card))?;
        self.stamped.remove(k);
        let wreck = Wreck { ghost, pile };
        for cue in self.queue.iter_mut().rev() {
            if let CueKind::Stamp(s) = &mut cue.kind
                && s.at == ghost.at
                && duel_core::ridden::same(s.card, ghost.card)
            {
                s.wreck = Some(wreck);
                cue.dur = s.dur();
                return Some(None);
            }
        }
        Some(Some(Cue::new(CueKind::Wreck(wreck), WRECK, Some(Sfx::Destroyed))))
    }
}

/// Whether the card at `at` lies in Defense Position.
pub(super) fn lies_defense(before: &[Player; 2], after: &[Player; 2], at: CardRef) -> bool {
    let on = |pl: &[Player; 2]| pl[at.player].monsters.get(at.idx).and_then(|m| m.as_ref()).map(|m| !m.position.is_attack());
    at.loc == Location::Monster && on(after).or_else(|| on(before)).unwrap_or(false)
}

/// The card at `r`, before or after.
pub(super) fn card_in(before: &[Player; 2], after: &[Player; 2], r: CardRef) -> CardId {
    let on = |pl: &Player| match r.loc {
        Location::Monster => pl.monsters.get(r.idx)?.as_ref().map(|f| f.card),
        Location::SpellTrap => pl.spell_traps.get(r.idx)?.as_ref().map(|f| f.card),
        Location::FieldZone => pl.field_zone.as_ref().map(|f| f.card),
        Location::Grave => pl.graveyard.get(r.idx).copied(),
        Location::Banished => pl.banished.get(r.idx).copied(),
        _ => None,
    };
    on(&after[r.player]).or_else(|| on(&before[r.player])).unwrap_or_default()
}
