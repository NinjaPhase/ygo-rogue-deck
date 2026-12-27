//! Sigils and curses as they are shown working: hexagonal medals, not
//! cards (the lab's Activations, `docs/design/ui-themes/sigil-fx.html`;
//! drawn by `scene::clash::sigil`). They come out of their owner's LP
//! plate and go back to it.

use std::path::PathBuf;

use super::*;

/// How a sigil or curse looks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Medal {
    /// Its icon's file. (A curse has none: a skull.)
    pub icon: Option<PathBuf>,
    pub name: String,
    pub owner: PlayerId,
    /// Typhoon: what it destroys goes in a whirlwind.
    pub storm: bool,
    /// An effect of its own.
    pub own: Option<Own>,
    /// A Shadow Duel's curse.
    pub curse: bool,
    /// A cursed sigil: cracked.
    pub cursed: bool,
}

/// What is shown of them.
#[derive(Debug, Clone, PartialEq)]
pub enum SigilShow {
    /// It swings out over its owner's side, turns and rings, and goes home.
    /// `link`: its place in the chain (0: none). `targets`: lines run to
    /// them and lock round them.
    Rise { link: usize, targets: Vec<CardRef> },
    /// Small, beside the LP: what happens turn after turn. `when`: which
    /// phase it was in, for those of one phase to line up.
    Dock { link: usize, when: u32 },
    /// Drawn on the mat: once per Duel.
    Brand { link: usize },
    /// A curse slams down on its victim's side.
    Crack { link: usize, targets: Vec<CardRef> },
    /// Red creeps in from the screen's edges: a curse at work every turn.
    Seep { link: usize, when: u32 },
    /// Several of one player's, lighting in turn. `links`: each one's place
    /// in the chain. `when`: as [`SigilShow::Dock`]'s. `more`: left out.
    Row { links: Vec<usize>, when: u32, more: usize },
    /// Used up: it turns to stone.
    Stone,
    /// Both players' circle their halves as the Duel starts.
    RollCall,
    /// Narrow Gate: shutters come down on both players' outer zones.
    Shut,
    /// Relic Seal: the curse chains up those of `taken` (places among the
    /// medals); `count` in all, `every` one of them or not; `more`: medals
    /// left out.
    Sealed { taken: Vec<usize>, count: usize, every: bool, more: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub struct SigilCue {
    pub show: SigilShow,
    pub medals: Vec<Medal>,
}

impl SigilCue {
    /// The most medals in a row, on a side of the roll call, and before
    /// Relic Seal: a long run has hundreds.
    pub const ROW: usize = 12;
    pub const SEAL: usize = 18;
    /// Relic Seal's skull lands; the first lock closes.
    pub const SLAM: f32 = 780.0;
    const LOCK: f32 = 1420.0;
    /// Narrow Gate's shutters hit the mat: the left ones, the right ones.
    pub const SHUTS: [f32; 2] = [640.0, 760.0];

    /// How long between two medals of a row lighting up.
    pub fn row_gap(&self) -> f32 {
        130f32.min(900.0 / self.medals.len().max(1) as f32)
    }

    /// When a row starts home.
    pub fn row_home(&self) -> f32 {
        630.0 + self.medals.len().saturating_sub(1) as f32 * self.row_gap()
    }

    /// When the lock of the `n`th sigil taken closes.
    pub fn lock(&self, n: usize) -> f32 {
        let SigilShow::Sealed { taken, every, .. } = &self.show else { return Self::LOCK };
        let gap = if *every { 115f32 } else { 190.0 };
        Self::LOCK + n as f32 * gap.min(1330.0 / taken.len().max(1) as f32)
    }

    /// When the last does, and when the chains let go.
    pub fn sealed(&self) -> (f32, f32) {
        let n = if let SigilShow::Sealed { taken, .. } = &self.show { taken.len() } else { 0 };
        let last = self.lock(n.saturating_sub(1));
        (last, last + 820.0)
    }

    pub fn end(&self) -> f32 {
        match &self.show {
            SigilShow::Rise { targets, .. } if targets.is_empty() => 1050.0,
            SigilShow::Rise { .. } | SigilShow::Stone => 1250.0,
            SigilShow::Dock { .. } => 620.0,
            SigilShow::Brand { .. } | SigilShow::Crack { .. } => 1500.0,
            SigilShow::Seep { .. } => 1100.0,
            SigilShow::Shut => 1900.0,
            SigilShow::Row { .. } => self.row_home() + self.medals.len() as f32 * 40.0 + 300.0,
            SigilShow::RollCall => {
                let most = (0..2).map(|p| self.medals.iter().filter(|m| m.owner == p).count()).max().unwrap_or(0);
                2300f32.max(2210.0 + 50.0 * most as f32)
            }
            SigilShow::Sealed { taken, .. } => self.sealed().1 + 620.0 + 25.0 * taken.len().saturating_sub(4) as f32,
        }
    }

    pub(super) fn jolts(&self) -> Vec<(f32, f32)> {
        match &self.show {
            SigilShow::Rise { .. } => vec![(300.0, 3.0)],
            SigilShow::Brand { .. } => vec![(560.0, 6.0)],
            SigilShow::Shut => vec![(Self::SHUTS[0], 9.0), (Self::SHUTS[1], 9.0)],
            SigilShow::Crack { .. } => vec![(380.0, 11.0)],
            SigilShow::Sealed { taken, .. } => {
                let locks = (0..taken.len()).map(|n| (self.lock(n), 5.0));
                [(Self::SLAM, 14.0)].into_iter().chain(locks).chain([(self.sealed().1 + 60.0, 6.0)]).collect()
            }
            _ => Vec::new(),
        }
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let mut out = match &self.show {
            SigilShow::Rise { .. } => vec![(0.0, Sfx::Whoosh, 0.6, 1.2), (280.0, Sfx::Activate, 0.8, 1.15)],
            SigilShow::Dock { .. } => vec![(90.0, Sfx::PopIn, 0.8, 1.2)],
            SigilShow::Brand { .. } => vec![(0.0, Sfx::PackArcane, 0.6, 1.2), (540.0, Sfx::Activate, 1.0, 1.0), (560.0, Sfx::PackBoom, 0.4, 1.4)],
            SigilShow::Crack { .. } => vec![(0.0, Sfx::Whoosh, 0.7, 0.7), (370.0, Sfx::PackBoom, 0.8, 0.8), (380.0, Sfx::PackClank, 0.5, 0.7)],
            SigilShow::Seep { .. } => vec![(0.0, Sfx::PackSwell, 0.5, 0.7)],
            SigilShow::Shut => vec![(0.0, Sfx::Whoosh, 0.6, 1.0), (Self::SHUTS[0], Sfx::PackClank, 1.0, 0.7), (Self::SHUTS[1], Sfx::PackClank, 1.0, 0.75), (1000.0, Sfx::Set, 0.8, 1.0)],
            SigilShow::Row { .. } => {
                let lit = (0..self.medals.len()).map(|i| (420.0 + i as f32 * self.row_gap(), Sfx::Select, 0.7, 1.0 + 0.08 * i.min(8) as f32));
                [(0.0, Sfx::Whoosh, 0.7, 1.1)].into_iter().chain(lit).collect()
            }
            SigilShow::Stone => vec![(0.0, Sfx::PopIn, 0.7, 1.0), (540.0, Sfx::RemoveCounter, 1.0, 0.7)],
            SigilShow::RollCall => vec![(0.0, Sfx::Whoosh, 0.8, 0.9), (500.0, Sfx::PackArcane, 0.5, 1.2), (1500.0, Sfx::Whoosh, 0.8, 1.2)],
            SigilShow::Sealed { taken, every, .. } => {
                let (last, go) = self.sealed();
                let mut s = vec![(0.0, Sfx::Whoosh, 0.7, 1.1), (330.0, Sfx::PackSwell, 0.6, 0.6), (770.0, Sfx::PackBoom, 1.0, 0.6)];
                if !every {
                    s.extend((0..5).map(|i| (920.0 + i as f32 * 80.0, Sfx::Select, 0.5, 0.7)));
                }
                // Lower and lower.
                for n in 0..taken.len() {
                    let low = 0.04 * n.min(6) as f32;
                    s.extend([(self.lock(n) - 90.0, Sfx::Chain, 0.9, 0.95 - low), (self.lock(n) + 130.0, Sfx::PackClank, 0.8, 0.9 - low)]);
                }
                s.extend([(last + 330.0, Sfx::PackBoom, 0.6, 0.8), (go, Sfx::Chain, 0.8, 0.6)]);
                s
            }
        };
        if !matches!(self.show, SigilShow::Row { .. }) && self.links().iter().any(|&l| l > 1) {
            out.push((330.0, Sfx::Chain, 1.0, 1.0));
        }
        if let SigilShow::Rise { targets, .. } | SigilShow::Crack { targets, .. } = &self.show
            && !targets.is_empty()
        {
            out.push((self.locks_on() + 40.0, Sfx::Target, 1.0, 1.0));
        }
        out
    }

    /// Their places in the chain (0: none).
    pub fn links(&self) -> &[usize] {
        match &self.show {
            SigilShow::Rise { link, .. } | SigilShow::Dock { link, .. } | SigilShow::Brand { link } | SigilShow::Crack { link, .. } | SigilShow::Seep { link, .. } => std::slice::from_ref(link),
            SigilShow::Row { links, .. } => links,
            SigilShow::Stone | SigilShow::RollCall | SigilShow::Shut | SigilShow::Sealed { .. } => &[],
        }
    }

    /// When the hexagons close on its targets.
    pub fn locks_on(&self) -> f32 {
        if matches!(self.show, SigilShow::Crack { .. }) { 700.0 } else { 560.0 }
    }

    fn cue(self) -> Cue {
        let dur = Duration::from_millis(self.end() as u64);
        Cue::new(CueKind::Sigil(self), dur, None)
    }
}

impl Fx {
    /// The Duel's sigils and curses, as they look.
    pub fn know_sigils(&mut self, medals: impl IntoIterator<Item = (CardId, Medal)>) {
        self.medals = medals.into_iter().collect();
    }

    /// What the sigil or curse `card` did in the events to come.
    pub fn learn_sigil(&mut self, card: CardId, does: SigilUse) {
        self.sigil_uses.insert(card, does);
    }

    /// `player`'s sigil or curse `card` works.
    pub(super) fn sigil(&mut self, player: PlayerId, card: CardId, link: usize, targets: Vec<CardRef>) {
        let medal = self.medals.get(&card).cloned().unwrap_or(Medal { owner: player, ..Medal::default() });
        let does = self.sigil_uses.get(&card).copied().unwrap_or_default();
        let free = targets.is_empty();
        let when = self.phase_no;
        let show = match does.manner {
            SigilManner::Routine if free && medal.curse => SigilShow::Seep { link, when },
            SigilManner::Routine if free => SigilShow::Dock { link, when },
            _ if medal.curse => SigilShow::Crack { link, targets },
            SigilManner::Once if targets.is_empty() => SigilShow::Brand { link },
            _ => SigilShow::Rise { link, targets },
        };
        if does.spent && !medal.curse && !self.used_up.contains(&card) {
            self.used_up.push(card);
        }
        self.queue.push_back(SigilCue { show, medals: vec![medal] }.cue());
    }

    /// This batch's cues are all queued: three or more of a player's that
    /// work in the same phase line up, with those of earlier batches not
    /// shown yet (the player orders a chain one by one), and what is used
    /// up turns to stone (not in the middle of a chain).
    pub(super) fn sigils_done(&mut self, chain_waits: bool) {
        let phase = |c: &Cue| match &c.kind {
            CueKind::Sigil(SigilCue { show: SigilShow::Dock { when, .. } | SigilShow::Seep { when, .. } | SigilShow::Row { when, .. }, medals }) => Some((*when, medals[0].owner)),
            _ => None,
        };
        let mut i = 0;
        while i < self.queue.len() {
            let Some(of) = phase(&self.queue[i]) else {
                i += 1;
                continue;
            };
            let at: Vec<usize> = (i..self.queue.len()).filter(|&j| phase(&self.queue[j]) == Some(of)).collect();
            let many: usize = at.iter().map(|&j| if let CueKind::Sigil(s) = &self.queue[j].kind { s.medals.len() } else { 0 }).sum();
            if at.len() > 1 && many >= 3 {
                let (mut medals, mut links, mut more): (Vec<Medal>, Vec<usize>, usize) = Default::default();
                for &j in at.iter().rev() {
                    if let Some(Cue { kind: CueKind::Sigil(s), .. }) = self.queue.remove(j) {
                        links.splice(0..0, s.links().iter().copied());
                        medals.splice(0..0, s.medals);
                        if let SigilShow::Row { more: m, .. } = s.show {
                            more += m;
                        }
                    }
                }
                // Where the places after them are now.
                let moved = |t: usize| t - at.iter().filter(|&&j| j < t).count() + usize::from(i < t);
                self.turn_cue = self.turn_cue.map(moved);
                self.batch = moved(self.batch);
                more += medals.len().saturating_sub(SigilCue::ROW);
                medals.truncate(SigilCue::ROW);
                links.truncate(SigilCue::ROW);
                self.queue.insert(i, SigilCue { show: SigilShow::Row { links, when: of.0, more }, medals }.cue());
            }
            i += 1;
        }
        if chain_waits {
            return;
        }
        for card in std::mem::take(&mut self.used_up) {
            if let Some(m) = self.medals.get(&card).cloned() {
                self.queue.push_back(SigilCue { show: SigilShow::Stone, medals: vec![m] }.cue());
            }
        }
    }

    /// The Duel starts, before anything else in it: both players' sigils
    /// and curses are shown. `sealed`: which of the human's Relic Seal
    /// negates (places in `yours`), and that curse.
    pub fn roll_call(&mut self, yours: Vec<Medal>, theirs: Vec<Medal>, sealed: Option<(Vec<usize>, Medal)>, shut: bool) {
        if self.instant {
            return;
        }
        let some = |mut m: Vec<Medal>| {
            m.truncate(SigilCue::ROW);
            m
        };
        let mut cues = Vec::new();
        match sealed.filter(|(taken, _)| !taken.is_empty()) {
            // Yours come out for the seal.
            Some((mut taken, curse)) => {
                let theirs: Vec<Medal> = theirs.into_iter().filter(|m| *m != curse).collect();
                cues.push(SigilCue { show: SigilShow::RollCall, medals: some(theirs) });
                let (count, every) = (taken.len(), taken.len() == yours.len());
                taken.retain(|&i| i < SigilCue::SEAL);
                let more = yours.len().saturating_sub(SigilCue::SEAL);
                let mut medals = yours;
                medals.truncate(SigilCue::SEAL);
                cues.push(SigilCue { show: SigilShow::Sealed { taken, count, every, more }, medals });
            }
            None => cues.push(SigilCue { show: SigilShow::RollCall, medals: some(yours).into_iter().chain(some(theirs)).collect() }),
        }
        cues.retain(|c| !c.medals.is_empty());
        cues.extend(self.medals.values().find(|m| shut && m.is(Own::Shutters)).map(|m| SigilCue { show: SigilShow::Shut, medals: vec![m.clone()] }));
        for (i, c) in cues.into_iter().enumerate() {
            self.queue.insert(i, c.cue());
            self.batch += 1;
            self.turn_cue = self.turn_cue.map(|t| t + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: CardId = duel_core::SIGIL_ID_BASE;

    fn medal(owner: PlayerId, n: u32) -> Medal {
        Medal { name: format!("S{n}"), owner, ..Medal::default() }
    }

    /// Those with ids 0-7 are the human's, 8 a curse of the opponent's.
    fn fx(uses: &[(u32, SigilManner, bool)]) -> Fx {
        let mut fx = Fx::new([8000, 8000]);
        fx.know_sigils((0..8).map(|n| (BASE + n, medal(0, n))).chain([(BASE + 8, Medal { curse: true, ..medal(1, 8) })]));
        for &(n, manner, spent) in uses {
            fx.learn_sigil(BASE + n, SigilUse { manner, spent });
        }
        fx
    }

    fn push(fx: &mut Fx, events: &[Event]) {
        let p = [Player::new(vec![]), Player::new(vec![])];
        fx.push_events(events, &p, &p);
    }

    fn shows(fx: &Fx) -> Vec<(SigilShow, usize)> {
        fx.queue.iter().filter_map(|c| if let CueKind::Sigil(s) = &c.kind { Some((s.show.clone(), s.medals.len())) } else { None }).collect()
    }

    fn applied(n: u32) -> Event {
        Event::SigilApplied { player: usize::from(n == 8), card: BASE + n }
    }

    #[test]
    fn each_is_shown_the_way_it_works() {
        use SigilManner::*;
        let mut fx = fx(&[(0, Answer, false), (1, Routine, false), (2, Once, false), (8, Routine, false)]);
        push(&mut fx, &[applied(0), applied(1), applied(2), applied(8)]);
        fx.learn_sigil(BASE + 8, SigilUse::default());
        push(&mut fx, &[applied(8)]);
        let shown: Vec<SigilShow> = shows(&fx).into_iter().map(|s| s.0).collect();
        assert_eq!(
            shown,
            vec![SigilShow::Rise { link: 0, targets: vec![] }, SigilShow::Dock { link: 0, when: 0 }, SigilShow::Brand { link: 0 }, SigilShow::Seep { link: 0, when: 0 }, SigilShow::Crack { link: 0, targets: vec![] }]
        );
    }

    #[test]
    fn three_in_one_phase_line_up_before_what_they_do() {
        let routine: Vec<_> = (0..5).map(|n| (n, SigilManner::Routine, false)).collect();
        let lp = |lp| Event::LpChanged { player: 0, delta: 200, lp, battle: false, burn: false };
        let standby = Event::PhaseChanged { player: 0, phase: Phase::Standby };
        let mut fx = fx(&routine);
        push(&mut fx, &[applied(3), applied(4), standby, applied(0), lp(8200), applied(1), lp(8400), applied(2)]);
        assert_eq!(shows(&fx), vec![(SigilShow::Dock { link: 0, when: 0 }, 1), (SigilShow::Dock { link: 0, when: 0 }, 1), (SigilShow::Row { links: vec![0; 3], when: 1, more: 0 }, 3)]);
        let CueKind::Sigil(row) = &fx.queue.iter().rev().find(|c| matches!(c.kind, CueKind::Sigil(_))).unwrap().kind else { panic!() };
        assert_eq!(row.medals.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["S0", "S1", "S2"], "in order");
        assert!(matches!(fx.queue.back().unwrap().kind, CueKind::Life(_)), "then their effects");
    }

    #[test]
    fn those_on_one_chain_line_up_with_their_numbers() {
        let mut fx = fx(&(0..3).map(|n| (n, SigilManner::Routine, false)).collect::<Vec<_>>());
        let on = |n: u32| Event::Activate { player: 0, card: BASE + n, targets: vec![], link: n as usize + 1, from: None };
        push(&mut fx, &[on(0), on(1), on(2)]);
        assert_eq!(shows(&fx), vec![(SigilShow::Row { links: vec![1, 2, 3], when: 0, more: 0 }, 3)]);
    }

    #[test]
    fn those_ordered_one_by_one_join_the_ones_still_waiting() {
        let mut fx = fx(&(0..4).map(|n| (n, SigilManner::Routine, false)).collect::<Vec<_>>());
        for n in 0..4 {
            push(&mut fx, &[Event::Activate { player: 0, card: BASE + n, targets: vec![], link: n as usize + 1, from: None }]);
        }
        assert_eq!(shows(&fx), vec![(SigilShow::Row { links: vec![1, 2, 3, 4], when: 0, more: 0 }, 4)]);
        assert_eq!(fx.batch, 1, "the last was the batch's only cue");
    }

    #[test]
    fn a_sigil_used_up_turns_to_stone_once_the_chain_is_done() {
        let mut fx = fx(&[(0, SigilManner::Once, true)]);
        push(&mut fx, &[Event::Activate { player: 0, card: BASE, targets: vec![], link: 1, from: None }]);
        assert_eq!(shows(&fx), vec![(SigilShow::Brand { link: 1 }, 1)]);
        push(&mut fx, &[Event::ChainLink { player: 0, card: BASE, link: 1, negated: false }]);
        assert_eq!(shows(&fx).last(), Some(&(SigilShow::Stone, 1)));
        push(&mut fx, &[]);
        assert_eq!(shows(&fx).len(), 2, "once");
    }

    #[test]
    fn the_roll_call_comes_first_and_relic_seal_takes_yours_out_of_it() {
        let curse = Medal { curse: true, name: "Relic Seal".into(), ..medal(1, 0) };
        let mine: Vec<Medal> = (0..40).map(|n| medal(0, n)).collect();
        let mut fx = fx(&[]);
        push(&mut fx, &[Event::TurnStart { turn: 1, player: 0 }]);
        fx.roll_call(mine.clone(), vec![curse.clone()], None, false);
        assert_eq!(shows(&fx), vec![(SigilShow::RollCall, SigilCue::ROW + 1)]);
        assert!(matches!(fx.queue[1].kind, CueKind::Banner(_)));

        let mut fx = Fx::new([8000, 8000]);
        fx.roll_call(mine, vec![curse.clone()], Some(((0..40).step_by(2).collect(), curse)), false);
        assert_eq!(shows(&fx), vec![(SigilShow::Sealed { taken: (0..18).step_by(2).collect(), count: 20, every: false, more: 22 }, 18)]);
        assert!(fx.queue[0].dur < Duration::from_secs(5), "{:?}", fx.queue[0].dur);
    }
}
