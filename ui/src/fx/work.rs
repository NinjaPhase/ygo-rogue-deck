//! What sigils and curses do, as it is shown: their medals do it (the lab's
//! "What it does", `docs/design/ui-themes/sigil-fx.html`; drawn by
//! `scene::clash::work`). Damage, LP gained, what is destroyed and Special
//! Summons are the cards' own cues with a medal in them ([`Life::sigil`],
//! [`Ruin::sigil`], [`Summon::sigil`]); here are the two only sigils have.

use super::*;

/// A monster whose ATK or DEF sigils change, and those that do.
#[derive(Debug, Clone, PartialEq)]
pub struct Stamped {
    pub change: StatChange,
    pub medals: Vec<Medal>,
    /// Left out of `medals`.
    pub more: usize,
}

/// Monsters stamped by sigils one after another, then their numbers climb.
#[derive(Debug, Clone, PartialEq)]
pub struct Imprint {
    pub on: Vec<Stamped>,
    /// What one of them shows first.
    pub first: Option<Prelude>,
}

impl Imprint {
    /// The most medals on one monster.
    pub const MOST: usize = 5;
    /// Between one medal and the next, and when the first is down.
    pub const GAP: f32 = 110.0;
    pub const DOWN: f32 = 250.0;

    /// When the stamping begins.
    pub fn lead(&self) -> f32 {
        self.first.as_ref().map_or(0.0, Prelude::lead)
    }

    /// When the numbers of the `i`th climb: all is stamped by then.
    pub fn climbs(&self, i: usize) -> f32 {
        self.lead() + i as f32 * StatChange::STEP + 240.0 + self.on[i].medals.len() as f32 * Self::GAP
    }

    pub fn end(&self) -> f32 {
        (0..self.on.len()).map(|i| self.climbs(i) + 770.0).fold(0.0, f32::max)
    }

    pub(super) fn of(&self, at: CardRef, card: CardId) -> Option<(usize, &Stamped)> {
        self.on.iter().enumerate().find(|(_, s)| s.change.body.at == at && duel_core::ridden::same(s.change.body.card, card))
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        // The first one's; the rest go with it.
        let Some(s) = self.on.first() else { return Vec::new() };
        let mut out: Vec<TimedSound> = (0..s.medals.len()).map(|n| (self.lead() + Self::DOWN - 10.0 + n as f32 * Self::GAP, Sfx::Select, 0.9, 1.0 + 0.12 * n as f32)).collect();
        let (_, sfx, gain, rate) = s.change.sound();
        out.push((self.climbs(0), sfx, gain, rate));
        out.extend(self.first.iter().flat_map(Prelude::sounds));
        out
    }

    fn cue(self) -> Cue {
        let dur = Duration::from_secs_f32(self.end() / 1000.0);
        Cue::new(CueKind::Imprint(self), dur, None)
    }
}

/// Cards from the Deck to the hand: the medal finds them there, they stand
/// up to be read, then fly.
#[derive(Debug, Clone, PartialEq)]
pub struct Fetch {
    pub medal: Medal,
    /// Each one's `from` is the Deck, with its place in the row as the index.
    pub cards: Vec<Drawn>,
}

impl Fetch {
    /// The light sweeps the Deck from then to then.
    pub const SCANS: (f32, f32) = (320.0, 680.0);

    /// It is no search of the Deck: a page of light out of the circle.
    pub fn page(&self) -> bool {
        self.medal.is(Own::Circle)
    }

    /// When card `i` slides out, and when it flies.
    pub fn slides(&self, i: usize) -> f32 {
        let first = if self.page() { 100.0 } else { 680.0 };
        first + i as f32 * 160.0
    }

    pub fn flies(&self, i: usize) -> f32 {
        self.slides(self.cards.len() - 1) + 470.0 + i as f32 * 100.0
    }

    pub fn end(&self) -> f32 {
        self.flies(self.cards.len() - 1) + 480.0
    }

