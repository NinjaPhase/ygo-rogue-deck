//! Cards on their way between the field, the hands and the piles, as they
//! are shown (the mockup's Sink, Flick and sink, Erased, Shuffle, Spring and
//! Arc, see `docs/design/ui-themes/card-fx.html`; drawn by
//! `scene::clash::travel`). Those that go one after another share one cue,
//! and one opening of the Graveyard. A revived card is a Summon
//! ([`Arrive::Revive`]).

use super::*;

/// The way a card goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// To the GY from the field or the Deck: over to it, and pulled down.
    Sink,
    /// From the hand: flicked out, turning over, then the same.
    Flick,
    /// Banished: it turns to a negative of itself and is wiped away.
    Erase,
    /// Back to the Deck or Extra Deck, turning face-down.
    Return,
    /// From the field to the hand: thrown back by a spring.
    Spring,
    /// From a pile to the hand: up out of it, then over.
    Raise,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Traveller {
    pub ghost: Ghost,
    pub way: Way,
    /// Its flight to the hand.
    drawn: Option<Drawn>,
}

/// Cards going together. Moments are in ms of each one's own motion, which
/// begins at [`Travel::starts`].
#[derive(Debug, Clone, PartialEq)]
pub struct Travel {
    pub cards: Vec<Traveller>,
}

/// How long a shuffle lasts.
pub const SHUFFLE: Duration = Duration::from_millis(800);

pub(super) fn shuffle_sounds() -> Vec<TimedSound> {
    vec![(0.0, Sfx::Shuffle, 1.0, 1.0)]
}

impl Travel {
    /// It is over the open Graveyard; it is gone into it.
    pub const OVER: f32 = 390.0;
    pub const GONE: f32 = 680.0;
    /// A banished card turns negative, and is wiped from then to then.
    pub const TURNS: f32 = 120.0;
    pub const WIPE: (f32, f32) = (300.0, 740.0);
    /// It is in the Deck.
    pub const IN: f32 = 440.0;
    /// The spring throws it.
    pub const THROWN: f32 = 260.0;
    /// Up out of the pile, it sets off for the hand.
    pub const RAISED: f32 = 520.0;

    #[cfg(test)]
    pub fn of(ghosts: &[Ghost]) -> Self {
        Self { cards: ghosts.iter().filter_map(|&g| traveller(&CueKind::ToGrave(g))).collect() }
    }

    #[cfg(test)]
    pub fn to_hand(ghosts: &[Ghost]) -> Self {
        let drawn = |g: &Ghost| CueKind::Draw(Drawn { player: g.at.player, card: g.card, nth: 0, from: Some(*g) });
        Self { cards: ghosts.iter().filter_map(|g| traveller(&drawn(g))).collect() }
    }

    /// Whether two ways can share a cue.
    fn kind(way: Way) -> u8 {
        match way {
            Way::Sink | Way::Flick => 0,
            Way::Erase => 1,
            Way::Return => 2,
            Way::Spring | Way::Raise => 3,
        }
    }

    /// When card `i` sets off: each pile's one just after another, both
    /// players' at once. Many go quicker.
    pub fn starts(&self, i: usize) -> f32 {
        let c = &self.cards[i];
        // Those wiped from one place wait for each other.
        let lane = |c: &Traveller| if matches!(c.way, Way::Spring | Way::Raise) { c.drawn.map_or(0, |d| d.player) } else { c.ghost.to.player };
        let same = |x: &&Traveller| lane(x) == lane(c);
        let n = self.cards[..i].iter().filter(same).count() as f32;
        let all = self.cards.iter().filter(same).count() as f32;
        let step = match c.way {
            Way::Flick => 130.0,
            Way::Erase if !on_field(c.ghost.at) => 220.0,
            Way::Erase => 120.0,
            _ => 100.0,
        };
        n * f32::min(step, 800.0 / all)
    }

