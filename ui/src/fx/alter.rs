//! What changes a monster already on the field, as it is shown (the
//! mockup's Cord and badge, Big number, Shield and swing, and Strings, see
//! `docs/design/ui-themes/card-fx.html`; drawn by `scene::clash::alter`).
//! Moments are in ms of each one's own motion.

use super::*;

/// A face-up monster in its zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub card: CardId,
    pub at: CardRef,
    pub defense: bool,
}

/// A monster's ATK and DEF changing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatChange {
    pub body: Body,
    pub from: [i32; 2],
    pub to: [i32; 2],
    /// It has an equip badge, for the numbers to keep clear of.
    pub worn: bool,
}

/// How far `t` is from `a` to `b`, eased.
fn eased(t: f32, a: f32, b: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
    if k < 0.5 { 4.0 * k * k * k } else { 1.0 - (2.0 - 2.0 * k).powi(3) / 2.0 }
}

impl StatChange {
    /// When its numbers have gone again.
    pub const END: f32 = 1040.0;
    /// Between one monster's numbers and the next's.
    pub const STEP: f32 = 45.0;

    /// Which way ATK and DEF go: 1, 0 or -1.
    pub fn dirs(&self) -> [i32; 2] {
        [0, 1].map(|i| (self.to[i] - self.from[i]).signum())
    }

    /// ATK and DEF trade places (Shield & Sword).
    pub fn swaps(&self) -> bool {
        self.from[0] != self.from[1] && self.from == [self.to[1], self.to[0]]
    }

    /// How far each has counted, `t` ms in: DEF a little after ATK.
    pub fn counted(&self, t: f32) -> [f32; 2] {
        let [a, d] = self.dirs();
        let late = if a != 0 && d != 0 && !self.swaps() { 140.0 } else { 0.0 };
        [eased(t, 240.0, 600.0), eased(t, 240.0 + late, 600.0 + late)]
    }

    /// ATK and DEF as they read `t` ms in: counting, or traded at once.
    pub fn read(&self, t: f32) -> [i32; 2] {
        let e = self.counted(t);
        if self.swaps() {
            return if e[0] < 0.5 { self.from } else { self.to };
        }
        [0, 1].map(|i| match e[i] {
            k if k >= 1.0 => self.to[i],
            k => ((self.from[i] as f32 + (self.to[i] - self.from[i]) as f32 * k) / 10.0).round() as i32 * 10,
        })
    }

    /// Better off by it (1), worse (-1), or some of both (0).
    pub fn sum(&self) -> i32 {
        self.dirs().iter().sum::<i32>().signum()
    }

    pub(super) fn sound(&self) -> TimedSound {
        match self.sum() {
            _ if self.swaps() => (60.0, Sfx::Whoosh, 0.6, 1.0),
            n if n >= 0 => (60.0, Sfx::PackRise, 0.6, 1.6),
            _ => (60.0, Sfx::PackSp, 0.6, 0.8),
        }
    }
}

pub(super) fn stats_cue(changes: Vec<StatChange>) -> Cue {
    let ms = StatChange::END + StatChange::STEP * changes.len().saturating_sub(1) as f32;
    Cue::new(CueKind::Stats(changes), Duration::from_secs_f32(ms / 1000.0), None)
}

pub(super) fn stats_sounds(changes: &[StatChange]) -> Vec<TimedSound> {
    // One sound for the lot: up if any goes up.
    let mut out: Vec<TimedSound> = changes.iter().max_by_key(|c| c.sum()).map(StatChange::sound).into_iter().collect();
    out.push((900.0, Sfx::Button, 0.6, 1.0));
    out
}

/// An Equip Card and whose side it is on.
pub type Worn = (CardRef, CardId);

/// An Equip Card being equipped: its mark rides a cord to the monster and
/// becomes its badge; then what it does to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Equipped {
    pub from: CardRef,
    pub card: CardId,
    pub to: Body,
    /// What the monster was equipped with already.
    pub others: Vec<Worn>,
    pub change: Option<StatChange>,
    /// The monster can't attack for it.
    pub barred: bool,
    /// Its badge sits lower, under a doomed monster's own.
    pub low: bool,
}

impl Equipped {
    /// The mark lands on the monster.
    pub const HIT: f32 = 520.0;

    /// When what it does begins to show.
    pub fn shows(&self) -> f32 {
        if self.others.is_empty() { 640.0 } else { 560.0 }
    }