    pub(super) fn leave(&self) -> Vec<(f32, Drawn)> {
        self.cards.iter().enumerate().map(|(i, &d)| (self.flies(i), d)).collect()
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let mut out = if self.page() { vec![(0.0, Sfx::Reveal, 0.7, 1.0)] } else { vec![(0.0, Sfx::Whoosh, 0.6, 1.2), (300.0, Sfx::Target, 0.6, 1.3)] };
        for i in 0..self.cards.len() {
            out.extend([(self.slides(i) + 20.0, Sfx::PopIn, 1.0, 1.0), (self.flies(i), Sfx::Draw, 1.0, 1.0)]);
        }
        out
    }
}

impl Fx {
    /// The medal of the sigil or curse whose effect it is now.
    pub(super) fn at_work(&self) -> Option<Medal> {
        self.cause.and_then(|c| self.medals.get(&c.0)).cloned()
    }

    /// `cue` is a sigil coming out with nothing to say but its name, and
    /// what plays next is its effect, which begins with its medal coming
    /// out: that shows it activating.
    pub(super) fn shows_itself(&mut self, cue: &Cue) -> bool {
        let CueKind::Sigil(s) = &cue.kind else { return false };
        let link = match &s.show {
            SigilShow::Rise { link, targets } if targets.is_empty() => *link,
            SigilShow::Dock { link, .. } => *link,
            _ => return false,
        };
        let next = self.queue.front().and_then(|c| match &c.kind {
            CueKind::Life(l) => l.sigil.as_ref(),
            CueKind::Ruin(r) => r.sigil.as_ref(),
            CueKind::Summon(s) => s.sigil.as_ref(),
            CueKind::Fetch(f) => Some(&f.medal),
            CueKind::Stamp(s) => s.sigil.as_ref(),
            _ => None,
        });
        if link > 1 || next != s.medals.first() {
            return false;
        }
        if link == 1 {
            self.shown.clear();
        }
        true
    }

    /// `card` from the Deck to `player`'s hand, if a sigil does it.
    pub(super) fn fetch(&mut self, player: PlayerId, card: CardId, nth: usize) -> bool {
        let Some(medal) = self.at_work() else { return false };
        let first = self.batch.min(self.queue.len());
        let i = self.queue.len().checked_sub(1).filter(|&i| i >= first);
        let with = i.and_then(|i| match &mut self.queue[i] {
            Cue { kind: CueKind::Fetch(f), dur, .. } if f.medal == medal && f.cards.iter().all(|d| d.player == player) => Some((f, dur)),
            _ => None,
        });
        // (Held up: over the circle, not beside the Deck.)
        let aloft = medal.is(Own::Circle);
        let drawn = |n: usize| {
            let at = CardRef::new(player, Location::Deck, n);
            Drawn { player, card, nth, from: Some(Ghost { aloft, ..Ghost::new(card, at, at) }) }
        };
        match with {
            Some((f, dur)) => {
                f.cards.push(drawn(f.cards.len()));
                *dur = Duration::from_secs_f32(f.end() / 1000.0);
            }
            None => {
                let f = Fetch { medal, cards: vec![drawn(0)] };
                let dur = Duration::from_secs_f32(f.end() / 1000.0);
                self.queue.push_back(Cue::new(CueKind::Fetch(f), dur, None));
            }
        }
        true
    }

    /// The sigils that make each monster's ATK or DEF change, for the
    /// changes to come ([`Fx::push_stats`], [`Fx::push_arrived`]).
    pub fn learn_boosts(&mut self, stamps: Vec<(CardRef, Vec<CardId>)>) {
        self.stamps = stamps;
    }