    /// The openings of the GYs (or of the piles cards rise from): which
    /// pile, and from when to when it is open.
    pub fn openings(&self) -> Vec<(CardRef, f32, f32)> {
        let mut out: Vec<(CardRef, f32, f32)> = Vec::new();
        for (i, c) in self.cards.iter().enumerate() {
            let t = self.starts(i);
            let (pile, from, to) = match c.way {
                Way::Sink | Way::Flick => (c.ghost.to, t + 140.0, t + Self::GONE),
                Way::Raise => (c.ghost.at, t, t + 480.0),
                _ => continue,
            };
            match out.iter_mut().find(|o| o.0 == pile) {
                Some(o) => (o.1, o.2) = (o.1.min(from), o.2.max(to)),
                None => out.push((pile, from, to)),
            }
        }
        out
    }

    pub fn dur(&self) -> Duration {
        let end = |i: usize| {
            self.starts(i)
                + match self.cards[i].way {
                    Way::Sink | Way::Flick => Self::GONE + 200.0,
                    Way::Erase => 980.0,
                    Way::Return => Self::IN + 40.0,
                    Way::Spring => 640.0,
                    Way::Raise => 800.0,
                }
        };
        Duration::from_secs_f32((0..self.cards.len()).map(end).fold(0.0, f32::max) / 1000.0)
    }

    /// The cards going to `pile` that aren't on it yet, `ms` in: a GY shows
    /// what it took as it closes.
    pub(super) fn pending(&self, pile: CardRef, ms: f32) -> Vec<CardId> {
        let closes = self.openings().iter().find(|o| o.0 == pile).map(|o| o.2);
        (0..self.cards.len())
            .filter(|&i| self.cards[i].ghost.to == pile && self.cards[i].drawn.is_none())
            .filter(|&i| ms < closes.unwrap_or(self.starts(i) + Self::WIPE.1))
            .map(|i| self.cards[i].ghost.card)
            .collect()
    }

    /// When each card leaves where it was, and when each sets off for the
    /// hand.
    #[allow(clippy::type_complexity)]
    pub(super) fn leave(&self) -> (Vec<(f32, Ghost)>, Vec<(f32, Drawn)>) {
        let all = || self.cards.iter().enumerate().map(|(i, c)| (self.starts(i), c));
        (
            all().filter(|(_, c)| c.drawn.is_none()).map(|(t, c)| (t, c.ghost)).collect(),
            all().filter_map(|(t, c)| Some((t + if c.way == Way::Spring { Self::THROWN } else { Self::RAISED }, c.drawn?))).collect(),
        )
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        let mut out: Vec<TimedSound> = Vec::new();
        for (i, c) in self.cards.iter().enumerate() {
            let t = self.starts(i);
            // The first is heard best; both players' at once, once.
            if self.cards[..i].iter().enumerate().any(|(j, x)| x.way == c.way && (self.starts(j) - t).abs() < 1.0) {
                continue;
            }
            let (gain, rate) = if i == 0 { (1.0, 1.0) } else { (0.55, 1.0 + 0.05 * (i % 5) as f32) };
            let one: &[TimedSound] = match c.way {
                Way::Sink => &[(0.0, Sfx::Whoosh, 0.5, 1.0), (Self::OVER, Sfx::CardDrop, 0.9, 1.0)],
                Way::Flick => &[(0.0, Sfx::Whoosh, 0.6, 1.3), (Self::GONE - 60.0, Sfx::CardDrop, 0.8, 1.0)],
                Way::Erase => &[(0.0, Sfx::Button, 0.7, 1.0), (Self::WIPE.0 - 20.0, Sfx::Banished, 1.0, 1.0)],
                Way::Return => &[(0.0, Sfx::Whoosh, 0.5, 1.0), (Self::IN - 20.0, Sfx::Set, 1.0, 1.0)],
                Way::Spring => &[(Self::THROWN, Sfx::Whoosh, 1.0, 1.2)],
                Way::Raise => &[(0.0, Sfx::PopIn, 0.7, 1.0), (Self::RAISED + 300.0, Sfx::Draw, 1.0, 1.0)],
            };
            out.extend(one.iter().map(|&(at, s, g, r)| (t + at, s, g * gain, r * rate)));
        }
        out
    }
}

