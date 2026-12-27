//! The sigils that have an effect of their own (the lab's "One sigil
//! each", `docs/design/ui-themes/sigil-fx-special.js`; drawn by
//! `scene::clash::sigil::own`). Most are a cue every sigil has, told in
//! another way: [`LifeOwn`] in a [`Life`], [`Prelude`] in an [`Imprint`],
//! an [`Arrive`] or a [`Stamp`] of their own. [`Eye`] and [`Count`] are
//! cues only they have.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Own {
    /// Phoenix Feather: a feather falls, and wings of fire open. Sacred
    /// Phoenix: two pairs.
    Rebirth,
    Sacred,
    /// Retribution Ward: what it cuts off flies back.
    Reflect,
    /// Straw Doll: it is hit instead.
    Doll,
    /// Doomsday Clock: its dial on the mat, one hand for a spear.
    Clock,
    /// Chaos Orb: a white orb and a black one close into it.
    Chaos,
    /// Four Elements: an orb for each Attribute, lit or not.
    Elements,
    /// Immortal Dark Magic: a magic circle.
    Circle,
    /// Reversed Remedy: it hangs in the way and flips.
    Remedy,
    /// The Third Gate: the count, and the gate.
    Count,
    /// Narrow Gate: shutters over the outer zones.
    Shutters,
    /// Fusion Gate: an arch.
    Arch,
    /// Inferno Crown: embers close into a crown.
    Crown,
    /// Eye of the Typhoon.
    Eye,
    /// Solemn Relic: a column of gold, and stone.
    Verdict,
    /// Undying Legion: hands out of the ground.
    Hands,
}

impl Own {
    /// The one of the sigil `id`.
    pub fn of(id: &str) -> Option<Self> {
        Some(match id {
            "phoenix_feather" => Own::Rebirth,
            "sacred_phoenix" => Own::Sacred,
            "retribution_ward" => Own::Reflect,
            "straw_doll" => Own::Doll,
            "doomsday_clock" => Own::Clock,
            "chaos_orb" => Own::Chaos,
            "four_elements" => Own::Elements,
            "immortal_dark_magic" => Own::Circle,
            "reversed_remedy" => Own::Remedy,
            "the_third_gate" => Own::Count,
            "narrow_gate" => Own::Shutters,
            "fusion_gate" => Own::Arch,
            "inferno_crown" => Own::Crown,
            "eye_of_the_typhoon" => Own::Eye,
            "solemn_relic" => Own::Verdict,
            "undying_legion" => Own::Hands,
            _ => return None,
        })
    }

    pub fn reborn(self) -> bool {
        matches!(self, Own::Rebirth | Own::Sacred)
    }
}

impl Medal {
    pub fn is(&self, own: Own) -> bool {
        self.own == Some(own)
    }

    /// One with the picture `file` beside its own, of the same player.
    pub(super) fn beside(&self, file: &str) -> Medal {
        Medal { icon: self.icon.as_ref().map(|p| p.with_file_name(file)), owner: self.owner, ..Medal::default() }
    }
}

/// LP changing in a sigil's own way.
#[derive(Debug, Clone, PartialEq)]
pub enum LifeOwn {
    Rebirth { sacred: bool },
    /// How often it struck before, and how much it kept since.
    Clock { strikes: i32, stored: i32 },
    /// Where the monster burnt.
    Crown { from: CardRef },
    /// What it cut goes back to the one it changes.
    Reflect { back: LpChange },
    /// Damage turned to LP or LP to damage, by this one.
    Turned { by: Medal },
}

impl LifeOwn {
    /// The feather lands and the wings open.
    pub const REBORN: f32 = 1900.0;
    /// After the damage landed on the shield, its slice lands.
    pub const REFLECTS: f32 = 690.0;
    /// The hand of the Clock leaves, and lands.
    pub const HAND: (f32, f32) = (900.0, 1200.0);
    /// The crown is closed, sets off, and lands.
    pub const CROWN: (f32, f32, f32) = (620.0, 940.0, 1240.0);
    /// The first ball is through the medal, and at the LP.
    pub const THROUGH: f32 = 640.0;
    const TURNED: f32 = 980.0;