    fn stamped(&self, change: StatChange) -> Result<Stamped, StatChange> {
        let known = self.stamps.iter().find(|s| s.0 == change.body.at).map(|s| s.1.clone());
        // Or the one sigil whose effect it was, and no card's.
        let one = || self.acted.first().filter(|&&c| self.acted.iter().chain(&self.resolved).all(|&x| x == c)).map(|&c| vec![c]);
        let mut medals: Vec<Medal> = known.or_else(one).unwrap_or_default().iter().filter_map(|c| self.medals.get(c).cloned()).collect();
        if medals.is_empty() {
            return Err(change);
        }
        let more = medals.len().saturating_sub(Imprint::MOST);
        medals.truncate(Imprint::MOST);
        Ok(Stamped { change, medals, more })
    }

    /// The cues for `changes`: those by cards, then those by sigils.
    pub(super) fn stats_cues(&mut self, changes: Vec<StatChange>) -> Vec<Cue> {
        let (mut on, mut rest) = (Vec::new(), Vec::new());
        for c in changes {
            match self.stamped(c) {
                Ok(s) => on.push(s),
                Err(c) => rest.push(c),
            }
        }
        let mut out = Vec::new();
        if !rest.is_empty() {
            out.push(alter::stats_cue(rest));
        }
        if !on.is_empty() {
            let first = self.prelude(&on);
            out.push(Imprint { on, first }.cue());
        }
        out
    }

    /// Monsters that came onto the field, or turned face-up, in the last
    /// batch: from what they would be with no sigils to what they are. It
    /// plays once the last of them is there.
    pub fn push_arrived(&mut self, arrived: Vec<StatChange>) {
        let on: Vec<Stamped> = arrived.into_iter().filter_map(|c| self.stamped(c).ok()).collect();
        if self.instant || on.is_empty() {
            return;
        }
        let comes = |c: &Cue| {
            let here = |r: CardRef| on.iter().any(|s| s.change.body.at == r);
            match &c.kind {
                CueKind::Summon(s) => s.cards.iter().any(|c| here(c.at)),
                CueKind::Turn(ts) => ts.iter().any(|t| here(t.at)),
                CueKind::Control(c) => here(c.to),
                CueKind::Showcase { at: Some(at), .. } => here(*at),
                _ => false,
            }
        };
        let first = self.batch.min(self.queue.len());
        let i = (first..self.queue.len()).rev().find(|&i| comes(&self.queue[i])).map_or(self.queue.len(), |i| i + 1);
        let first = self.prelude(&on);
        self.queue.insert(i, Imprint { on, first }.cue());
        self.turn_cue = self.turn_cue.map(|t| if i <= t { t + 1 } else { t });
    }