    pub fn dur(&self) -> Duration {
        let ms = match self.change {
            Some(_) => self.shows() + StatChange::END,
            None if self.barred => 1560.0,
            None => 1180.0,
        };
        Duration::from_secs_f32(ms / 1000.0)
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let mut out = vec![(140.0, Sfx::Whoosh, 0.5, 1.3), (Self::HIT - 10.0, Sfx::Equip, 1.0, 1.0)];
        if let Some(c) = &self.change {
            let (at, s, g, r) = c.sound();
            out.push((self.shows() + at, s, g, r));
        }
        out
    }
}

/// A monster turning: to another battle position, or over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turned {
    pub card: CardId,
    pub at: CardRef,
    /// In Defense Position, and face-down: before and after.
    pub was: (bool, bool),
    pub now: (bool, bool),
}

impl Turned {
    /// Between one and the next, turning together.
    pub const STEP: f32 = 60.0;

    /// Up to Defense Position: a shield closes over it.
    pub fn guards(&self) -> bool {
        !self.was.0 && self.now == (true, false)
    }

    /// To Attack Position: light runs along its edge.
    pub fn strikes(&self) -> bool {
        self.was.0 && self.now == (false, false)
    }

    fn end(&self) -> f32 {
        if self.guards() || self.strikes() { 800.0 } else { 480.0 }
    }
}

pub(super) fn turns_dur(turns: &[Turned]) -> Duration {
    let ms = turns.iter().enumerate().map(|(i, t)| t.end() + i as f32 * Turned::STEP).fold(0.0, f32::max);
    Duration::from_secs_f32(ms / 1000.0)
}

pub(super) fn turns_sounds(turns: &[Turned]) -> Vec<TimedSound> {
    let mut out = vec![(0.0, Sfx::Whoosh, 0.6, 1.0)];
    if turns.iter().any(|t| t.was.1 != t.now.1) {
        out.push((60.0, Sfx::Flip, 1.0, 1.0));
    }
    if turns.iter().any(Turned::guards) {
        out.push((240.0, Sfx::PackClank, 0.7, 1.0));
    } else if turns.iter().any(Turned::strikes) {
        out.push((240.0, Sfx::Select, 0.6, 1.0));
    }
    out
}

/// A monster changing sides, or going back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Control {
    pub from: Ghost,
    pub to: CardRef,
    /// How it lies there: Defense Position, face-down.
    pub now: (bool, bool),
    /// It goes back to its owner: the strings let go.
    pub home: bool,
    /// The zone of the card that takes it.
    pub by: Option<CardRef>,
}

impl Control {
    /// When it is set down.
    pub fn hit(&self) -> f32 {
        if self.home { 720.0 } else { 1300.0 }
    }

    pub fn dur(&self) -> Duration {
        Duration::from_secs_f32((self.hit() + 340.0) / 1000.0)
    }

    pub(super) fn jolt(&self) -> (f32, f32) {
        (self.hit(), 4.0)
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let land = (self.hit() - 20.0, Sfx::Summon, 0.8, 1.0);
        if self.home {
            return vec![(0.0, Sfx::PopIn, 0.6, 0.7), (180.0, Sfx::Whoosh, 0.7, 1.0), land];
        }
        vec![(180.0, Sfx::PackSuper, 0.7, 1.0), (660.0, Sfx::Whoosh, 0.7, 0.8), land]
    }
}

impl Fx {
    /// Show `changes` in ATK/DEF made by the last batch, each where it
    /// happened: with the Equip Card that made it, before a turn ended or a
    /// battle that counted it, else once all else has been shown (but
    /// before the card that made them leaves).
    /// `about`: whether an equip bars the monster in a zone from attacking,
    /// and whether its badge sits lower.
    pub fn push_stats(&mut self, mut changes: Vec<StatChange>, about: impl Fn(CardRef) -> (bool, bool)) {
        if self.instant {
            return;
        }
        let first = self.batch.min(self.queue.len());
        // The last Equip Card on each monster has its change.
        for cue in self.queue.iter_mut().skip(first).rev() {
            let CueKind::Equip(e) = &mut cue.kind else { continue };
            (e.barred, e.low) = about(e.to.at);
            if let Some(i) = changes.iter().position(|c| c.body.at == e.to.at) {
                e.change = Some(changes.remove(i));
            }
            cue.dur = e.dur();
        }
        if changes.is_empty() {
            return;
        }
        let clash = (first..self.queue.len()).find(|&i| matches!(self.queue[i].kind, CueKind::Clash(_)));
        if let Some(i) = self.turn_cue.filter(|&i| i <= self.queue.len()) {
            for cue in self.stats_cues(changes).into_iter().rev() {
                self.queue.insert(i, cue);
            }
            return;
        }
        let fought = clash.and_then(|i| if let CueKind::Clash(c) = &self.queue[i].kind { Some((i, c.clone())) } else { None });
        if let Some((i, c)) = fought {
            let counted = |s: &StatChange| {
                if s.body.at == c.attacker {
                    s.to[0] == c.atk
                } else if c.target.is_some_and(|t| t.0 == s.body.at) {
                    s.to[usize::from(c.defense)] == c.against
                } else {
                    !self.resolved.is_empty()
                }
            };
            let (before, after): (Vec<_>, Vec<_>) = changes.into_iter().partition(counted);
            changes = after;
            if !before.is_empty() {
                for cue in self.stats_cues(before).into_iter().rev() {
                    self.queue.insert(i, cue);
                }
            }
            if changes.is_empty() {
                return;
            }
        }
        let mut i = self.queue.len();
        while i > first
            && matches!(self.queue[i - 1].kind, CueKind::ToGrave(g) if matches!(g.at.loc, Location::SpellTrap | Location::FieldZone) && self.resolved.contains(&g.card))
        {
            i -= 1;
        }
        for cue in self.stats_cues(changes).into_iter().rev() {
            self.queue.insert(i, cue);
        }
    }