pub(super) fn on_field(r: CardRef) -> bool {
    matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone)
}

fn traveller(cue: &CueKind) -> Option<Traveller> {
    let (ghost, way, drawn) = match *cue {
        CueKind::ToGrave(g) => {
            let way = match g.to.loc {
                Location::Banished => Way::Erase,
                Location::Deck | Location::Extra => Way::Return,
                _ if g.at.loc == Location::Hand => Way::Flick,
                _ => Way::Sink,
            };
            (g, way, None)
        }
        CueKind::Draw(d) => {
            let g = d.from?;
            (g, if on_field(g.at) { Way::Spring } else { Way::Raise }, Some(d))
        }
        _ => return None,
    };
    Some(Traveller { ghost, way, drawn })
}

/// A card's way to a pile. (Its length is set as it starts, with those it
/// goes with.)
pub(super) fn to_pile(g: Ghost) -> Cue {
    Cue::new(CueKind::ToGrave(g), TO_GRAVE, None)
}

impl Fx {
    /// `cue` is about to play: if a card goes somewhere in it, all those
    /// going the same way right after it go with it.
    pub(super) fn together(&mut self, cue: Cue) -> Cue {
        let Some(first) = traveller(&cue.kind) else { return cue };
        let mut cards = vec![first];
        while let Some(next) = self.queue.front().and_then(|c| traveller(&c.kind)).filter(|c| Travel::kind(c.way) == Travel::kind(first.way)) {
            self.queue.pop_front();
            cards.push(next);
        }
        let t = Travel { cards };
        let dur = t.dur();
        Cue::new(CueKind::Travel(t), dur, None)
    }
}

/// Whether a card waiting to go is drawn where it was by what takes it
/// (in a hand or a Deck, it is there already).
pub fn shown_waiting(g: &Ghost) -> bool {
    !matches!(g.at.loc, Location::Hand | Location::Deck | Location::Extra)
}

fn copies(pile: &duel_core::pile::Pile, card: CardId) -> usize {
    pile.iter().filter(|&&c| c == card).count()
}

fn pile_in(s: &[Player; 2], p: PlayerId, loc: Location) -> &duel_core::pile::Pile {
    match loc {
        Location::Deck => &s[p].deck,
        Location::Banished => &s[p].banished,
        Location::Extra => &s[p].extra,
        _ => &s[p].graveyard,
    }
}

/// `p`'s pile `loc`, if a copy of `card` left it.
pub(super) fn left(before: &[Player; 2], after: &[Player; 2], p: PlayerId, card: CardId, loc: Location) -> Option<CardRef> {
    (copies(pile_in(before, p, loc), card) > copies(pile_in(after, p, loc), card)).then(|| pile(p, loc))
}

/// The slot `card` has in `p`'s hand, just added to its end: the copies
/// before it, less those that came `later`.
pub(super) fn slot(after: &[Player; 2], later: &[Event], p: PlayerId, card: CardId) -> usize {
    let later = later
        .iter()
        .filter(|e| matches!(e, Event::Draw { player, card: c } | Event::ReturnedToHand { player, card: c } | Event::AddedToHand { player, card: c } if *player == p && *c == card))
        .count();
    copies(&after[p].hand, card).saturating_sub(1 + later)
}

/// `card` leaving `p`'s hand for `to`, if it was there. `gone`: only if a
/// copy did leave. `used`: the slots accounted for so far.
pub(super) fn in_hand(before: &[Player; 2], after: &[Player; 2], p: PlayerId, card: CardId, used: &mut Vec<CardRef>, to: CardRef, gone: bool) -> Option<Ghost> {
    let hand = &before[p].hand;
    if gone && copies(hand, card) <= copies(&after[p].hand, card) {
        return None;
    }
    let i = (0..hand.len()).find(|&i| hand[i] == card && !used.contains(&CardRef::hand(p, i)))?;
    used.push(CardRef::hand(p, i));
    // Its place in the hand as drawn till it goes: less the cards before it
    // that left the hand otherwise (the Spell it was discarded for).
    let left = (0..i)
        .filter(|&j| !used.contains(&CardRef::hand(p, j)))
        .filter(|&j| {
            let nth = hand[..=j].iter().filter(|&&c| c == hand[j]).count();
            nth > copies(&after[p].hand, hand[j])
        })
        .count();
    let nth = hand[..i].iter().filter(|&&c| c == card).count();
    Some(Ghost { nth, ..Ghost::new(card, CardRef::hand(p, i - left), to) })
}