    /// When the LP begin to change (not [`LifeOwn::Reflect`]'s).
    pub(super) fn hit(&self) -> Option<f32> {
        Some(match self {
            Self::Rebirth { .. } => 2150.0,
            Self::Clock { .. } => Self::HAND.1,
            Self::Crown { .. } => Self::CROWN.2,
            Self::Turned { .. } => Self::TURNED,
            Self::Reflect { .. } => return None,
        })
    }

    pub(super) fn end(&self) -> f32 {
        match self {
            Self::Rebirth { .. } => 3500.0,
            Self::Clock { .. } => 2050.0,
            Self::Crown { .. } => 2010.0,
            Self::Turned { .. } => 1900.0,
            Self::Reflect { .. } => 0.0,
        }
    }

    pub(super) fn jolts(&self, burn: bool) -> Vec<(f32, f32)> {
        match self {
            Self::Rebirth { .. } => vec![(Self::REBORN, 13.0)],
            Self::Clock { strikes, .. } => vec![(820.0, 4.0), (Self::HAND.1, 6.0 + 2.0 * (*strikes).min(6) as f32)],
            Self::Crown { .. } => vec![(Self::CROWN.2, 13.0)],
            Self::Turned { .. } if burn => vec![(Self::TURNED, 7.0)],
            _ => Vec::new(),
        }
    }

    pub(super) fn sounds(&self, burn: bool) -> Vec<TimedSound> {
        match self {
            Self::Rebirth { .. } => vec![(900.0, Sfx::PackArcane, 0.5, 0.8), (Self::REBORN - 20.0, Sfx::PackBoom, 1.0, 1.0), (Self::REBORN, Sfx::PackFire, 1.0, 0.8), (2150.0, Sfx::Recover, 1.0, 1.0)],
            Self::Clock { .. } => {
                let ticks = (0..4).map(|i| (300.0 + i as f32 * 130.0, Sfx::Select, 0.8, 0.7 + i as f32 * 0.05));
                [(0.0, Sfx::PackSwell, 0.5, 0.7)].into_iter().chain(ticks).chain([(820.0, Sfx::ThunderDry, 0.5, 0.7), (Self::HAND.0, Sfx::Whoosh, 1.0, 0.9), (Self::HAND.1, Sfx::Damage, 1.0, 1.0)]).collect()
            }
            Self::Crown { .. } => vec![
                (120.0, Sfx::PackFire, 0.8, 0.9),
                (Self::CROWN.0, Sfx::PackRise, 0.5, 1.3),
                (Self::CROWN.1, Sfx::Whoosh, 1.0, 0.8),
                (Self::CROWN.2, Sfx::Damage, 1.0, 1.0),
                (Self::CROWN.2, Sfx::PackBoom, 0.8, 1.0),
            ],
            Self::Turned { .. } => {
                let flips = (0..3).map(|i| (Self::THROUGH - 20.0 + i as f32 * 110.0, Sfx::Flip, 0.7, 1.0 + i as f32 * 0.1));
                [(0.0, Sfx::PopIn, 0.7, 1.0)].into_iter().chain(flips).chain([(Self::TURNED, if burn { Sfx::Damage } else { Sfx::Recover }, 1.0, 1.0)]).collect()
            }
            Self::Reflect { .. } => Vec::new(),
        }
    }
}

/// What comes before the stamps of the two orbs made of others.
#[derive(Debug, Clone, PartialEq)]
pub enum Prelude {
    /// The light orb, the dark one, and what they make; and the monsters
    /// it goes to: whether each is DARK.
    Chaos { medals: Vec<Medal>, on: Vec<(CardRef, bool)> },
    /// An orb for each of [`Prelude::ORBS`], and those that light, in turn.
    Elements { medals: Vec<Medal>, lit: Vec<usize> },
}

impl Prelude {
    /// The Attributes and the picture of each one's orb.
    pub const ORBS: [(Element, &str); 6] = [
        (Element::Fire, "emberorb.png"),
        (Element::Water, "tideorb.png"),
        (Element::Wind, "galeorb.png"),
        (Element::Earth, "earthorb.png"),
        (Element::Light, "lightorb.png"),
        (Element::Dark, "darkorb.png"),
    ];
    /// The two orbs meet.
    pub const CLOSES: f32 = 740.0;