    /// What `card` at `at` shows as its ATK/DEF while a change to them
    /// plays or waits (`None`: they are as they are).
    pub fn shown_stats(&self, at: CardRef, card: CardId, now: Instant) -> Option<[i32; 2]> {
        let of = |k: &CueKind| -> Option<(StatChange, f32)> {
            let mine = |c: &StatChange| c.body.at == at && duel_core::ridden::same(c.body.card, card);
            match k {
                CueKind::Stats(cs) => cs.iter().position(mine).map(|i| (cs[i], i as f32 * StatChange::STEP)),
                CueKind::Equip(e) => e.change.filter(mine).map(|c| (c, e.shows())),
                _ => None,
            }
        };
        if let Some((c, starts)) = self.current_ms(now).and_then(|(k, ms)| of(k).map(|(c, at)| (c, ms - at))) {
            return Some(c.read(starts));
        }
        if let Some(now) = self.stamping(at, card, now) {
            return Some(now);
        }
        self.queue
            .iter()
            .find_map(|c| match &c.kind {
                CueKind::Imprint(i) => i.of(at, card).map(|(_, s)| s.change),
                k => of(k).map(|c| c.0),
            })
            .map(|c| c.from)
    }

    /// Equip Cards whose mark hasn't reached its monster.
    pub fn equips_pending(&self) -> Vec<CardRef> {
        self.active
            .iter()
            .map(|(c, _)| c)
            .chain(self.queue.iter())
            .filter_map(|c| if let CueKind::Equip(e) = &c.kind { Some(e.from) } else { None })
            .collect()
    }
}