    /// ATK and DEF of the monster at `at` as they read while sigils stamp
    /// it.
    pub(super) fn stamping(&self, at: CardRef, card: CardId, now: Instant) -> Option<[i32; 2]> {
        let (CueKind::Imprint(imp), ms) = self.current_ms(now)? else { return None };
        let (i, s) = imp.of(at, card)?;
        let k = 1.0 - (1.0 - ((ms - imp.climbs(i)) / 380.0).clamp(0.0, 1.0)).powi(3);
        Some([0, 1].map(|j| match (s.change.from[j], s.change.to[j]) {
            (_, to) if k >= 1.0 => to,
            (from, to) => ((from as f32 + (to - from) as f32 * k) / 10.0).round() as i32 * 10,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: CardId = duel_core::SIGIL_ID_BASE;

    fn medal(n: u32) -> Medal {
        Medal { name: format!("S{n}"), ..Medal::default() }
    }

    fn fx() -> Fx {
        let mut fx = Fx::new([8000, 8000]);
        fx.know_sigils((0..8).map(|n| (S + n, medal(n))));
        for n in 0..8 {
            fx.learn_sigil(S + n, SigilUse::default());
        }
        fx
    }

    fn players() -> [Player; 2] {
        [Player::new(vec![]), Player::new(vec![])]
    }

    fn applied(n: u32) -> Event {
        Event::SigilApplied { player: 0, card: S + n }
    }

    /// The cues as they come up to play, by name.
    fn played(fx: &mut Fx) -> Vec<&'static str> {
        let (mut out, mut now) = (Vec::new(), Instant::now());
        while fx.busy() {
            fx.update(now);
            if let Some((k, _)) = fx.current(now) {
                out.push(match k {
                    CueKind::Sigil(_) => "sigil",
                    CueKind::Life(l) if l.sigil.is_some() => "medal: LP",
                    CueKind::Life(_) => "LP",
                    CueKind::Ruin(r) if r.sigil.is_some() => "medal: destroys",
                    CueKind::Ruin(_) => "destroys",
                    CueKind::Summon(s) if s.sigil.is_some() => "medal: Summon",
                    CueKind::Summon(_) => "Summon",
                    CueKind::Fetch(_) => "fetch",
                    CueKind::Imprint(_) => "imprint",
                    CueKind::Stats(_) => "stats",
                    _ => "other",
                });
            }
            now += Duration::from_secs(20);
        }
        out
    }

    fn up(card: CardId) -> Option<FieldCard> {
        Some(FieldCard::new(card, Position::FaceUpAttack, 1))
    }

    fn change(z: usize, from: i32, to: i32) -> StatChange {
        StatChange { body: Body { card: 9, at: CardRef::monster(0, z), defense: false }, from: [from, 1000], to: [to, 1000], worn: false }
    }

    #[test]
    fn its_medal_does_it_and_comes_out_once() {
        let lp = |player, delta: i32| Event::LpChanged { player, delta, lp: 8000 + delta, battle: false, burn: delta < 0 };
        let mut fx = fx();
        fx.push_events(&[applied(0), lp(1, -200)], &players(), &players());
        assert_eq!(played(&mut fx), ["medal: LP"]);
        // Something between them: both are shown.
        let on = Event::Activate { player: 0, card: S, targets: vec![], link: 1, from: None };
        fx.push_events(&[on], &players(), &players());
        assert_eq!(played(&mut fx), ["sigil"]);
        fx.push_events(&[Event::ChainLink { player: 0, card: S, link: 1, negated: false }, lp(0, 200)], &players(), &players());
        assert_eq!(played(&mut fx), ["medal: LP"]);
        // What a card does is no sigil's.
        fx.push_events(&[Event::ChainLink { player: 0, card: 5, link: 1, negated: false }, lp(0, 200)], &players(), &players());
        assert_eq!(played(&mut fx), ["LP"]);
    }

    #[test]
    fn a_sigil_amid_a_cards_effect_leaves_the_rest_to_the_card() {
        let lp = |player| Event::LpChanged { player, delta: -300, lp: 7700, battle: false, burn: true };
        let mut fx = fx();
        fx.push_events(&[Event::ChainLink { player: 0, card: 5, link: 1, negated: false }, applied(1), lp(1), lp(0)], &players(), &players());
        assert_eq!(played(&mut fx), ["medal: LP", "LP"]);
    }

    #[test]
    fn it_becomes_the_monster_or_breaks_into_tokens() {
        let mut after = players();
        after[0].monsters[1] = up(9);
        after[0].monsters[2] = up(9);
        let to = |zone| Event::SpecialSummon { player: 0, card: 9, zone };
        let mut fx = fx();
        fx.push_events(&[applied(0), to(1), to(2)], &players(), &after);
        let how = |fx: &Fx| fx.queue.iter().find_map(|c| if let CueKind::Summon(s) = &c.kind { Some((s.how, s.cards.len(), s.hit())) } else { None });
        assert_eq!(how(&fx), Some((Arrive::Become, 2, 640.0)));
        fx.mark_tokens(|c| c == 9);
        assert_eq!(how(&fx), Some((Arrive::Token, 2, Summon::LUMPS + 260.0)));
        assert_eq!(played(&mut fx), ["medal: Summon"]);
    }

    #[test]
    fn it_flies_through_each_card_in_turn_but_a_typhoon_is_a_whirlwind() {
        let mut before = players();
        before[1].monsters[0] = up(9);
        before[1].spell_traps[2] = up(10);
        let gone = |card| Event::Destroyed { player: 1, card, battle: false };
        for storm in [false, true] {
            let mut fx = fx();
            fx.know_sigils([(S, Medal { storm, ..medal(0) })]);
            fx.push_events(&[applied(0), gone(9), gone(10)], &before, &players());
            let r = fx.queue.iter().find_map(|c| if let CueKind::Ruin(r) = &c.kind { Some(r.clone()) } else { None }).unwrap();
            let path = r.path();
            if storm {
                assert!(path.is_empty() && r.cards[1].how == How::Twist);
            } else {
                assert_eq!(path, vec![(Ruin::THROUGH, CardRef::monster(1, 0)), (Ruin::THROUGH + 110.0, CardRef::spell_trap(1, 2))]);
            }
        }
    }

    #[test]
    fn cards_from_the_deck_wait_there_till_they_fly() {
        let mut before = players();
        before[0].deck.extend([7, 8].map(duel_core::pile::Card::from));
        let mut after = players();
        after[0].hand.extend([7, 8].map(duel_core::pile::Card::from));
        let to = |card| Event::AddedToHand { player: 0, card };
        let mut fx = fx();
        fx.push_events(&[applied(0), to(7), to(8)], &before, &after);
        assert_eq!(fx.draw_pending(0), vec![(7, 0), (8, 0)]);
        let t0 = Instant::now();
        fx.update(t0);
        assert_eq!(fx.draw_pending(0), vec![(7, 0), (8, 0)]);
        let Some((CueKind::Fetch(f), _)) = fx.current(t0) else { panic!() };
        let end = t0 + crate::settings::scaled(Duration::from_secs_f32(f.flies(0) / 1000.0 + 0.01));
        fx.update(end);
        assert_eq!(fx.draw_pending(0), vec![(8, 0)]);
        assert_eq!(fx.take_draws().iter().map(|d| d.card).collect::<Vec<_>>(), vec![7]);
        // A card that searches draws it, as ever.
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::ChainLink { player: 0, card: 5, link: 1, negated: false }, to(7)], &before, &after);
        assert!(matches!(fx.queue[0].kind, CueKind::Draw(_)));
    }

    #[test]
    fn a_monster_arrives_without_its_sigils_and_is_stamped() {
        let mut after = players();
        after[0].monsters[1] = up(9);
        let mut fx = fx();
        let events = [Event::Summon { player: 0, card: 9, zone: 1, set: false }, Event::PhaseChanged { player: 0, phase: Phase::Battle }];
        fx.push_events(&events, &players(), &after);
        let at = CardRef::monster(0, 1);
        fx.learn_boosts(vec![(at, (0..7).map(|n| S + n).collect())]);
        fx.push_arrived(vec![change(1, 1000, 1400)]);
        let CueKind::Imprint(imp) = &fx.queue[1].kind else { panic!("{:?}", fx.queue) };
        assert_eq!((imp.on[0].medals.len(), imp.on[0].more), (5, 2));
        assert_eq!(fx.shown_stats(at, 9, Instant::now()), Some([1000, 1000]));
        assert_eq!(played(&mut fx), ["Summon", "imprint", "other"]);
        assert_eq!(fx.shown_stats(at, 9, Instant::now()), None);
    }

    #[test]
    fn a_change_by_a_card_has_no_stamp() {
        let field = players();
        let mut fx = fx();
        fx.push_events(&[Event::ChainLink { player: 0, card: 5, link: 1, negated: false }], &field, &field);
        fx.push_stats(vec![change(1, 1000, 1400)], |_| (false, false));
        fx.push_events(&[applied(0)], &field, &field);
        fx.push_stats(vec![change(2, 1000, 1400)], |_| (false, false));
        assert_eq!(played(&mut fx), ["stats", "sigil", "imprint"]);
    }
}
