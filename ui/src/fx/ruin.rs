//! What a card effect destroys, as it is shown (the mockup's Shatter,
//! Swallow, One bolt, White-out, Cross cut, Twister and Pop, see
//! `docs/design/ui-themes/card-fx.html`; drawn by `scene::clash::ruin`).
//! Everything one effect destroys goes in one cue, however much it is.

use super::*;

const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const MIRROR_FORCE: CardId = 44095762;
const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;

/// The way a card goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// A monster: it cracks and breaks like glass.
    Shatter,
    /// Dark Hole: dragged into it.
    Swallow,
    /// Raigeki: one bolt, forking to them all; they burn away.
    Bolt,
    /// Mirror Force: broken as its light reaches them.
    Light,
    /// A Spell or Trap: two slashes, and it falls apart.
    Cut,
    /// A Spell or Trap, by Mystical Space Typhoon or the sigil Typhoon
    /// only: torn up in a whirlwind.
    Twist,
    /// A Token: it pops, and goes nowhere.
    Pop,
    /// An Equip Card, gone with the monster in this zone.
    Follow(CardRef),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ruined {
    pub wreck: Wreck,
    pub how: How,
    /// The Equip Cards it wore.
    pub worn: Vec<Worn>,
}

/// What destroys: its card, what kind, and its zone if it has one.
pub type Cause = (CardId, CastKind, Option<CardRef>);

/// Cards destroyed together by an effect. Moments are in ms from its start.
#[derive(Debug, Clone, PartialEq)]
pub struct Ruin {
    pub by: Option<Cause>,
    /// The sigil or curse that does it: its medal flies through them.
    pub sigil: Option<Medal>,
    pub cards: Vec<Ruined>,
}

impl Ruin {
    /// The hole starts to pull, and falls in on itself.
    pub const PULLS: f32 = 220.0;
    pub const COLLAPSE: f32 = 1220.0;
    /// The bolt strikes; its forks have reached them.
    pub const STRIKES: f32 = 160.0;
    pub const FORKED: f32 = 220.0;
    /// The Trap's light bursts out, and reaches the first.
    pub const SHINES: f32 = 180.0;
    pub const REACHES: f32 = 380.0;
    /// A sigil's medal draws back, flies, and goes through the first.
    pub const DRAWS: f32 = 380.0;
    pub const FLIES: f32 = 540.0;
    pub const THROUGH: f32 = 700.0;

    /// From its start to its breaking, for those that go one by one.
    pub fn lead(how: How) -> f32 {
        match how {
            How::Shatter => 300.0,
            How::Cut => 430.0,
            How::Twist => 640.0,
            How::Pop => 200.0,
            _ => 0.0,
        }
    }

    /// When card `i` breaks (or is gone into the hole).
    pub fn breaks(&self, i: usize) -> f32 {
        let c = &self.cards[i];
        let same = |h: How| match (h, c.how) {
            (How::Follow(_), How::Follow(_)) => true,
            _ => h == c.how,
        };
        let n = self.cards[..i].iter().filter(|x| same(x.how)).count() as f32;
        let all = self.cards.iter().filter(|x| same(x.how)).count() as f32;
        // Many go quicker, one after another.
        let step = |ms: f32| n * ms.min(320.0 / all);
        // Beside a hole, a bolt or a light: once that has struck.
        let after = self.cards.iter().map(|x| match x.how {
            How::Swallow => Self::COLLAPSE - 200.0,
            How::Bolt => Self::STRIKES,
            How::Light => Self::SHINES,
            _ => 0.0,
        });
        let after = after.fold(0.0, f32::max);
        match c.how {
            // One after another, whatever they are.
            how if self.sigil.is_some() && struck(how) => {
                let of = |c: &[Ruined]| c.iter().filter(|x| struck(x.how)).count() as f32;
                Self::THROUGH + of(&self.cards[..i]) * 110f32.min(500.0 / of(&self.cards))
            }
            How::Swallow => Self::COLLAPSE,
            How::Bolt => Self::FORKED,
            How::Light => Self::REACHES + step(60.0),
            How::Follow(at) => {
                let host = self.cards.iter().position(|x| x.wreck.ghost.at == at && !matches!(x.how, How::Follow(_)));
                host.map_or(120.0, |h| self.breaks(h) + 320.0) + step(60.0)
            }
            how => after + step(70.0) + Self::lead(how),
        }
    }

    /// When card `i` lets go of what it wears, or of what it's equipped to.
    fn lets_go(&self, i: usize) -> f32 {
        if self.cards[i].how == How::Swallow { Self::PULLS } else { self.breaks(i) }
    }