/// What the monster at `at` in `now` is equipped with, that it was in
/// `before` too.
pub(super) fn worn(before: &[Player; 2], now: &[Player; 2], at: CardRef) -> Vec<Worn> {
    let Some(m) = now[at.player].monsters.get(at.idx).and_then(|m| m.as_ref()) else { return Vec::new() };
    let on = |f: &FieldCard| !f.tie.link && f.equipped_to.is_some_and(|t| t.uid == m.uid && t.life == m.life);
    (0..2)
        .flat_map(|p| now[p].spell_traps.iter().enumerate().map(move |(z, f)| (p, z, f)))
        .filter_map(|(p, z, f)| {
            let f = f.as_ref().filter(|f| on(f))?;
            let was = before[p].spell_traps[z].as_ref().is_some_and(|b| b.uid == f.uid && on(b));
            was.then_some((CardRef::spell_trap(p, z), f.card))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> [Player; 2] {
        let mut p = [Player::new(vec![]), Player::new(vec![])];
        p[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        p[1].monsters[2] = Some(FieldCard::new(6, Position::FaceUpAttack, 1));
        p
    }

    fn change(player: usize, zone: usize, card: CardId, atk: (i32, i32)) -> StatChange {
        StatChange { body: Body { card, at: CardRef::monster(player, zone), defense: false }, from: [atk.0, 1000], to: [atk.1, 1000], worn: false }
    }

    fn kinds(fx: &Fx) -> Vec<&'static str> {
        fx.queue
            .iter()
            .map(|c| match c.kind {
                CueKind::Stats(_) => "stats",
                CueKind::Equip(_) => "equip",
                CueKind::Turn(_) => "turn",
                CueKind::Clash(_) => "clash",
                CueKind::ToGrave(_) => "gy",
                CueKind::Banner(_) => "banner",
                CueKind::Control(_) => "control",
                _ => "other",
            })
            .collect()
    }

    #[test]
    fn an_equip_shows_what_it_does_and_the_old_atk_till_then() {
        let mut before = field();
        before[0].spell_traps[3] = Some(FieldCard::new(9, Position::FaceUpAttack, 1));
        let mut fx = Fx::new([8000, 8000]);
        let to = CardRef::monster(0, 1);
        fx.push_events(&[Event::Equip { player: 0, card: 9, to }], &before, &before);
        fx.push_stats(vec![change(0, 1, 5, (1400, 2400))], |_| (false, false));
        assert_eq!(kinds(&fx), ["equip"]);
        assert_eq!(fx.equips_pending(), [CardRef::spell_trap(0, 3)]);
        let now = Instant::now();
        assert_eq!(fx.shown_stats(to, 5, now), Some([1400, 1000]));
        assert_eq!(fx.shown_stats(to, 77, now), None, "another card there");
        fx.update(now);
        let late = now + crate::settings::scaled(Duration::from_millis(1400));
        assert_eq!(fx.shown_stats(to, 5, late), Some([2400, 1000]));
        fx.update(now + Duration::from_secs(20));
        assert_eq!(fx.shown_stats(to, 5, now + Duration::from_secs(20)), None);
        assert!(!fx.busy());
    }

    #[test]
    fn numbers_change_before_the_card_that_changed_them_leaves() {
        let mut before = field();
        before[0].spell_traps[0] = Some(FieldCard::new(9, Position::FaceUpAttack, 1));
        let mut after = before.clone();
        after[0].spell_traps[0] = None;
        after[0].graveyard.push(9.into());
        let mut fx = Fx::new([8000, 8000]);
        let events = [Event::ChainLink { player: 0, card: 9, link: 1, negated: false }, Event::SentToGrave { player: 0, card: 9 }];
        fx.push_events(&events, &before, &after);
        fx.push_stats(vec![change(0, 1, 5, (1400, 2100))], |_| (false, false));
        assert_eq!(kinds(&fx), ["stats", "gy"]);
        // One that leaves for another reason (an equip destroyed): after.
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events[1..], &before, &after);
        fx.push_stats(vec![change(0, 1, 5, (2100, 1400))], |_| (false, false));
        assert_eq!(kinds(&fx), ["gy", "stats"]);
    }

    #[test]
    fn a_boost_running_out_shows_before_the_next_turn() {
        let p = field();
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::TurnStart { player: 1, turn: 4 }], &p, &p);
        fx.push_stats(vec![change(0, 1, 5, (2100, 1400))], |_| (false, false));
        assert_eq!(kinds(&fx), ["stats", "banner"]);
    }

    #[test]
    fn monsters_turning_at_once_turn_together() {
        let before = field();
        let mut fx = Fx::new([8000, 8000]);
        let turn = |player, zone| Event::PositionChanged { player, zone, position: Position::FaceUpDefense };
        fx.push_events(&[turn(0, 1), turn(1, 2)], &before, &before);
        assert_eq!(kinds(&fx), ["turn"]);
        assert_eq!(fx.held_positions(), [(CardRef::monster(0, 1), false, false), (CardRef::monster(1, 2), false, false)]);
        let CueKind::Turn(ts) = &fx.queue[0].kind else { panic!() };
        assert!(ts.iter().all(Turned::guards));
        // The same one twice: one turn after the other.
        let back = Event::PositionChanged { player: 0, zone: 1, position: Position::FaceUpAttack };
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[turn(0, 1), back], &before, &before);
        assert_eq!(kinds(&fx), ["turn", "turn"]);
        assert!(matches!(&fx.queue[1].kind, CueKind::Turn(t) if t[0].strikes()));
    }

    #[test]
    fn a_monster_taken_stays_where_it_was_till_it_goes() {
        let before = field();
        let mut after = before.clone();
        let mut m = after[1].monsters[2].take().unwrap();
        m.owner = Some(1);
        after[0].monsters[4] = Some(m);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::ControlChanged { player: 0, card: 6, zone: 4 }], &before, &after);
        assert_eq!(kinds(&fx), ["control"]);
        assert!(matches!(fx.queue[0].kind, CueKind::Control(Control { home: false, .. })));
        assert_eq!((fx.ghosts()[0].at, fx.summon_pending()), (CardRef::monster(1, 2), vec![CardRef::monster(0, 4)]));
        fx.update(Instant::now());
        assert!(fx.ghosts().is_empty() && fx.summon_pending().is_empty(), "drawn on its way");
        // And back.
        let mut home = before.clone();
        home[1].monsters[2].as_mut().unwrap().owner = None;
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::ControlChanged { player: 1, card: 6, zone: 2 }], &after, &home);
        assert!(matches!(fx.queue[0].kind, CueKind::Control(Control { home: true, .. })));
    }
}