    pub fn medals(&self) -> &[Medal] {
        match self {
            Self::Chaos { medals, .. } | Self::Elements { medals, .. } => medals,
        }
    }

    /// When the `n`th orb to light does.
    pub fn lights(n: usize) -> f32 {
        500.0 + n as f32 * 170.0
    }

    /// How much later the stamps come.
    pub fn lead(&self) -> f32 {
        match self {
            Self::Chaos { .. } => 900.0,
            Self::Elements { lit, .. } => Self::lights(lit.len()) - 80.0,
        }
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        match self {
            Self::Chaos { .. } => vec![(0.0, Sfx::PackArcane, 0.6, 1.1), (Self::CLOSES, Sfx::PackBoom, 0.6, 1.3)],
            Self::Elements { lit, .. } => {
                let each = (0..lit.len()).map(|n| (Self::lights(n), Sfx::AddCounter, 0.8, 1.0 + 0.1 * n as f32));
                [(0.0, Sfx::PackArcane, 0.6, 1.0)].into_iter().chain(each).collect()
            }
        }
    }
}

/// Face-down monsters looked at through the storm's eye, still face-down.
#[derive(Debug, Clone, PartialEq)]
pub struct Eye {
    pub medal: Medal,
    pub on: Vec<(CardRef, CardId)>,
    /// It is the human who sees them (else nothing of them shows).
    pub seen: bool,
}

impl Eye {
    /// The cloud parts from then to then; they are clear from the third to
    /// the last.
    pub const PARTS: (f32, f32) = (150.0, 550.0);
    pub const CLEAR: (f32, f32) = (400.0, 1550.0);
    pub const END: f32 = 2000.0;

    pub(super) fn sounds() -> Vec<TimedSound> {
        vec![(0.0, Sfx::Whoosh, 0.5, 0.7), (Self::CLEAR.0, Sfx::Reveal, 0.8, 1.0)]
    }
}

/// A card counted on its way to a GY: the `n`th.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Counted {
    pub player: PlayerId,
    pub card: CardId,
    pub n: u32,
}

/// The count going on, and those it banishes falling through the gate.
#[derive(Debug, Clone, PartialEq)]
pub struct Count {
    pub medal: Medal,
    pub cards: Vec<Counted>,
    pub of: u32,
}

impl Count {
    /// After the last mark lit: the card falls from then to then, and it
    /// is over.
    pub const FALLS: (f32, f32) = (220.0, 600.0);
    pub const FELL: f32 = 950.0;

    pub fn third(&self, i: usize) -> bool {
        self.cards[i].n == self.of
    }

    /// When the `i`th is counted.
    pub fn at(&self, i: usize) -> f32 {
        let gap = 180f32.min(720.0 / self.cards.len() as f32);
        40.0 + (0..i).map(|j| if self.third(j) { Self::FELL } else { gap }).sum::<f32>()
    }

    pub fn end(&self) -> f32 {
        let last = self.cards.len() - 1;
        self.at(last) + if self.third(last) { Self::FELL } else { 300.0 }
    }

    /// The count before the first of them.
    pub fn before(&self) -> u32 {
        self.cards.first().map_or(0, |c| c.n - 1)
    }

    pub(super) fn jolts(&self) -> Vec<(f32, f32)> {
        (0..self.cards.len()).filter(|&i| self.third(i)).map(|i| (self.at(i) + Self::FALLS.0, 5.0)).collect()
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let mut out = Vec::new();
        for i in 0..self.cards.len() {
            let at = self.at(i);
            if self.third(i) {
                out.extend([(at, Sfx::PackClank, 0.9, 0.7), (at + Self::FALLS.0, Sfx::Banished, 1.0, 1.0)]);
            } else {
                out.push((at, Sfx::PackClank, 0.4, 1.0 + 0.1 * self.cards[i].n as f32));
            }
        }
        out
    }