    pub fn last(&self) -> f32 {
        (0..self.cards.len()).map(|i| self.breaks(i)).fold(0.0, f32::max)
    }

    pub fn dur(&self) -> Duration {
        let end = |i: usize| self.breaks(i) + if self.cards[i].how == How::Pop { 450.0 } else { 780.0 };
        Duration::from_secs_f32((0..self.cards.len()).map(end).fold(0.0, f32::max) / 1000.0)
    }

    /// The cards a sigil's medal goes through, in turn: when, and where.
    pub fn path(&self) -> Vec<(f32, CardRef)> {
        (0..self.cards.len()).filter(|&i| self.sigil.is_some() && struck(self.cards[i].how)).map(|i| (self.breaks(i), self.cards[i].wreck.ghost.at)).collect()
    }

    /// Eye of the Typhoon's: its cloud turns over that side.
    pub fn eye(&self) -> bool {
        self.sigil.as_ref().is_some_and(|m| m.is(Own::Eye))
    }

    pub fn any(&self, how: How) -> bool {
        self.cards.iter().any(|c| c.how == how)
    }

    pub(super) fn jolts(&self) -> Vec<(f32, f32)> {
        let mut out: Vec<(f32, f32)> = Vec::new();
        for i in 0..self.cards.len() {
            let jolt = match self.cards[i].how {
                How::Shatter | How::Cut => 6.0,
                How::Twist => 7.0,
                How::Light => 10.0,
                How::Swallow => 16.0,
                How::Bolt => 20.0,
                How::Pop | How::Follow(_) => continue,
            };
            let at = if self.cards[i].how == How::Bolt { Self::STRIKES } else { self.breaks(i) };
            // Together, once.
            if out.iter().all(|o| (o.0 - at).abs() > 1.0) {
                out.push((at, if out.is_empty() { jolt } else { jolt * 0.6 }));
            }
        }
        out
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let mut out: Vec<TimedSound> = Vec::new();
        if self.sigil.is_some() {
            out.extend([(0.0, Sfx::Whoosh, 0.6, 1.2), (Self::FLIES + 20.0, Sfx::Whoosh, 1.0, 1.5), (Self::THROUGH, Sfx::PackClank, 0.5, if self.eye() { 0.0 } else { 1.0 })]);
            out.retain(|s| s.3 > 0.0);
        }
        if self.any(How::Swallow) {
            out.extend([(40.0, Sfx::PackSwell, 1.0, 1.0), (Self::COLLAPSE - 20.0, Sfx::PackBoom, 1.0, 0.7)]);
        }
        if self.any(How::Bolt) {
            // Its clap is half a second in.
            out.push((0.0, Sfx::ThunderDry, 0.8, 1.0));
            out.extend([(Self::STRIKES - 20.0, Sfx::PackBoom, 1.0, 1.2), (Self::STRIKES, Sfx::ThunderLoud, 0.8, 1.2)]);
        }
        if self.any(How::Light) {
            out.extend([(100.0, Sfx::PackSecret, 0.7, 1.0), (Self::SHINES, Sfx::PackBoom, 1.0, 1.0)]);
        }
        let mut broke: Vec<f32> = Vec::new();
        for (i, c) in self.cards.iter().enumerate() {
            let at = self.breaks(i);
            let first = broke.is_empty();
            let (gain, rate) = if first { (1.0, 1.0) } else { (0.5, 1.0 + 0.06 * (broke.len() % 5) as f32) };
            match c.how {
                How::Shatter => out.push((at - 60.0, Sfx::PackBoom, 0.6 * gain, 1.2)),
                How::Cut => out.extend([(at - 150.0, Sfx::Whoosh, 0.9 * gain, 1.4), (at - 70.0, Sfx::Whoosh, 0.9 * gain, 1.6)]),
                // One wind, however many it takes.
                How::Twist if self.cards[..i].iter().all(|x| x.how != How::Twist) => out.push((40.0, Sfx::Whoosh, 1.0, 0.6)),
                How::Pop => out.push((at - 20.0, Sfx::Token, gain, 1.3)),
                _ => {}
            }
            if broke.iter().all(|b| (b - at).abs() > 1.0) {
                let quiet = match c.how {
                    How::Pop => 0.4,
                    How::Follow(_) => 0.7,
                    _ => 1.0,
                };
                out.push((at, Sfx::Destroyed, gain * quiet, if c.how == How::Pop { 1.6 } else { rate }));
                broke.push(at);
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    fn cue(self) -> Cue {
        let dur = self.dur();
        Cue::new(CueKind::Ruin(self), dur, None)
    }
}

impl Fx {
    /// Keep track of what is doing what the events tell.
    pub(super) fn blame(&mut self, e: &Event) {
        let kind = |fx: &Self, card: &CardId, at: Option<CardRef>| match fx.kinds.get(card) {
            Some(CardKind::Trap) => CastKind::Trap,
            Some(CardKind::Monster) => CastKind::Monster,
            _ if at.is_some_and(|r| r.loc == Location::Monster) => CastKind::Monster,
            _ => CastKind::Spell,
        };
        if let Event::Applies { .. } = e {
            self.applied.get_or_insert(self.cause);
        }
        if let Event::SigilApplied { .. } = e {
            self.applied.get_or_insert(self.cause);
        }
        self.cause = match e {
            Event::SigilApplied { card, .. } => Some((*card, CastKind::Spell, None)),
            Event::Applies { card, at, .. } => {
                let at = cast::seen(*at);
                Some((*card, kind(self, card, Some(at)), Some(at)))
            }
            Event::ChainLink { card, link, negated: false, .. } => {
                let at = self.links.iter().find(|l| l.n == *link).and_then(|l| l.at);
                Some((*card, kind(self, card, at), at))
            }
            Event::Activate { card, link: 0, from, .. } => Some((*card, kind(self, card, *from), *from)),
            Event::ChainLink { .. }
            | Event::Activate { .. }
            | Event::TurnStart { .. }
            | Event::PhaseChanged { .. }
            | Event::Attack { .. }
            | Event::Battled { .. }
            | Event::Summon { .. } => None,
            _ => return,
        };
        if !matches!(e, Event::Applies { .. } | Event::SigilApplied { .. }) {
            self.applied = None;
        }
    }

    /// `ghost` is destroyed by an effect (or a rule), and its Equip Cards
    /// `equips` with it: along with whatever else that effect destroys.
    pub(super) fn ruin(&mut self, first: usize, ghost: Ghost, pile: Option<CardRef>, worn: Vec<Worn>, equips: Vec<Wreck>) {
        let monster = ghost.at.loc == Location::Monster;
        let how = match self.cause.map(|c| c.0) {
            Some(DARK_HOLE) if monster => How::Swallow,
            Some(RAIGEKI) if monster => How::Bolt,
            Some(MIRROR_FORCE) if monster => How::Light,
            Some(MYSTICAL_SPACE_TYPHOON) if !monster => How::Twist,
            Some(id) if !monster && self.medals.get(&id).is_some_and(|m| m.storm || m.is(Own::Eye)) => How::Twist,
            _ if monster => How::Shatter,
            _ => How::Cut,
        };
        let mut cards = vec![Ruined { wreck: Wreck { ghost, pile }, how, worn }];
        cards.extend(followers(ghost.at, equips));
        // Nothing shown since the last of them: all together.
        let by = self.cause;
        for i in (first..self.queue.len()).rev() {
            let cue = &mut self.queue[i];
            match &mut cue.kind {
                CueKind::Ruin(r) if r.by == by => {
                    r.cards.append(&mut cards);
                    cue.dur = r.dur();
                    return;
                }
                CueKind::ToGrave(_) | CueKind::Sound => {}
                _ => break,
            }
        }
        let sigil = self.at_work().filter(|m| !m.storm || m.is(Own::Eye));
        self.queue.push_back(Ruin { by, sigil, cards }.cue());
    }

    /// The Equip Cards that went with a monster destroyed by battle.
    pub(super) fn follow(&mut self, at: CardRef, equips: Vec<Wreck>) {
        if !equips.is_empty() {
            self.queue.push_back(Ruin { by: None, sigil: None, cards: followers(at, equips) }.cue());
        }
    }

    /// Take out of the queue (from `first`) the Equip Cards leaving with
    /// the monster that was at `at`.
    pub(super) fn unworn(&mut self, first: usize, before: &[Player; 2], after: &[Player; 2], at: CardRef) -> Vec<Wreck> {
        let worn = alter::worn(before, before, at);
        let mut out = Vec::new();
        let mut i = first;
        while i < self.queue.len() {
            match self.queue[i].kind {
                CueKind::ToGrave(g) if worn.contains(&(g.at, g.card)) => {
                    self.queue.remove(i);
                    out.push(Wreck { ghost: g, pile: pile_of(before, after, g.at.player, g.card) });
                }
                _ => i += 1,
            }
        }
        out
    }

    /// The cards leaving the field in the cue playing, and how many ms ago
    /// each went (negative: it is still to break).
    pub fn leaving(&self, now: Instant) -> Vec<(Ghost, f32)> {
        match self.current_ms(now) {
            Some((CueKind::Travel(t), ms)) => t.cards.iter().enumerate().map(|(i, c)| (c.ghost, ms - t.starts(i))).collect(),
            Some((CueKind::Ruin(r), ms)) => r.cards.iter().enumerate().map(|(i, c)| (c.wreck.ghost, ms - r.lets_go(i))).collect(),
            _ => Vec::new(),
        }
    }

    /// `cue` is of a Token, or has some: they pop, and go to no pile.
    pub(super) fn pop_tokens(cue: &mut Cue, is_token: impl Fn(CardId) -> bool) {
        if let CueKind::ToGrave(mut g) | CueKind::Draw(Drawn { from: Some(mut g), .. }) = cue.kind
            && g.at.loc != Location::Hand
            && is_token(g.card)
        {
            g.token = true;
            *cue = Ruin { by: None, sigil: None, cards: vec![Ruined { wreck: Wreck { ghost: g, pile: None }, how: How::Pop, worn: Vec::new() }] }.cue();
        }
        if let CueKind::Ruin(r) = &mut cue.kind {
            for c in r.cards.iter_mut().filter(|c| is_token(c.wreck.ghost.card)) {
                c.wreck.ghost.token = true;
                c.wreck.pile = None;
                if c.how == How::Shatter {
                    c.how = How::Pop;
                }
            }
            cue.dur = r.dur();
        }
    }
}

/// What a sigil's medal can go through.
fn struck(how: How) -> bool {
    matches!(how, How::Shatter | How::Cut | How::Pop)
}

fn followers(at: CardRef, equips: Vec<Wreck>) -> Vec<Ruined> {
    equips.into_iter().map(|wreck| Ruined { wreck, how: How::Follow(at), worn: Vec::new() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sigil.
    const TYPHOON: CardId = duel_core::SIGIL_ID_BASE + 3;

    fn me(z: usize) -> CardRef {
        CardRef::monster(0, z)
    }

    /// Monsters 50.. and Spells 60.. on both sides, all destroyed by `by`.
    fn destroyed(by: CardId, gone: &[(PlayerId, CardId)]) -> (Fx, [Player; 2]) {
        let mut before = [Player::new(vec![]), Player::new(vec![])];
        for p in 0..2 {
            for z in 0..3 {
                let n = (p * 3 + z) as CardId;
                before[p].monsters[z] = Some(FieldCard::new(50 + n, Position::FaceUpAttack, 1));
                before[p].spell_traps[z] = Some(FieldCard::new(60 + n, Position::FaceDownDefense, 1));
            }
        }
        let mut after = before.clone();
        let mut events = vec![Event::ChainLink { player: 0, card: by, link: 1, negated: false }];
        for &(player, card) in gone {
            events.push(Event::Destroyed { player, card, battle: false });
            let p = &mut after[player];
            for f in p.monsters.iter_mut().chain(&mut p.spell_traps).filter(|f| f.as_ref().is_some_and(|f| duel_core::ridden::same(f.card, card))) {
                *f = None;
            }
            p.graveyard.push(card.into());
        }
        let mut fx = Fx::new([8000, 8000]);
        fx.know_sigils([(TYPHOON, crate::fx::Medal { storm: true, ..Default::default() })]);
        fx.push_events(&events, &before, &after);
        (fx, before)
    }

    fn ruins(fx: &Fx) -> Vec<Ruin> {
        fx.queue.iter().filter_map(|c| if let CueKind::Ruin(r) = &c.kind { Some(r.clone()) } else { None }).collect()
    }

    fn hows(r: &Ruin) -> Vec<How> {
        r.cards.iter().map(|c| c.how).collect()
    }

    #[test]
    fn each_card_goes_its_own_way_and_only_the_typhoon_twists() {
        for (by, how) in [(DARK_HOLE, How::Swallow), (RAIGEKI, How::Bolt), (MIRROR_FORCE, How::Light), (1234, How::Shatter), (MYSTICAL_SPACE_TYPHOON, How::Shatter)] {
            let (fx, _) = destroyed(by, &[(1, 53), (1, 54)]);
            let [r] = &ruins(&fx)[..] else { panic!("one cue for all: {:?}", fx.queue) };
            assert_eq!(hows(r), [how; 2], "{by}");
        }
        // The sigil's: yours and theirs, in one wind.
        let r = &ruins(&destroyed(TYPHOON, &[(0, 60), (1, 63)]).0)[0];
        assert_eq!(hows(r), [How::Twist; 2]);
        assert_eq!(r.sounds().iter().filter(|s| s.1 == Sfx::Whoosh).count(), 1);
        for (by, how) in [(MYSTICAL_SPACE_TYPHOON, How::Twist), (TYPHOON + 1, How::Cut), (1234, How::Cut), (RAIGEKI, How::Cut)] {
            assert_eq!(hows(&ruins(&destroyed(by, &[(1, 63)]).0)[0]), [how], "{by}");
        }
    }

    #[test]
    fn it_stays_till_it_goes_and_reaches_the_graveyard_after_it_breaks() {
        let (mut fx, _) = destroyed(1234, &[(1, 63)]);
        let t0 = Instant::now();
        let at = |ms: f32| t0 + crate::settings::scaled(Duration::from_secs_f32(ms / 1000.0));
        assert!(fx.ghosts().iter().any(|g| g.at == CardRef::spell_trap(1, 0) && g.face_down));
        fx.update(t0);
        assert!(fx.ghosts().is_empty(), "the cue draws it");
        assert!(fx.leaving(at(100.0))[0].1 < 0.0 && fx.leaving(at(500.0))[0].1 > 0.0);
        assert_eq!(fx.grave_pending(1, at(600.0)), [63]);
        assert!(fx.grave_pending(1, at(1150.0)).is_empty());
        fx.update(at(1300.0));
        assert!(!fx.busy());
    }

    #[test]
    fn a_monsters_equips_go_after_it() {
        for battle in [false, true] {
            let mut before = [Player::new(vec![]), Player::new(vec![])];
            let m = FieldCard::new(5, Position::FaceUpAttack, 1);
            let mut e = FieldCard::new(6, Position::FaceUpAttack, 1);
            e.equipped_to = Some(m.tracked());
            before[0].monsters[0] = Some(m);
            before[0].spell_traps[3] = Some(e);
            let mut after = [Player::new(vec![]), Player::new(vec![])];
            after[0].graveyard.extend([6, 5].map(duel_core::pile::Card::from));
            let mut events = vec![Event::SentToGrave { player: 0, card: 6 }, Event::Destroyed { player: 0, card: 5, battle }];
            if battle {
                events.insert(0, Event::Battled { attacker: me(0), card: 5, atk: 1000, defender: None, against: 0, defense: false });
            }
            let mut fx = Fx::new([8000, 8000]);
            fx.push_events(&events, &before, &after);
            let r = &ruins(&fx)[0];
            if battle {
                assert!(matches!(&fx.queue[0].kind, CueKind::Clash(c) if c.kills(me(0))), "still part of the clash");
                assert_eq!(hows(r), [How::Follow(me(0))]);
            } else {
                assert_eq!(hows(r), [How::Shatter, How::Follow(me(0))]);
                assert_eq!(r.cards[0].worn, [(CardRef::spell_trap(0, 3), 6)]);
                assert!(r.breaks(1) > r.breaks(0));
            }
            assert!(r.cards.iter().all(|c| c.wreck.pile == Some(CardRef::new(0, Location::Grave, 0))));
        }
    }

    #[test]
    fn a_negated_card_destroys_nothing_and_the_next_effect_isnt_blamed_on_it() {
        let (mut fx, before) = destroyed(MYSTICAL_SPACE_TYPHOON, &[(1, 63)]);
        // A maintenance cost not paid, in a later phase.
        fx.push_events(&[Event::PhaseChanged { player: 0, phase: Phase::Standby }, Event::Destroyed { player: 0, card: 60, battle: false }], &before, &before);
        let r = ruins(&fx);
        assert_eq!((hows(&r[0]), hows(&r[1])), (vec![How::Twist], vec![How::Cut]));
        assert_eq!(r[1].by, None);
    }

    #[test]
    fn many_at_once_dont_take_long() {
        let all: Vec<_> = (0..6).map(|n| (n / 3, 60 + n as CardId)).collect();
        let r = &ruins(&destroyed(1234, &all).0)[0];
        assert_eq!(r.cards.len(), 6);
        assert!(r.dur() < Duration::from_millis(1600), "{:?}", r.dur());
        assert!((1..6).all(|i| r.breaks(i) > r.breaks(i - 1)));
    }
}