/// `card` leaving `p`'s hand, or else one of their piles `or`, for `to`.
pub(super) fn from_hand_or(before: &[Player; 2], after: &[Player; 2], p: PlayerId, card: CardId, used: &mut Vec<CardRef>, to: CardRef, or: &[Location]) -> Option<Ghost> {
    in_hand(before, after, p, card, used, to, true).or_else(|| or.iter().find_map(|&loc| left(before, after, p, card, loc)).map(|at| Ghost::new(card, at, to)))
}

/// Whose GY `card`, Special Summoned to `at`, was in.
pub(super) fn revived(before: &[Player; 2], after: &[Player; 2], at: CardRef, card: CardId) -> Option<PlayerId> {
    let now = after[at.player].monsters.get(at.idx).and_then(|m| m.as_ref()).filter(|m| duel_core::ridden::same(m.card, card));
    match now {
        // That very one.
        Some(m) => [at.player, 1 - at.player].into_iter().find(|&p| before[p].graveyard.cards().iter().any(|c| c.uid == m.uid)),
        None => [at.player, 1 - at.player].into_iter().find(|&p| left(before, after, p, card, Location::Grave).is_some()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::pile::Card;

    fn players() -> [Player; 2] {
        [Player::new(vec![]), Player::new(vec![])]
    }

    fn at(t0: Instant, ms: u64) -> Instant {
        t0 + crate::settings::scaled(Duration::from_millis(ms))
    }

    #[test]
    fn several_discards_share_one_opening_and_wait_in_the_hand() {
        let mut before = players();
        for p in 0..2 {
            before[p].hand.extend([5, 6, 7].map(Card::from));
        }
        let mut after = players();
        for p in 0..2 {
            after[p].graveyard.extend([5, 6, 7].map(Card::from));
        }
        let mut fx = Fx::new([8000, 8000]);
        let events: Vec<Event> = (0..2).flat_map(|player| [5, 6, 7].map(|card| Event::Discard { player, card })).collect();
        fx.push_events(&events, &before, &after);
        let t0 = Instant::now();
        assert_eq!(fx.hand_held(0).len(), 3);
        assert_eq!(fx.grave_pending(0, t0), vec![5, 6, 7]);
        fx.update(t0);
        let Some((CueKind::Travel(t), _)) = fx.current_ms(t0) else { panic!() };
        assert_eq!((t.cards.len(), t.openings().len()), (6, 2), "both players at once");
        assert!(t.cards.iter().all(|c| c.way == Way::Flick));
        // One has gone from each hand; the rest wait their turn.
        assert_eq!(fx.take_moves().len(), 2);
        assert_eq!((fx.hand_held(0).len(), fx.hand_held(1).len()), (2, 2));
        fx.update(at(t0, 300));
        assert_eq!((fx.take_moves().len(), fx.hand_held(0).len()), (4, 0));
        assert_eq!(fx.grave_pending(0, at(t0, 300)).len(), 3);
        assert!(fx.grave_pending(0, at(t0, 960)).is_empty(), "shown as it closes");
        fx.update(at(t0, 1300));
        assert!(!fx.busy());
    }

    #[test]
    fn a_card_returned_to_the_hand_flies_once_it_is_thrown() {
        let mut before = players();
        before[1].monsters[2] = Some(FieldCard::new(9, Position::FaceUpAttack, 1));
        let mut after = players();
        after[1].hand.extend([Card::from(9)]);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::ReturnedToHand { player: 1, card: 9 }], &before, &after);
        let t0 = Instant::now();
        assert_eq!((fx.ghosts().len(), fx.draw_pending(1)), (1, vec![(9, 0)]));
        fx.update(t0);
        assert!(fx.take_draws().is_empty() && !fx.draw_pending(1).is_empty());
        fx.update(at(t0, 270));
        assert_eq!(fx.take_draws().len(), 1);
        assert!(fx.draw_pending(1).is_empty() && fx.busy());
    }

    #[test]
    fn a_set_card_goes_back_to_the_hand_face_down() {
        let mut before = players();
        before[1].spell_traps[2] = Some(FieldCard::new(9, Position::FaceDownDefense, 1));
        let mut after = players();
        after[1].hand.extend([Card::from(9)]);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::ReturnedToHand { player: 1, card: 9 }], &before, &after);
        assert!(fx.ghosts()[0].face_down);
    }

    #[test]
    fn where_a_card_was_tells_its_way() {
        let mut before = players();
        before[0].hand.extend([Card::from(1)]);
        before[0].deck.extend([Card::from(2)]);
        before[0].graveyard.extend([3, 4].map(Card::from));
        let mut after = players();
        after[0].deck.extend([1, 3].map(Card::from));
        after[0].graveyard.extend([Card::from(2)]);
        after[0].banished.extend([Card::from(4)]);
        let mut fx = Fx::new([8000, 8000]);
        let events = [
            Event::ReturnedToDeck { player: 0, card: 1, bottom: false },
            Event::ReturnedToDeck { player: 0, card: 3, bottom: false },
            Event::DeckShuffled { player: 0 },
            Event::DeckShuffled { player: 1 },
            Event::SentToGrave { player: 0, card: 2 },
            Event::Banished { player: 0, card: 4, by: 0 },
        ];
        fx.push_events(&events, &before, &after);
        let ways: Vec<_> = fx.queue.iter().map(|c| traveller(&c.kind).map(|t| (t.way, t.ghost.at.loc))).collect();
        assert_eq!(ways, vec![
            Some((Way::Return, Location::Hand)),
            Some((Way::Return, Location::Grave)),
            None,
            Some((Way::Sink, Location::Deck)),
            Some((Way::Erase, Location::Grave)),
        ]);
        assert_eq!(fx.queue[2].kind, CueKind::Shuffle([true, true]));
        // Only what lies on the field or a GY is drawn there meanwhile.
        assert_eq!(fx.ghosts().len(), 2);
    }

    #[test]
    fn a_copy_on_the_field_stays_there() {
        // Soul Release on one in the GY, the same card face-up on the field.
        let mut before = players();
        before[1].monsters[1] = Some(FieldCard::new(9, Position::FaceUpAttack, 1));
        before[0].graveyard.extend([Card::from(9)]);
        before[1].deck.extend([Card::from(9)]);
        let mut after = before.clone();
        after[0].graveyard = Default::default();
        after[0].banished.extend([Card::from(9)]);
        after[1].deck = Default::default();
        after[1].graveyard.extend([Card::from(9)]);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::Banished { player: 0, card: 9, by: 0 }, Event::SentToGrave { player: 1, card: 9 }], &before, &after);
        let from: Vec<_> = fx.queue.iter().filter_map(|c| traveller(&c.kind)).map(|t| t.ghost.at).collect();
        assert_eq!(from, vec![pile(0, Location::Grave), pile(1, Location::Deck)]);
    }

    #[test]
    fn a_monster_from_a_graveyard_is_revived() {
        let mut before = players();
        before[1].graveyard.extend([Card::from(8)]);
        let mut after = players();
        let mut m = FieldCard::new(8, Position::FaceUpAttack, 1);
        m.uid = before[1].graveyard.cards()[0].uid;
        after[0].monsters[2] = Some(m);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::SpecialSummon { player: 0, card: 8, zone: 2 }], &before, &after);
        let CueKind::Summon(s) = &fx.queue[0].kind else { panic!() };
        assert_eq!((s.how, s.cards[0].grave), (Arrive::Revive, Some(1)));
        assert_eq!(fx.ghosts()[0].at, pile(1, Location::Grave), "it's on the pile till then");
    }
}