    /// Those of `player` that haven't fallen `ms` in.
    pub(super) fn waiting(&self, player: PlayerId, ms: f32) -> Vec<CardId> {
        (0..self.cards.len()).filter(|&i| self.third(i) && self.cards[i].player == player && ms < self.at(i) + Self::FALLS.1).map(|i| self.cards[i].card).collect()
    }
}

impl Fx {
    /// The Attributes of the face-up monsters now.
    pub fn learn_elements(&mut self, now: Vec<(CardRef, Element)>) {
        self.elements = now;
    }

    /// `card` is a FIRE monster, about to be destroyed.
    pub fn learn_fire(&mut self, card: CardId) {
        self.fire.insert(card);
    }

    /// How LP change by `sigil`, or whatever turned them around, if in a
    /// way of its own.
    pub(super) fn life_own(&mut self, burn: bool, sigil: Option<&Medal>) -> Option<LifeOwn> {
        if let Some(by) = self.turned.take() {
            return Some(LifeOwn::Turned { by });
        }
        let m = sigil?;
        match m.own? {
            own if own.reborn() && !burn => Some(LifeOwn::Rebirth { sacred: own == Own::Sacred }),
            Own::Clock if burn => self.struck.take().map(|(strikes, stored)| LifeOwn::Clock { strikes, stored }),
            Own::Crown if burn => {
                let fell = &mut self.fell[m.owner];
                let from = if fell.is_empty() { pile(m.owner, Location::Grave) } else { fell.remove(0) };
                Some(LifeOwn::Crown { from })
            }
            _ => None,
        }
    }

    /// `change` is what the Ward just cut off, sent back: it goes with the
    /// cue that cuts it.
    pub(super) fn sent_back(&mut self, change: LpChange) -> bool {
        // (With the medal's own cue in between.)
        let i = self.queue.iter().rposition(|c| !matches!(&c.kind, CueKind::Sigil(s) if s.medals.iter().all(|m| m.is(Own::Reflect))));
        let Some(Cue { kind: CueKind::Life(l), dur, .. }) = i.and_then(|i| self.queue.get_mut(i)) else { return false };
        let cut = l.blocked.as_ref().is_some_and(|b| b.player != change.player && b.medals.iter().any(|m| m.is(Own::Reflect)));
        if !cut || l.own.is_some() {
            return false;
        }
        l.own = Some(LifeOwn::Reflect { back: change });
        *dur = l.dur();
        self.queue.truncate(i.unwrap_or_default() + 1);
        true
    }

    /// What comes before the stamps on `on`: Chaos Orb's once a Duel, Four
    /// Elements' when an Attribute lights that didn't before.
    pub(super) fn prelude(&mut self, on: &[Stamped]) -> Option<Prelude> {
        let of = |own| on.iter().flat_map(|s| &s.medals).find(|m| m.is(own)).cloned();
        if let Some(m) = of(Own::Chaos).filter(|m| !self.closed[m.owner]) {
            self.closed[m.owner] = true;
            let dark = |at| self.elements.iter().any(|e| *e == (at, Element::Dark));
            let on = on.iter().filter(|s| s.medals.iter().any(|m| m.is(Own::Chaos))).map(|s| (s.change.body.at, dark(s.change.body.at))).collect();
            return Some(Prelude::Chaos { medals: vec![m.beside("lightorb.png"), m.beside("darkorb.png"), m], on });
        }
        let m = of(Own::Elements)?;
        let lit: Vec<usize> = (0..Prelude::ORBS.len()).filter(|&i| self.elements.iter().any(|e| e.0.player == m.owner && e.1 == Prelude::ORBS[i].0)).collect();
        if lit.iter().all(|i| self.lit[m.owner].contains(i)) {
            return None;
        }
        self.lit[m.owner].extend(&lit);
        Some(Prelude::Elements { medals: Prelude::ORBS.iter().map(|o| m.beside(o.1)).collect(), lit })
    }

    /// `card` of `player`'s, seen face-down through the eye. Whether it was
    /// that sigil that looked.
    pub(super) fn looked(&mut self, after: &[Player; 2], player: PlayerId, card: CardId) -> bool {
        let Some(medal) = self.at_work().filter(|m| m.is(Own::Eye)) else { return false };
        let last = match self.queue.back_mut() {
            Some(Cue { kind: CueKind::Eye(e), .. }) if e.medal == medal => Some(e),
            _ => None,
        };
        let on = last.as_ref().map_or(&[][..], |e| &e.on);
        let at = after[player].monsters.iter().enumerate().filter(|(_, m)| m.as_ref().is_some_and(|m| duel_core::ridden::same(m.card, card) && !m.position.is_face_up()));
        let Some(at) = at.map(|(z, _)| CardRef::monster(player, z)).find(|r| on.iter().all(|o| o.0 != *r)) else { return false };
        match last {
            Some(e) => e.on.push((at, card)),
            None => self.queue.push_back(Cue::new(CueKind::Eye(Eye { medal, on: vec![(at, card)], seen: player != HUMAN }), Duration::from_millis(Eye::END as u64), None)),
        }
        true
    }

    /// Whether `player`'s `card` is one the count banishes, just told.
    pub(super) fn counted_out(&self, player: PlayerId, card: CardId) -> bool {
        self.counting.as_ref().is_some_and(|c| (0..c.cards.len()).any(|i| c.third(i) && (c.cards[i].player, c.cards[i].card) == (player, card)))
    }

    /// The cards counted are on their way (from the `first` cue on): the
    /// count goes on once they are there. Those it banishes go to the GY as
    /// well, and through the gate there.
    pub(super) fn count(&mut self, first: usize) {
        let Some(count) = self.counting.take() else { return };
        for (_, c) in count.cards.iter().enumerate().filter(|&(i, _)| count.third(i)) {
            let (out, grave) = (pile(c.player, Location::Banished), pile(c.player, Location::Grave));
            for cue in self.queue.iter_mut().skip(first).rev() {
                let redirected = match &mut cue.kind {
                    CueKind::ToGrave(g) if duel_core::ridden::same(g.card, c.card) && g.to == out => {
                        g.to = grave;
                        true
                    }
                    kind => match wrecks_mut(kind).into_iter().find(|w| duel_core::ridden::same(w.ghost.card, c.card) && w.pile == Some(out)) {
                        Some(w) => {
                            (w.pile, w.ghost.to) = (Some(grave), grave);
                            true
                        }
                        None => false,
                    },
                };
                if redirected {
                    break;
                }
            }
        }
        let dur = Duration::from_secs_f32(count.end() / 1000.0);
        self.queue.push_back(Cue::new(CueKind::Count(count), dur, None));
    }

    /// How far the count is as it is shown, if it isn't yet where it is.
    pub fn count_shown(&self) -> Option<u32> {
        self.active.iter().map(|a| &a.0).chain(&self.queue).find_map(|c| if let CueKind::Count(c) = &c.kind { Some(c.before()) } else { None })
    }

    /// Whether Narrow Gate's shutters are still to come down.
    pub fn shutting(&self) -> bool {
        self.active.iter().map(|a| &a.0).chain(&self.queue).any(|c| matches!(&c.kind, CueKind::Sigil(SigilCue { show: SigilShow::Shut, .. })))
    }

    /// The player tries to use the closed zone `r`: its shutter shakes.
    pub fn rattle(&mut self, r: CardRef) {
        if !self.instant && !self.busy() {
            self.queue.push_back(Cue::new(CueKind::Rattle(r), Duration::from_millis(320), None));
        }
    }

    /// The shutter that shakes, and for how long it has.
    pub fn rattling(&self, now: Instant) -> Option<(CardRef, f32)> {
        self.current_ms(now).and_then(|(k, ms)| if let CueKind::Rattle(r) = k { Some((*r, ms)) } else { None })
    }
}

fn wrecks_mut(cue: &mut CueKind) -> Vec<&mut Wreck> {
    match cue {
        CueKind::Clash(c) => c.dead.iter_mut().collect(),
        CueKind::Wreck(w) => vec![w],
        CueKind::Ruin(r) => r.cards.iter_mut().map(|c| &mut c.wreck).collect(),
        CueKind::Summon(s) => s.used.iter_mut().collect(),
        CueKind::Stamp(s) => s.wreck.iter_mut().collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: CardId = duel_core::SIGIL_ID_BASE;

    fn medal(own: Own, owner: PlayerId) -> Medal {
        Medal { icon: Some("sigils/It.png".into()), name: format!("{own:?}"), owner, own: Some(own), ..Medal::default() }
    }

    /// Knows the sigil `own` of player 0's, as `S`, and one like any other.
    fn fx(own: Own) -> Fx {
        let mut fx = Fx::new([8000, 8000]);
        fx.know_sigils([(S, medal(own, 0)), (S + 1, Medal::default())]);
        for n in 0..2 {
            fx.learn_sigil(S + n, SigilUse::default());
        }
        fx
    }

    fn players() -> [Player; 2] {
        [Player::new(vec![]), Player::new(vec![])]
    }

    fn up(card: CardId) -> Option<FieldCard> {
        Some(FieldCard::new(card, Position::FaceUpAttack, 1))
    }

    const APPLIED: Event = Event::SigilApplied { player: 0, card: S };

    fn lp(player: PlayerId, delta: i32, burn: bool) -> Event {
        Event::LpChanged { player, delta, lp: 8000 + delta, battle: false, burn }
    }

    fn lives(fx: &Fx) -> Vec<Life> {
        fx.queue.iter().filter_map(|c| if let CueKind::Life(l) = &c.kind { Some(l.clone()) } else { None }).collect()
    }

    #[test]
    fn a_feather_saves_from_0_with_nothing_before_it() {
        for (own, sacred) in [(Own::Rebirth, false), (Own::Sacred, true)] {
            let mut fx = fx(own);
            fx.push_events(&[Event::SavedAtZero { player: 0, card: S, sigil: "It".into(), lp: 1000 }], &players(), &players());
            assert!(matches!(fx.queue[0].kind, CueKind::Life(_)), "{:?}", fx.queue);
            assert_eq!(lives(&fx)[0].own, Some(LifeOwn::Rebirth { sacred }));
        }
    }

    #[test]
    fn the_clock_strikes_with_what_it_kept() {
        let mut fx = fx(Own::Clock);
        let struck = Event::ClockStruck { player: 0, card: S, strikes: 3, stored: 400 };
        fx.push_events(&[APPLIED, struck, lp(1, -900, true)], &players(), &players());
        assert_eq!(lives(&fx)[0].own, Some(LifeOwn::Clock { strikes: 3, stored: 400 }));
        // Only the strike it was told for.
        fx.push_events(&[APPLIED, lp(1, -900, true)], &players(), &players());
        assert_eq!(lives(&fx)[1].own, None);
    }

    #[test]
    fn the_crown_closes_where_the_fire_monster_burnt() {
        let mut before = players();
        before[0].monsters[3] = up(9);
        let mut fx = fx(Own::Crown);
        fx.learn_fire(9);
        fx.push_events(&[Event::Destroyed { player: 0, card: 9, battle: false }], &before, &players());
        fx.push_events(&[APPLIED, lp(1, -1000, true)], &players(), &players());
        assert_eq!(lives(&fx)[0].own, Some(LifeOwn::Crown { from: CardRef::monster(0, 3) }));
        fx.push_events(&[Event::TurnStart { turn: 2, player: 1 }, APPLIED, lp(1, -1000, true)], &players(), &players());
        assert_eq!(lives(&fx)[1].own, Some(LifeOwn::Crown { from: pile(0, Location::Grave) }), "its GY if it isn't known where");
    }

    #[test]
    fn what_the_ward_cuts_off_goes_back_in_the_same_cue() {
        let mut fx = fx(Own::Reflect);
        let cut = |by| Event::DamageCut { player: 0, full: 1000, left: 600, battle: false, by: vec![by] };
        fx.push_events(&[cut(S), lp(0, -600, true), APPLIED, lp(1, -400, true)], &players(), &players());
        let l = lives(&fx);
        assert_eq!(l.len(), 1, "{:?}", fx.queue);
        assert_eq!(l[0].back(), Some(&LpChange { player: 1, from: 8000, to: 7600 }));
        assert_eq!(fx.queue.len(), 1, "the medal is in it");
        assert_eq!(fx.queue[0].dur, l[0].dur());
        // The opponent's LP go down only once it lands.
        let t0 = Instant::now();
        fx.update(t0);
        let at = |ms: f32| t0 + crate::settings::scaled(Duration::from_secs_f32(ms / 1000.0));
        assert_eq!(fx.shown_lp(1, at(l[0].returns() - 40.0)), 8000);
        fx.update(at(l[0].dur().as_secs_f32() * 1000.0 + 20.0));
        assert_eq!((fx.shown_lp(0, Instant::now()), fx.shown_lp(1, Instant::now())), (7400, 7600));
        // Another shield sends nothing back.
        fx.push_events(&[cut(S + 1), lp(0, -600, true), lp(1, -400, true)], &players(), &players());
        assert!(lives(&fx).iter().all(|l| l.back().is_none()));
    }

    #[test]
    fn the_doll_is_seen_whatever_else_cut_the_damage() {
        let mut fx = fx(Own::Reflect);
        fx.know_sigils((0..4).map(|n| (S + n, medal(if n == 3 { Own::Doll } else { Own::Reflect }, 0))));
        fx.push_events(&[Event::DamageCut { player: 0, full: 3000, left: 0, battle: false, by: vec![S, S + 1, S + 2, S + 3] }], &players(), &players());
        let b = lives(&fx)[0].blocked.clone().unwrap();
        assert!(b.medals.iter().any(|m| m.is(Own::Doll)));
        assert_eq!((b.medals.len(), b.more), (3, 1));
    }

    #[test]
    fn the_remedy_turns_only_the_next_change() {
        let mut fx = fx(Own::Remedy);
        let turned = Event::TurnedAround { player: 0, card: S, gain: true, cost: false };
        fx.push_events(&[turned, lp(0, 500, false)], &players(), &players());
        fx.push_events(&[lp(0, 500, false)], &players(), &players());
        let l = lives(&fx);
        assert_eq!(l[0].own, Some(LifeOwn::Turned { by: medal(Own::Remedy, 0) }));
        assert_eq!(l[1].own, None);
    }

    #[test]
    fn chaos_closes_once_a_duel_and_elements_only_for_a_new_one() {
        let at = |z| CardRef::monster(0, z);
        let change = |z| StatChange { body: Body { card: 9, at: at(z), defense: false }, from: [1000; 2], to: [1400; 2], worn: false };
        for own in [Own::Chaos, Own::Elements] {
            let mut fx = fx(own);
            let mut first = |on: Vec<(CardRef, Element)>, z| {
                fx.learn_elements(on);
                fx.learn_boosts(vec![(at(z), vec![S])]);
                fx.push_arrived(vec![change(z)]);
                let Some(CueKind::Imprint(i)) = fx.queue.back().map(|c| &c.kind) else { panic!("{:?}", fx.queue) };
                i.first.clone()
            };
            let dark = (at(0), Element::Dark);
            let seen = [first(vec![dark], 0), first(vec![dark], 0), first(vec![dark, (at(1), Element::Fire)], 1)];
            if own == Own::Chaos {
                assert!(matches!(&seen[0], Some(Prelude::Chaos { medals, on }) if medals.len() == 3 && *on == [(at(0), true)]));
                assert_eq!(seen[1..], [None, None]);
            } else {
                assert!(matches!(&seen[0], Some(Prelude::Elements { lit, .. }) if *lit == [5]));
                assert_eq!(seen[1], None);
                assert!(matches!(&seen[2], Some(Prelude::Elements { lit, .. }) if *lit == [0, 5]));
            }
        }
    }

    #[test]
    fn the_eye_sees_all_of_them_at_once() {
        let mut p = players();
        for z in [1, 2] {
            // Two copies.
            p[1].monsters[z] = Some(FieldCard::new(9, Position::FaceDownDefense, 1));
        }
        let looked = Event::Revealed { player: 1, card: 9 };
        let mut fx = fx(Own::Eye);
        fx.push_events(&[APPLIED, looked.clone(), looked], &p, &p);
        let eyes: Vec<&Eye> = fx.queue.iter().filter_map(|c| if let CueKind::Eye(e) = &c.kind { Some(e) } else { None }).collect();
        assert_eq!(eyes.len(), 1);
        assert_eq!(eyes[0].on, [(CardRef::monster(1, 1), 9), (CardRef::monster(1, 2), 9)]);
        assert_eq!(eyes[0].seen, HUMAN != 1);
    }

    #[test]
    fn the_third_goes_to_the_gy_and_falls_through_it() {
        let mut before = players();
        before[0].hand = vec![7, 8].into();
        let mut after = players();
        after[0].graveyard.push(duel_core::pile::Card::from(7));
        after[0].banished.push(duel_core::pile::Card::from(8));
        let counted = |card, n| Event::Counted { player: 0, card, by: S, n, of: 3 };
        let mut fx = fx(Own::Count);
        fx.push_events(&[Event::Discard { player: 0, card: 7 }, Event::Discard { player: 0, card: 8 }, counted(7, 2), counted(8, 3), Event::Banished { player: 0, card: 8, by: 0 }], &before, &after);
        let grave = pile(0, Location::Grave);
        let went: Vec<_> = fx.queue.iter().filter_map(|c| if let CueKind::ToGrave(g) = &c.kind { Some((g.card, g.to)) } else { None }).collect();
        assert_eq!(went, [(7, grave), (8, grave)], "{:?}", fx.queue);
        let Some(CueKind::Count(c)) = fx.queue.back().map(|c| c.kind.clone()) else { panic!("{:?}", fx.queue) };
        assert_eq!((c.before(), c.third(0), c.third(1)), (1, false, true));
        assert_eq!(fx.count_shown(), Some(1));
        let mut now = Instant::now();
        assert_eq!(fx.banish_pending(0, now), vec![8]);
        while fx.busy() {
            now += Duration::from_millis(10);
            fx.update(now);
        }
        assert!(fx.banish_pending(0, now).is_empty());
        assert_eq!(fx.count_shown(), None);
    }

    #[test]
    fn a_sigils_own_way_is_an_aces_too() {
        let mut after = players();
        after[0].monsters[1] = up(9);
        let come = Event::SpecialSummon { player: 0, card: 9, zone: 1 };
        for (own, how) in [(Own::Circle, Arrive::Circle), (Own::Hands, Arrive::Hands), (Own::Count, Arrive::Become)] {
            let mut before = players();
            let mut lay = duel_core::pile::Card::from(9);
            lay.uid = after[0].monsters[1].as_ref().unwrap().uid;
            before[0].graveyard.push(lay);
            let mut fx = fx(own);
            fx.push_events(&[APPLIED, come.clone()], &before, &after);
            let s = fx.queue.iter().find_map(|c| if let CueKind::Summon(s) = &c.kind { Some(s.how) } else { None });
            assert_eq!(s, Some(how));
        }
        let mut fx = fx(Own::Arch);
        fx.push_events(&[APPLIED, Event::FusionSummon { player: 0, card: 9, zone: 1 }], &players(), &after);
        assert!(fx.queue.iter().any(|c| matches!(&c.kind, CueKind::Summon(s) if s.how == Arrive::Arch && s.sigil.is_some())), "{:?}", fx.queue);
    }

    #[test]
    fn the_shutters_come_after_the_roll_call_and_a_closed_zone_shakes() {
        let mut fx = fx(Own::Shutters);
        fx.roll_call(vec![medal(Own::Shutters, 0)], vec![], None, true);
        assert!(matches!(&fx.queue[1].kind, CueKind::Sigil(SigilCue { show: SigilShow::Shut, .. })), "{:?}", fx.queue);
        assert!(fx.shutting());
        let zone = CardRef::monster(0, 0);
        fx.rattle(zone);
        assert_eq!(fx.queue.len(), 2, "not while something plays");
        let mut now = Instant::now();
        while fx.busy() {
            now += Duration::from_millis(10);
            fx.update(now);
        }
        assert!(!fx.shutting());
        fx.rattle(zone);
        fx.update(now);
        assert_eq!(fx.rattling(now).map(|r| r.0), Some(zone));
    }
}
