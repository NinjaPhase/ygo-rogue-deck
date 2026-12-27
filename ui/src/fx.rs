//! The duel's effects timeline, modelled on EDOPro's message handling
//! (`gframe/duelclient.cpp`): each engine event becomes a short cue (a
//! banner, a card showcase, the attack arrow, a destroyed card fading, an LP
//! change) played one after another, each starting its sound as it begins.
//! The duel waits for the cues: the AI and the human act only once
//! [`Fx::busy`] is false.

use std::collections::{HashMap, HashSet, VecDeque};
use duel_core::plat::time::{Duration, Instant};

use duel_core::card::CardKind;
use duel_core::state::{FieldCard, Player};
use duel_core::*;

use crate::scene::HUMAN;
use crate::sound::Sfx;

mod ace;
mod alter;
mod block;
mod cast;
mod life;
mod own;
mod ruin;
mod sigil;
mod travel;
mod work;
pub use ace::{Ace, Element, face};
pub use alter::{Body, Control, Equipped, StatChange, Turned, Worn};
pub use cast::{FieldTurn, Cast, CastKind, LinkView, Linked, Stamp, UNLINK};
pub use block::{Blocked, Guard, Shell};
pub use life::{Life, LpChange};
pub use own::{Count, Counted, Eye, LifeOwn, Own, Prelude};
pub use ruin::{How, Ruin, Ruined};
pub use sigil::{Medal, SigilCue, SigilShow};
pub use work::{Fetch, Imprint, Stamped};
#[cfg(test)]
pub use travel::SHUFFLE;
pub use travel::{Travel, Traveller, Way, shown_waiting};
use cast::{card_in, lies_defense};

const BANNER: Duration = Duration::from_millis(700);
const PHASE_BANNER: Duration = Duration::from_millis(550);
const SHOWCASE: Duration = Duration::from_millis(650);
/// Long enough for the activation boom's four steps and fade.
const ACTIVATE: Duration = Duration::from_millis(900);
/// The arrow of an attack that is answered before the battle.
const ATTACK: Duration = Duration::from_millis(500);
const LP: Duration = Duration::from_millis(800);
/// A monster destroyed by battle breaking up on its own, after an effect
/// that came between it and the clash.
const WRECK: Duration = Duration::from_millis(900);
/// A card flying from where it was to the graveyard.
const TO_GRAVE: Duration = Duration::from_millis(350);
/// One coin's flip and landing; each extra coin starts [`COIN_STAGGER`]
/// after the one before.
pub const COIN: Duration = Duration::from_millis(1600);
pub const COIN_STAGGER: Duration = Duration::from_millis(250);
/// Counters and turn timers changing: the cards pop, a chip rises.
const TICKS: Duration = Duration::from_millis(1000);
/// A die tumbling and settling, then its result held to be read.
const DICE: Duration = Duration::from_millis(1800);
/// How far through the dice cue the die lands (0..1).
pub const DICE_LAND: f32 = 0.54;
/// The gap between drawn cards leaving the Deck: shorter than their flight
/// ([`crate::scene::anim::DRAW`]), so an opening hand deals out quickly.
const DRAW: Duration = Duration::from_millis(120);
/// How much longer an opponent's monster is held up before it lands: the
/// human didn't choose it, so they need a moment to see what it is.
const THEIRS: f32 = 280.0;

/// How a card is shown big beside the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowStyle {
    /// Faded in with a white boom over it, then faded out.
    Activate,
    /// A card shown, not activated (a Set card revealed): faded in, held,
    /// faded out fast, no activation boom.
    Reveal,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CueKind {
    /// Sigils or curses at work.
    Sigil(SigilCue),
    /// Text sliding across the field: a new turn or phase, the result.
    Banner(String),
    /// A card shown big; `glow` is the zone that lights up (activations).
    Showcase {
        card: CardId,
        style: ShowStyle,
        glow: Option<CardRef>,
        /// A monster's zone, left empty until this has played.
        at: Option<CardRef>,
        /// A Token: what summoned it (`FieldCard::token_from`), for its
        /// artwork (each Sheep its own colour).
        token_from: Option<(CardId, u8)>,
    },
    /// The attack arrow; `to` is `None` for a direct attack. Only for an
    /// attack something comes between (a response, a flip): one that goes
    /// straight through is all in its [`CueKind::Clash`].
    Attack { from: CardRef, to: Option<CardRef> },
    /// A battle: the attacker slams its target, what it destroys breaks
    /// up, and the damage comes off.
    Clash(Clash),
    /// A monster destroyed by battle breaking up, after its clash.
    Wreck(Wreck),
    /// Everything a card effect destroys.
    Ruin(Ruin),
    /// A player's LP paid or lost (not damage).
    Lp { player: PlayerId, from: i32, to: i32 },
    /// Effect damage, or LP gained.
    Life(Life),
    /// A card going to a pile (its owner's GY, banished pile or Deck); it
    /// stays drawn where it was until this starts. Those in a row go
    /// together, as one [`CueKind::Travel`].
    ToGrave(Ghost),
    /// Cards on their way between the field, the hands and the piles.
    Travel(Travel),
    /// These players' Decks being shuffled.
    Shuffle([bool; 2]),
    /// Coins flipping and landing on `results`, side by side.
    Coin { results: Vec<bool> },
    /// `player`'s die tumbling and landing on `result` (1 to 6).
    Dice { player: PlayerId, result: u8 },
    /// A card leaving the Deck for the hand; it is left out of the hand
    /// until this starts.
    Draw(Drawn),
    /// Counters or turn timers changing on field cards, all at once: each
    /// card pops and its number rolls (see `docs/design/ui-themes/counters.js`).
    Ticks(Vec<Tick>),
    /// Monsters turning: changing battle position or flipping face-up.
    /// Until this starts they are drawn as they were, so they turn after
    /// the activation that turned them.
    Turn(Vec<Turned>),
    /// An Equip Card being equipped; its monster's badge doesn't count it
    /// until this has played.
    Equip(Equipped),
    /// Monsters' ATK/DEF changing; they read as before until this plays.
    Stats(Vec<StatChange>),
    /// The same, by sigils: they stamp the monster.
    Imprint(Imprint),
    /// Cards a sigil takes from the Deck to the hand.
    Fetch(Fetch),
    /// A monster Summoned or a card Set: how it reaches its zone.
    Summon(Summon),
    /// An ace's artwork crossing the screen, before its Summon.
    CutIn(CardId),
    /// A monster going to another Monster Zone (Change of Heart: to the
    /// other side of the field, and back). It is drawn where it was until
    /// this starts; its new zone stays empty till then.
    Control(Control),
    /// A card or effect being activated.
    Cast(Cast),
    /// A Field Spell taking over the field.
    Field(FieldTurn),
    /// A card, effect or Summon negated.
    Stamp(Stamp),
    /// Cards a sigil keeps from an effect that would destroy them.
    Guard(Guard),
    /// What Eye of the Typhoon shows, and The Third Gate's count.
    Eye(Eye),
    Count(Count),
    /// The shutter over this closed zone shakes.
    Rattle(CardRef),
    /// Chain link `link` resolving: it breaks off the chain.
    Unlink { link: usize },
    /// Only a sound.
    Sound,
}

/// A battle as it is shown (the mockup's Card clash, see
/// `docs/design/ui-themes/battle-fx.js`; drawn by `scene::clash`). Its
/// moments are in ms of motion: the picture holds for a moment at the hit
/// (see [`Clash::motion`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Clash {
    pub attacker: CardRef,
    pub card: CardId,
    pub atk: i32,
    /// The monster attacked; `None`: a direct attack.
    pub target: Option<(CardRef, CardId)>,
    /// The target's ATK, or its DEF when in Defense Position.
    pub against: i32,
    pub defense: bool,
    /// Destroyed by it.
    pub dead: Vec<Wreck>,
    /// The battle damage: whose LP, from and to what.
    pub damage: Option<(PlayerId, i32, i32)>,
    /// The battle damage sigils stopped or cut (`damage`: what is left).
    pub blocked: Option<Blocked>,
    /// The fighters a sigil keeps from being destroyed.
    pub saved: Vec<Shell>,
}

/// A monster destroyed by battle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wreck {
    pub ghost: Ghost,
    /// The pile it goes to: its owner's Graveyard or banished pile. `None`:
    /// neither (a Token).
    pub pile: Option<CardRef>,
}

impl Wreck {
    /// When its lights set off for its pile, and when they reach it (ms
    /// after it breaks).
    pub const LEAVES: f32 = 230.0;
    pub const ARRIVES: f32 = Self::LEAVES + 420.0;
}

impl Clash {
    pub const HIT: f32 = 480.0;
    pub const KILL: f32 = 550.0;
    /// The damage leaves the impact, reaches the LP, and has counted off.
    pub const DAMAGE: f32 = 540.0;
    pub const LP_AT: f32 = 1040.0;
    pub const LP_END: f32 = 1540.0;

    /// The LP it takes.
    pub fn lost(&self) -> i32 {
        self.damage.map_or(0, |(_, from, to)| from - to)
    }

    /// The damage as it is struck: before a sigil cuts it.
    pub fn struck_for(&self) -> i32 {
        self.blocked.as_ref().map_or(self.lost(), |b| b.full)
    }

    /// Whose LP it is for.
    pub fn victim(&self) -> Option<PlayerId> {
        self.blocked.as_ref().map(|b| b.player).or(self.damage.map(|d| d.0))
    }

    /// When (in motion) the damage lands on a sigil's shield, if it does: a
    /// direct attack does itself.
    pub fn wards(&self) -> Option<f32> {
        self.blocked.as_ref().map(|_| if self.target.is_some() { Self::LP_AT } else { Self::HIT })
    }

    /// When (in motion) the LP begin to count off.
    pub fn lp_at(&self) -> f32 {
        self.wards().map_or(Self::LP_AT, |w| w + Blocked::FALLS)
    }

    /// The shell round the fighter at `r`.
    pub fn shell(&self, r: CardRef) -> Option<&Shell> {
        self.saved.iter().find(|s| s.at == r)
    }

    /// The blow that ends the duel.
    pub fn last_blow(&self) -> bool {
        self.damage.is_some_and(|(.., to)| to <= 0)
    }

    /// How hard it lands (0..1): more damage, more shake, bigger numbers.
    pub fn weight(&self) -> f32 {
        (self.struck_for() as f32 / 3000.0).clamp(if self.dead.is_empty() { 0.12 } else { 0.18 }, 1.0)
    }

    /// The target took the hit in Defense Position and stands.
    pub fn held(&self) -> bool {
        self.defense && self.target.is_some_and(|(r, _)| !self.kills(r))
    }

    /// Whether it destroys the monster at `r`.
    pub fn kills(&self, r: CardRef) -> bool {
        self.dead.iter().any(|w| w.ghost.at == r)
    }

    /// How long the picture holds at the hit.
    fn stop(&self) -> f32 {
        if self.last_blow() { 240.0 } else { 70.0 }
    }

    /// The motion `ms` after it began: held at the hit, then on.
    pub fn motion(&self, ms: f32) -> f32 {
        if ms < Self::HIT { ms } else { (ms - self.stop()).max(Self::HIT) }
    }

    /// When the motion's `t` is seen.
    fn seen(&self, t: f32) -> f32 {
        if t > Self::HIT { t + self.stop() } else { t }
    }

    pub fn dur(&self) -> Duration {
        let lp = self.damage.map_or(0.0, |_| self.lp_at() + Self::LP_END - Self::LP_AT + 40.0);
        let ward = self.wards().zip(self.blocked.as_ref()).map_or(0.0, |(at, b)| at + b.after());
        let shell = if self.saved.is_empty() { 0.0 } else { Self::HIT + Shell::OVER };
        let end = [Self::HIT + 780.0, lp, ward, shell].into_iter().fold(0.0, f32::max);
        Duration::from_secs_f32(self.seen(end) / 1000.0)
    }

    /// Which way the attacker goes over the field (a unit vector).
    pub fn dir(&self) -> (f32, f32) {
        let (a, b) = crate::scene::clash::ends(self);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        (dx / len, dy / len)
    }

    fn sounds(&self) -> Vec<TimedSound> {
        let w = self.weight();
        let mut out = vec![
            (330.0, Sfx::Whoosh, 0.8, 1.0),
            (Self::HIT - 40.0, if self.target.is_some() { Sfx::Attack } else { Sfx::DirectAttack }, 1.0, 1.0),
            (Self::HIT, Sfx::PackBoom, 0.5 + 0.5 * w, 1.25 - 0.4 * w),
        ];
        if self.held() {
            out.push((Self::HIT, Sfx::PackClank, 1.0, 1.0));
        }
        if !self.dead.is_empty() {
            out.push((self.seen(Self::KILL), Sfx::Destroyed, 1.0, 1.0));
        }
        match self.wards().zip(self.blocked.as_ref()) {
            Some((at, b)) => out.extend(b.sounds(self.seen(at))),
            None if self.damage.is_some() => out.push((self.seen(Self::LP_AT), Sfx::Damage, 1.0, 1.0)),
            None => {}
        }
        if !self.saved.is_empty() {
            out.extend(Shell::sounds(Self::HIT, self.seen(Self::HIT + Shell::FALLS)));
        }
        out
    }
}

/// Which way a card arrives (the mockup's Drop, Pedestal, Gate, Snap, Lock
/// on, Vortex, Level stars and Pop, see `docs/design/ui-themes/card-fx.html`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrive {
    Normal,
    Tribute,
    Special,
    /// Special Summoned from a GY.
    Revive,
    Flip,
    Set,
    Fusion,
    Ritual,
    Token,
    /// Special Summoned by a sigil: its medal turns into it.
    Become,
    /// By one with a way of its own: up through a magic circle (Immortal
    /// Dark Magic), out of an arch (Fusion Gate), pushed up by bone hands
    /// (Undying Legion).
    Circle,
    Arch,
    Hands,
}

impl Arrive {
    /// A sigil's own way: an ace comes that way too, not as a meteor.
    pub fn own(self) -> bool {
        matches!(self, Arrive::Circle | Arrive::Arch | Arrive::Hands)
    }
}

/// A card arriving in its zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arrival {
    pub card: CardId,
    pub at: CardRef,
    /// How it lies there.
    pub defense: bool,
    pub face_down: bool,
    /// The hand slot it leaves, and how many copies of it came earlier in
    /// that hand. `None`: it doesn't come from a hand.
    pub from: Option<(usize, usize)>,
    /// Whose GY it comes from, if it is revived.
    pub grave: Option<PlayerId>,
}

/// A Summon or Set as it is shown (drawn by `scene::clash::summon`). Its
/// moments are in ms of each card's own motion (see [`Summon::motion`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Summon {
    pub how: Arrive,
    /// One, or several one just after another (Tokens, Cyber Jar's).
    pub cards: Vec<Arrival>,
    /// Its Tributes or materials, and the piles they go to.
    pub used: Vec<Wreck>,
    /// The zone of the Spell that Summons it.
    pub spell: Option<CardRef>,
    /// The size of each player's hand before.
    pub hands: [usize; 2],
    /// An ace: a meteor brings it.
    pub ace: Option<Ace>,
    /// The sigil that Summons it: its medal becomes it, or breaks into
    /// Tokens.
    pub sigil: Option<Medal>,
}

impl Summon {
    /// When the Tributes break under the monster; a Ritual's go.
    pub const CRUSH: f32 = 960.0;
    pub const OFFERED: f32 = 1440.0;
    /// A sigil's medal breaks into Tokens, and the first light lands.
    pub const SPLITS: f32 = 380.0;
    pub const LUMPS: f32 = 680.0;
    /// Its medal is the monster from here.
    pub const TURNS: f32 = 440.0;

    /// How long before the first Token pops.
    pub fn lead(&self) -> f32 {
        if self.how == Arrive::Token && self.sigil.is_some() { Self::LUMPS } else { 0.0 }
    }

    /// When it lands.
    pub fn hit(&self) -> f32 {
        if self.meteor().is_some() {
            return self.meteor_hit();
        }
        match self.how {
            Arrive::Normal => 470.0,
            Arrive::Tribute => Self::CRUSH,
            Arrive::Special => 880.0,
            Arrive::Revive => 1160.0,
            Arrive::Flip => 560.0,
            Arrive::Set => 470.0,
            Arrive::Fusion => 1800.0,
            Arrive::Ritual => 1820.0,
            Arrive::Token => self.lead() + 260.0,
            Arrive::Become => 640.0,
            Arrive::Circle => 1500.0,
            Arrive::Arch => 1560.0,
            Arrive::Hands => 1380.0,
        }
    }

    fn end(&self) -> f32 {
        if self.meteor().is_some() {
            return self.meteor_hit() + 1040.0;
        }
        match self.how {
            Arrive::Normal => 900.0,
            Arrive::Tribute => 1650.0,
            Arrive::Special => 1250.0,
            Arrive::Revive => 1550.0,
            Arrive::Flip => 1000.0,
            Arrive::Set => 900.0,
            Arrive::Fusion | Arrive::Ritual => 2250.0,
            Arrive::Token => self.lead() + 620.0,
            Arrive::Become => 1050.0,
            Arrive::Circle => 2150.0,
            Arrive::Arch => 2300.0,
            Arrive::Hands => 2100.0,
        }
    }

    /// Between one card and the next.
    fn step(&self) -> f32 {
        if self.how == Arrive::Token { 130.0 } else { 220.0 }
    }

    /// The opponent's: when it is held up, and for how long.
    fn pause(&self, i: usize) -> (f32, f32) {
        // An ace has been seen by then.
        if self.ace.is_some() {
            return (0.0, 0.0);
        }
        let at = match self.how {
            Arrive::Normal => 335.0,
            Arrive::Tribute => 715.0,
            Arrive::Special => 700.0,
            Arrive::Revive => 780.0,
            Arrive::Ritual => 1700.0,
            Arrive::Become => 535.0,
            Arrive::Circle => 1370.0,
            Arrive::Arch => 1420.0,
            Arrive::Hands => 1260.0,
            // Shown long enough, or not shown at all.
            Arrive::Flip | Arrive::Set | Arrive::Fusion | Arrive::Token => return (0.0, 0.0),
        };
        let theirs = self.cards.get(i).is_some_and(|c| c.at.player != HUMAN && !c.face_down);
        (at, if theirs { THEIRS } else { 0.0 })
    }

    /// Card `i`'s motion `ms` after the first began (negative: not yet).
    pub fn motion(&self, i: usize, ms: f32) -> f32 {
        let (t, (at, long)) = (ms - i as f32 * self.step(), self.pause(i));
        if t < at { t } else { (t - long).max(at) }
    }

    /// When card `i`'s motion `t` is seen.
    fn seen(&self, i: usize, t: f32) -> f32 {
        let (at, long) = self.pause(i);
        i as f32 * self.step() + t + if t > at { long } else { 0.0 }
    }

    pub fn dur(&self) -> Duration {
        let end = (0..self.cards.len()).map(|i| self.seen(i, self.end())).fold(0.0, f32::max);
        Duration::from_secs_f32(end / 1000.0)
    }

    /// When what it used has reached its pile.
    fn used_arrives(&self) -> f32 {
        if self.meteor().is_some() {
            return self.meteor_used();
        }
        match self.how {
            Arrive::Tribute => Self::CRUSH + Wreck::ARRIVES,
            Arrive::Ritual => Self::OFFERED + Wreck::ARRIVES,
            // Taken into the vortex.
            _ => 1300.0,
        }
    }

    /// The jolts of the field: when, how many pixels.
    fn jolts(&self) -> Vec<(f32, f32)> {
        if let Some(a) = self.meteor() {
            return vec![(self.leaves(), 6.0), (self.meteor_hit(), if a.element == Element::Divine { 30.0 } else { 22.0 })];
        }
        let own: &[(f32, f32)] = match self.how {
            Arrive::Normal => &[(470.0, 5.0)],
            Arrive::Tribute => &[(960.0, 15.0)],
            Arrive::Special => &[(880.0, 5.0)],
            Arrive::Revive => &[(1160.0, 9.0)],
            Arrive::Flip => &[(560.0, 5.0)],
            Arrive::Fusion => &[(1080.0, 9.0), (1800.0, 9.0)],
            Arrive::Ritual => &[(1820.0, 9.0)],
            Arrive::Set => &[(470.0, 3.0)],
            Arrive::Token => &[],
            Arrive::Become => &[(640.0, 5.0)],
            Arrive::Circle => &[(1500.0, 9.0)],
            Arrive::Arch => &[(420.0, 4.0), (1560.0, 12.0)],
            Arrive::Hands => &[(320.0, 5.0), (700.0, 4.0), (1380.0, 7.0)],
        };
        own.to_vec()
    }

    fn sounds(&self) -> Vec<TimedSound> {
        if let Some(a) = self.meteor() {
            return self.meteor_sounds(a);
        }
        let one: &[TimedSound] = match self.how {
            Arrive::Normal => &[(0.0, Sfx::Whoosh, 0.6, 1.0), (440.0, Sfx::Summon, 1.0, 1.0)],
            Arrive::Tribute => &[(0.0, Sfx::Whoosh, 0.6, 1.0), (360.0, Sfx::Set, 1.0, 1.0), (900.0, Sfx::Summon, 1.0, 1.0), (960.0, Sfx::PackBoom, 0.9, 0.9)],
            Arrive::Special => &[(0.0, Sfx::Whoosh, 0.8, 0.8), (260.0, Sfx::SpecialSummon, 1.0, 1.0)],
            Arrive::Revive => &[(0.0, Sfx::PackSwell, 0.8, 1.0), (400.0, Sfx::PackRise, 0.8, 1.0), (1130.0, Sfx::SpecialSummon, 1.0, 1.0)],
            Arrive::Flip => &[(300.0, Sfx::Flip, 1.0, 1.0), (540.0, Sfx::Summon, 0.7, 1.0)],
            Arrive::Set => &[(0.0, Sfx::Whoosh, 0.5, 1.0), (440.0, Sfx::Set, 1.0, 1.0)],
            Arrive::Fusion => &[(260.0, Sfx::Fusion, 1.0, 1.0), (1080.0, Sfx::PackBoom, 0.8, 1.0), (1760.0, Sfx::SpecialSummon, 0.8, 1.0)],
            Arrive::Ritual => &[(1480.0, Sfx::PackUltra, 0.8, 1.0), (1500.0, Sfx::SpecialSummon, 1.0, 1.0), (1820.0, Sfx::PackBoom, 0.6, 1.0)],
            Arrive::Token => &[(0.0, Sfx::Token, 0.8, 1.0)],
            Arrive::Become => &[(0.0, Sfx::Whoosh, 0.7, 1.1), (380.0, Sfx::SpecialSummon, 1.0, 1.0)],
            Arrive::Circle => &[(0.0, Sfx::PackArcane, 0.8, 1.0), (760.0, Sfx::SpecialSummon, 1.0, 1.0), (1490.0, Sfx::PackBoom, 0.6, 1.1)],
            Arrive::Arch => &[(0.0, Sfx::PackSwell, 0.7, 1.0), (420.0, Sfx::PackClank, 0.5, 0.8), (820.0, Sfx::Fusion, 1.0, 1.0), (1550.0, Sfx::Summon, 1.0, 1.0), (1560.0, Sfx::PackBoom, 0.6, 1.0)],
            Arrive::Hands => &[(0.0, Sfx::PackSwell, 0.6, 0.6), (320.0, Sfx::PackBoom, 0.5, 0.6), (700.0, Sfx::PackRoar, 0.4, 0.8), (900.0, Sfx::SpecialSummon, 0.9, 0.8), (1380.0, Sfx::Summon, 0.8, 1.0)],
        };
        let lead = self.lead();
        let mut out: Vec<TimedSound> = (0..self.cards.len())
            .flat_map(|i| {
                // Several at once: each a little higher, the rest quieter.
                let (gain, rate) = if i == 0 { (1.0, 1.0) } else { (0.6, 1.0 + 0.08 * (i % 5) as f32) };
                one.iter().map(move |&(at, s, g, r)| (self.seen(i, lead + at), s, g * gain, r * rate))
            })
            .collect();
        if lead > 0.0 {
            out.extend([(0.0, Sfx::Whoosh, 0.6, 1.2), (Self::SPLITS - 10.0, Sfx::PopIn, 1.0, 1.0)]);
        }
        if self.how == Arrive::Ritual {
            // Each star taking its place.
            out.extend((0..8).map(|i| (760.0 + i as f32 * 85.0, Sfx::Select, 0.5, 1.0 + 0.07 * i as f32)));
        }
        out
    }
}

/// A sound within a cue: ms after it began, gain, rate.
type TimedSound = (f32, Sfx, f32, f32);

/// Which badge on a field card a number is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Badge {
    /// A turn timer: a lasting card's, or a dooming equip's.
    Timer,
    /// A doomed monster's turns left.
    Doom,
    /// Counters on it (Spell Counters or others).
    Counter,
}

/// A number on a field card changing from `from` to `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tick {
    pub at: CardRef,
    pub badge: Badge,
    pub from: u32,
    pub to: u32,
    /// The timer's turns in all, or the counters' limit.
    pub max: Option<u32>,
    /// Spell Counters (not other counters).
    pub spell: bool,
    /// The card it is on.
    pub card: CardId,
}

/// A field card's marks, for [`Fx::push_ticks`]: where, which card, what.
pub type FieldMarks = (CardRef, CardId, Marks);

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub kind: CueKind,
    pub dur: Duration,
    pub sfx: Option<Sfx>,
}

impl Cue {
    fn new(kind: CueKind, dur: Duration, sfx: Option<Sfx>) -> Self {
        Self { kind, dur, sfx }
    }
    fn sound(sfx: Sfx) -> Self {
        Self::new(CueKind::Sound, Duration::ZERO, Some(sfx))
    }
}

/// A card on its way to the graveyard, still drawn where it was: a field
/// zone, or (for a discard) a hand slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    pub card: CardId,
    pub at: CardRef,
    pub defense: bool,
    pub face_down: bool,
    /// For a hand card: how many copies of it came earlier in the hand
    /// (its animation slot).
    pub nth: usize,
    /// A Token: it breaks up in its zone instead of flying to the GY.
    pub token: bool,
    /// A Token: what summoned it (`FieldCard::token_from`), for its artwork.
    pub token_from: Option<(CardId, u8)>,
    /// The pile it goes to: its owner's GY, banished pile, Deck or Extra
    /// Deck (or the zone it moves to).
    pub to: CardRef,
    /// From the hand, but held up over the field: its effect was just
    /// activated ([`Cast::spent`]).
    pub aloft: bool,
}

impl Ghost {
    /// `card` face-up at `at`, going to `to`.
    pub fn new(card: CardId, at: CardRef, to: CardRef) -> Self {
        Self { card, at, defense: false, face_down: false, nth: 0, token: false, token_from: None, to, aloft: false }
    }
}

/// `p`'s pile `loc`.
fn pile(p: PlayerId, loc: Location) -> CardRef {
    CardRef::new(p, loc, 0)
}

/// A drawn card on its way from the Deck to the hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drawn {
    pub player: PlayerId,
    pub card: CardId,
    /// How many copies of it come earlier in the hand (its animation slot).
    pub nth: usize,
    /// Returned to the hand from the field or a pile: where it leaves from
    /// (else the Deck).
    pub from: Option<Ghost>,
}

/// How far the field is thrown by jolts of (ms since, pixels).
fn jolted(jolts: impl Iterator<Item = (f32, f32)>) -> (f32, f32) {
    let mut out = (0.0, 0.0);
    for (u, amp) in jolts {
        let dur = 180.0 + amp * 16.0;
        if amp > 0.0 && (0.0..dur).contains(&u) {
            let a = amp * (1.0 - u / dur).powf(1.6);
            out = (out.0 + (u / 9.0).sin() * a, out.1 + (u / 11.0).cos() * a);
        }
    }
    out
}

/// How long the coin cue lasts for `n` coins.
pub fn coin_duration(n: usize) -> Duration {
    COIN + COIN_STAGGER * n.saturating_sub(1) as u32
}

pub struct Fx {
    queue: VecDeque<Cue>,
    active: Option<(Cue, Instant)>,
    shown_lp: [i32; 2],
    sounds: Vec<Sfx>,
    /// Cards that started moving to the graveyard (see [`Fx::take_moves`]).
    moves: Vec<Ghost>,
    /// Cards that started flying from the Deck (see [`Fx::take_draws`]).
    draws: Vec<Drawn>,
    /// The cards of the [`CueKind::Travel`] playing still to go, and those
    /// still to fly to the hand: ms into it.
    departs: Vec<(f32, Ghost)>,
    launches: Vec<(f32, Drawn)>,
    /// Skip all timing (tests): events change LP at once and queue nothing.
    instant: bool,
    /// Where the last batch's "Your Turn" banner went in the queue: the
    /// turn's counted timers pop before it (see [`Fx::push_ticks`]).
    turn_cue: Option<usize>,
    /// Where the last batch starts in the queue, and the cards that
    /// resolved in it.
    batch: usize,
    resolved: Vec<CardId>,
    /// The cue playing's sounds still to come.
    timed: Vec<TimedSound>,
    /// Those that are due, with their gain and rate (see
    /// [`Fx::take_mixed`]).
    mixed: Vec<(Sfx, f32, f32)>,
    /// The monsters that fought last: what "destroyed by battle" means,
    /// with another copy of the card on the field.
    fought: Vec<(CardRef, CardId)>,
    /// What each card activated is (see [`Fx::learn`]).
    kinds: HashMap<CardId, CardKind>,
    /// The aces that have cut in, in this Duel.
    entered: HashSet<CardId>,
    /// The event, of those being queued, that went with the activation
    /// before it (Kuriboh's discard).
    paid: Option<usize>,
    /// See [`Fx::field_pending`].
    mats: Vec<(PlayerId, Option<CardId>)>,
    /// The chain as of the events so far, and as shown so far.
    links: Vec<Linked>,
    /// How many links it had as it began to resolve.
    resolving: usize,
    shown: Vec<Linked>,
    /// The chain shown had two links or more.
    chained: bool,
    /// Cards negated in this chain, still where they were.
    stamped: Vec<(CardRef, CardId)>,
    /// The effect resolving, as of the events so far.
    cause: Option<ruin::Cause>,
    /// What was, before a card's effect applied with no chain: it is again
    /// after that one's damage.
    applied: Option<Option<ruin::Cause>>,
    /// What sigils cut of the effect damage told next.
    cut: Option<Blocked>,
    /// How the Duel's sigils and curses look (see [`Fx::know_sigils`]), and
    /// what each did last.
    medals: HashMap<CardId, Medal>,
    sigil_uses: HashMap<CardId, SigilUse>,
    /// Those at work in the last batch, and which count in each monster's
    /// ATK/DEF change (see [`Fx::learn_boosts`]).
    acted: Vec<CardId>,
    stamps: Vec<(CardRef, Vec<CardId>)>,
    /// Sigils used up in the chain so far.
    used_up: Vec<CardId>,
    /// Counts the phases.
    phase_no: u32,
    /// For the sigils with an effect of their own (`fx/own.rs`). What turns
    /// the LP change told next around; how often the Clock that strikes next
    /// did, and what it kept; what The Third Gate has just counted.
    turned: Option<Medal>,
    struck: Option<(i32, i32)>,
    counting: Option<Count>,
    /// The FIRE monsters, and where each player's were destroyed this turn.
    fire: HashSet<CardId>,
    fell: [Vec<CardRef>; 2],
    /// The face-up monsters' Attributes, the orbs each player's Four
    /// Elements has lit, and whether their Chaos Orb has closed.
    elements: Vec<(CardRef, Element)>,
    lit: [HashSet<usize>; 2],
    closed: [bool; 2],
}

impl Fx {
    pub fn new(lp: [i32; 2]) -> Self {
        Self {
            queue: VecDeque::new(),
            active: None,
            shown_lp: lp,
            sounds: Vec::new(),
            moves: Vec::new(),
            draws: Vec::new(),
            departs: Vec::new(),
            launches: Vec::new(),
            instant: false,
            turn_cue: None,
            batch: 0,
            resolved: Vec::new(),
            timed: Vec::new(),
            mixed: Vec::new(),
            fought: Vec::new(),
            kinds: HashMap::new(),
            entered: HashSet::new(),
            paid: None,
            mats: Vec::new(),
            links: Vec::new(),
            resolving: 0,
            shown: Vec::new(),
            chained: false,
            stamped: Vec::new(),
            cause: None,
            applied: None,
            cut: None,
            medals: HashMap::new(),
            sigil_uses: HashMap::new(),
            acted: Vec::new(),
            stamps: Vec::new(),
            used_up: Vec::new(),
            phase_no: 0,
            turned: None,
            struck: None,
            counting: None,
            fire: HashSet::new(),
            fell: Default::default(),
            elements: Vec::new(),
            lit: Default::default(),
            closed: [false; 2],
        }
    }

    /// No effects at all: for tests that drive the duel directly.
    #[cfg(test)]
    pub fn instant(lp: [i32; 2]) -> Self {
        Self {
            instant: true,
            ..Self::new(lp)
        }
    }

    /// Whether effects are still playing (or waiting to).
    pub fn busy(&self) -> bool {
        self.active.is_some() || !self.queue.is_empty()
    }

    /// Advance the timeline to `now`: finish cues whose time is up and start
    /// the next ones, collecting their sounds (see [`Fx::take_sounds`]).
    pub fn update(&mut self, now: Instant) {
        loop {
            if let Some((cue, start)) = &self.active {
                let since = now.saturating_duration_since(*start);
                let playing = since < crate::settings::scaled(cue.dur);
                let ms = since.as_secs_f32() * 1000.0 / crate::settings::anim_scale();
                let mixed = &mut self.mixed;
                self.timed.retain(|&(at, s, gain, rate)| {
                    let due = !playing || at <= ms;
                    if due {
                        mixed.push((s, gain, rate));
                    }
                    !due
                });
                let moves = &mut self.moves;
                self.departs.retain(|&(at, g)| {
                    let due = !playing || at <= ms;
                    if due {
                        moves.push(g);
                    }
                    !due
                });
                let draws = &mut self.draws;
                self.launches.retain(|&(at, d)| {
                    let due = !playing || at <= ms;
                    if due {
                        draws.push(d);
                    }
                    !due
                });
                if playing {
                    return;
                }
                if let CueKind::Lp { player, to, .. } | CueKind::Clash(Clash { damage: Some((player, _, to)), .. }) = cue.kind {
                    self.shown_lp[player] = to;
                }
                if let CueKind::Life(ref l) = cue.kind {
                    for c in l.changes() {
                        self.shown_lp[c.player] = c.to;
                    }
                }
                if let CueKind::Unlink { link } | CueKind::Stamp(Stamp { link, .. }) = cue.kind {
                    self.shown.retain(|l| l.n != link);
                }
                if let CueKind::Field(f) = cue.kind {
                    self.mats.retain(|m| m.0 != f.player);
                }
                self.active = None;
            }
            let Some(cue) = self.queue.pop_front() else { return };
            if self.shows_itself(&cue) {
                continue;
            }
            let cue = match cue.kind {
                CueKind::Life(l) => self.both(l),
                _ => self.together(cue),
            };
            self.sounds.extend(cue.sfx);
            match cue.kind {
                CueKind::Travel(ref t) => {
                    self.timed = t.sounds();
                    // What goes at once leaves now, not a frame late.
                    (self.departs, self.launches) = t.leave();
                    let moves = &mut self.moves;
                    self.departs.retain(|&(at, g)| {
                        if at <= 0.0 {
                            moves.push(g);
                        }
                        at > 0.0
                    });
                }
                CueKind::Life(ref l) => self.timed = l.sounds(),
                CueKind::Shuffle(_) => self.timed = travel::shuffle_sounds(),
                CueKind::Draw(d) => self.draws.push(d),
                CueKind::Turn(ref t) => self.timed = alter::turns_sounds(t),
                CueKind::Equip(ref e) => self.timed = e.sounds(),
                CueKind::Stats(ref c) => self.timed = alter::stats_sounds(c),
                CueKind::Imprint(ref i) => self.timed = i.sounds(),
                CueKind::Fetch(ref f) => {
                    self.timed = f.sounds();
                    self.launches = f.leave();
                }
                CueKind::Control(ref c) => self.timed = c.sounds(),
                CueKind::Clash(ref c) => self.timed = c.sounds(),
                CueKind::Ruin(ref r) => self.timed = r.sounds(),
                CueKind::Summon(ref s) => self.timed = s.sounds(),
                CueKind::CutIn(_) => self.timed = Ace::cut_in_sounds(),
                CueKind::Stamp(ref s) => self.timed = s.sounds(),
                CueKind::Eye(_) => self.timed = Eye::sounds(),
                CueKind::Count(ref c) => self.timed = c.sounds(),
                CueKind::Rattle(_) => self.timed = vec![(0.0, Sfx::PackClank, 0.4, 1.5)],
                CueKind::Guard(_) => self.timed = Shell::sounds(Guard::HIT, Guard::HIT + Shell::FALLS),
                CueKind::Sigil(ref s) => {
                    self.timed = s.sounds();
                    for &link in s.links() {
                        match link {
                            0 => {}
                            1 => self.shown.clear(),
                            _ => self.chained = true,
                        }
                    }
                }
                CueKind::Field(FieldTurn { card: Some(_), .. }) => self.timed = vec![(0.0, Sfx::PackSwell, 1.0, 1.0), (60.0, Sfx::Whoosh, 0.8, 0.7)],
                CueKind::Cast(ref c) => {
                    self.timed = c.sounds();
                    if c.link == 1 {
                        self.shown.clear();
                    }
                    // (No link: the chain is as it was.)
                    if c.link > 0 {
                        self.chained = c.link > 1;
                        self.shown.push(Linked { n: c.link, player: c.at.player, card: c.card, at: Some(c.at), targets: c.targets.clone() });
                    }
                }
                _ => {}
            }
            self.active = Some((cue, now));
        }
    }

    /// Sounds of cues that started since the last call.
    pub fn take_sounds(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sounds)
    }

    /// The sounds inside cues due since the last call, with their gain and
    /// rate.
    pub fn take_mixed(&mut self) -> Vec<(Sfx, f32, f32)> {
        std::mem::take(&mut self.mixed)
    }

    /// Cards that left for a pile since the last call, with where they
    /// leave from.
    pub fn take_moves(&mut self) -> Vec<Ghost> {
        std::mem::take(&mut self.moves)
    }

    /// Cards whose flight from the Deck to the hand started since the last
    /// call.
    pub fn take_draws(&mut self) -> Vec<Drawn> {
        std::mem::take(&mut self.draws)
    }

    /// Cards the effects show big, now or next (showcases, Summons).
    pub fn upcoming(&self) -> Vec<CardId> {
        self.active
            .iter()
            .map(|(c, _)| c)
            .chain(self.queue.iter())
            .flat_map(|c| match &c.kind {
                CueKind::Showcase { card, .. } => vec![*card],
                CueKind::Cast(c) => vec![c.card],
                CueKind::Stamp(s) => vec![s.card],
                CueKind::Fetch(f) => f.cards.iter().map(|d| d.card).collect(),
                CueKind::Summon(s) if s.how != Arrive::Token => s.cards.iter().filter(|c| !c.face_down).map(|c| c.card).collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// `p`'s cards still waiting in the hand (their discard or Summon
    /// hasn't played yet), as `(card, hand index before, nth)`: the hand
    /// is drawn with them in their places till they fly.
    pub fn hand_held(&self, p: PlayerId) -> Vec<(CardId, usize, usize)> {
        self.queue
            .iter()
            .flat_map(|c| {
                let own: Vec<(CardId, usize, usize)> = match &c.kind {
                    CueKind::ToGrave(g) if g.at.loc == Location::Hand && g.at.player == p => vec![(g.card, g.at.idx, g.nth)],
                    CueKind::Summon(s) => s.cards.iter().filter(|c| c.at.player == p).filter_map(|c| c.from.map(|(i, nth)| (c.card, i, nth))).collect(),
                    CueKind::Cast(c) if c.at.player == p => c.from.map(|(i, nth)| (c.card, i, nth)).into_iter().collect(),
                    _ => Vec::new(),
                };
                let used = wrecks(&c.kind).into_iter().map(|w| w.ghost).filter(|g| g.at.loc == Location::Hand && g.at.player == p);
                own.into_iter().chain(used.map(|g| (g.card, g.at.idx, g.nth)))
            })
            .chain(self.departs.iter().map(|d| d.1).filter(|g| g.at.loc == Location::Hand && g.at.player == p).map(|g| (g.card, g.at.idx, g.nth)))
            .collect()
    }

    /// `p`'s drawn cards still waiting in the Deck (not shown in the hand
    /// yet), as `(card, nth)`.
    pub fn draw_pending(&self, p: PlayerId) -> Vec<(CardId, usize)> {
        self.queue
            .iter()
            .filter_map(|c| match c.kind {
                CueKind::Draw(d) if d.player == p => Some((d.card, d.nth)),
                _ => None,
            })
            .chain(self.queue.iter().filter_map(|c| if let CueKind::Fetch(f) = &c.kind { Some(f) } else { None }).flat_map(|f| &f.cards).filter(|d| d.player == p).map(|d| (d.card, d.nth)))
            .chain(self.launches.iter().filter(|(_, d)| d.player == p).map(|(_, d)| (d.card, d.nth)))
            .collect()
    }

    /// Cards on their way to `pile` that haven't reached it: still in their
    /// zones, or broken up and their lights not there yet.
    fn pile_pending(&self, pile: CardRef, now: Instant) -> Vec<CardId> {
        let wrecks = |c: &CueKind| -> Vec<Wreck> { wrecks(c).into_iter().filter(|w| w.pile == Some(pile)).collect() };
        let flying = self.current_ms(now).into_iter().flat_map(|(kind, ms)| {
            // Each in its own time.
            if let CueKind::Ruin(r) = kind {
                return (0..r.cards.len()).filter(|&i| ms - r.breaks(i) < Wreck::ARRIVES).map(|i| r.cards[i].wreck).filter(|w| w.pile == Some(pile)).collect();
            }
            let there = match kind {
                CueKind::Clash(c) => c.motion(ms) - Clash::KILL >= Wreck::ARRIVES,
                CueKind::Summon(s) => s.motion(0, ms) >= s.used_arrives(),
                CueKind::Stamp(s) => ms - s.breaks() >= Wreck::ARRIVES,
                _ => ms >= Wreck::ARRIVES,
            };
            if there { Vec::new() } else { wrecks(kind) }
        });
        let waiting = self.queue.iter().flat_map(|c| {
            let sent = match c.kind {
                CueKind::ToGrave(g) if g.to == pile => Some(g.card),
                _ => None,
            };
            sent.into_iter().chain(wrecks(&c.kind).into_iter().map(|w| w.ghost.card))
        });
        let going = match self.current_ms(now) {
            Some((CueKind::Travel(t), ms)) => t.pending(pile, ms),
            _ => Vec::new(),
        };
        // Still to fall through the gate.
        let falling = self.queue.iter().map(|c| (&c.kind, 0.0)).chain(self.current_ms(now)).flat_map(|(kind, ms)| match kind {
            CueKind::Count(c) if pile.loc == Location::Banished => c.waiting(pile.player, ms),
            _ => Vec::new(),
        });
        // Up out of it, to activate.
        let out = self.active.iter().filter_map(|(c, _)| match &c.kind {
            CueKind::Cast(c) if c.at == pile => Some(c.card),
            _ => None,
        });
        flying.map(|w| w.ghost.card).chain(falling).chain(going).chain(waiting).chain(out).collect()
    }

    /// `p`'s graveyard cards not shown in the graveyard yet.
    pub fn grave_pending(&self, p: PlayerId, now: Instant) -> Vec<CardId> {
        self.pile_pending(CardRef::new(p, Location::Grave, 0), now)
    }

    /// `p`'s banished cards not shown on the banished pile yet.
    pub fn banish_pending(&self, p: PlayerId, now: Instant) -> Vec<CardId> {
        self.pile_pending(CardRef::new(p, Location::Banished, 0), now)
    }

    /// Cards still drawn as they were, their turn not started yet:
    /// (zone, defense, face down). The first waiting cue for a zone wins.
    pub fn held_positions(&self) -> Vec<(CardRef, bool, bool)> {
        let mut out: Vec<(CardRef, bool, bool)> = Vec::new();
        for c in &self.queue {
            let held = match &c.kind {
                CueKind::Turn(turns) => turns.iter().map(|t| (t.at, t.was.0, t.was.1)).collect(),
                CueKind::Summon(Summon { how: Arrive::Flip, cards, .. }) => vec![(cards[0].at, true, true)],
                CueKind::Cast(c) if c.was_set => vec![(c.at, false, true)],
                _ => continue,
            };
            for was in held {
                if !out.iter().any(|(r, ..)| *r == was.0) {
                    out.push(was);
                }
            }
        }
        out
    }

    /// Players whose Field Spell's activation hasn't resolved yet: the
    /// field keeps its old look (the Field Spell there before) until then.
    pub fn field_pending(&self) -> Vec<(PlayerId, Option<CardId>)> {
        self.mats.clone()
    }

    /// Zones whose card is still to arrive (its Summon or Set waits): left
    /// empty till it plays, and draws the card itself.
    pub fn summon_pending(&self) -> Vec<CardRef> {
        self.active
            .iter()
            .map(|(c, _)| c)
            .chain(self.queue.iter())
            .filter_map(|c| match c.kind {
                CueKind::Showcase { at, .. } => at,
                _ => None,
            })
            .chain(self.queue.iter().flat_map(|c| match &c.kind {
                CueKind::Summon(s) if s.how != Arrive::Flip => s.cards.iter().map(|c| c.at).collect(),
                CueKind::Cast(c) if c.from.is_some() => vec![c.at],
                _ => Vec::new(),
            }))
            // A monster yet to come over (once it does, it is drawn on its way).
            .chain(self.queue.iter().filter_map(|c| match c.kind {
                CueKind::Control(Control { to, .. }) => Some(to),
                _ => None,
            }))
            .collect()
    }

    /// The cue playing now and how far through it is (0..1).
    pub fn current(&self, now: Instant) -> Option<(&CueKind, f32)> {
        let (cue, start) = self.active.as_ref()?;
        let t = if cue.dur.is_zero() {
            1.0
        } else {
            let dur = crate::settings::scaled(cue.dur);
            (now.saturating_duration_since(*start).as_secs_f32() / dur.as_secs_f32()).min(1.0)
        };
        Some((&cue.kind, t))
    }

    /// Seconds since the current cue started, in effect time (faster or
    /// slower with the animation speed).
    pub fn elapsed(&self, now: Instant) -> f32 {
        self.active.as_ref().map_or(0.0, |(_, start)| {
            now.saturating_duration_since(*start).as_secs_f32() / crate::settings::anim_scale()
        })
    }

    /// The cue playing now and how many ms it has played, in effect time.
    pub fn current_ms(&self, now: Instant) -> Option<(&CueKind, f32)> {
        self.active.as_ref().map(|(c, _)| (&c.kind, self.elapsed(now) * 1000.0))
    }

    /// How far the field is thrown now, in pixels: it shakes as an attack
    /// hits, the harder the more damage it does, and as a monster lands.
    pub fn shake(&self, now: Instant) -> (f32, f32) {
        let (c, ms) = match self.current_ms(now) {
            Some((CueKind::Clash(c), ms)) => (c, ms),
            Some((CueKind::Summon(s), ms)) => {
                let all = (0..s.cards.len()).flat_map(|i| s.jolts().into_iter().map(move |(at, amp)| (s.motion(i, ms) - at, amp)));
                return jolted(all);
            }
            Some((CueKind::Cast(c), ms)) => {
                let t = c.motion(ms);
                return jolted(c.jolts().into_iter().map(|(at, amp)| (t - at, amp)));
            }
            Some((CueKind::Ruin(r), ms)) => return jolted(r.jolts().into_iter().map(|(at, amp)| (ms - at, amp))),
            Some((CueKind::Life(l), ms)) => return jolted(l.jolts().into_iter().map(|(at, amp)| (ms - at, amp))),
            Some((CueKind::Sigil(s), ms)) => return jolted(s.jolts().into_iter().map(|(at, amp)| (ms - at, amp))),
            Some((CueKind::Equip(_), ms)) => return jolted([(ms - Equipped::HIT, 4.0)].into_iter()),
            Some((CueKind::Control(c), ms)) => return jolted([c.jolt()].into_iter().map(|(at, amp)| (ms - at, amp))),
            Some((CueKind::Count(c), ms)) => return jolted(c.jolts().into_iter().map(|(at, amp)| (ms - at, amp))),
            Some((CueKind::Guard(_), ms)) => return jolted([(ms - Guard::HIT, 7.0)].into_iter()),
            Some((CueKind::Stamp(s), ms)) => return jolted(s.jolts().into_iter().map(|(at, amp)| (ms - at, amp))),
            _ => return (0.0, 0.0),
        };
        let (s, w) = (ms - Clash::HIT, c.weight());
        let dur = 220.0 + 300.0 * w;
        if !(0.0..dur).contains(&s) {
            return (0.0, 0.0);
        }
        let a = (4.0 + 17.0 * w) * (1.0 - s / dur).powf(1.6);
        let (ux, uy) = c.dir();
        (
            (ux * 0.8 + (s / 9.0).sin() * 0.7) * a * (s / 17.0).cos(),
            (uy * 0.8 + (s / 12.0).cos() * 0.7) * a * (s / 15.0).cos(),
        )
    }

    /// The LP to display: counts towards the new value during an LP cue.
    pub fn shown_lp(&self, p: PlayerId, now: Instant) -> i32 {
        if let Some((CueKind::Lp { player, from, to, .. }, t)) = self.current(now)
            && *player == p
        {
            // EDOPro shows the change first, then counts.
            let k = ((t - 0.3) / 0.4).clamp(0.0, 1.0);
            return from + ((to - from) as f32 * k).round() as i32;
        }
        if let Some((CueKind::Life(l), ms)) = self.current_ms(now)
            && let Some(lp) = l.lp(p, ms)
        {
            return lp;
        }
        if let Some((CueKind::Clash(c), ms)) = self.current_ms(now)
            && let Some((player, from, to)) = c.damage
            && player == p
        {
            let k = ((c.motion(ms) - c.lp_at()) / (Clash::LP_END - Clash::LP_AT)).clamp(0.0, 1.0);
            return from + ((to - from) as f32 * k).round() as i32;
        }
        self.shown_lp[p]
    }

    /// Cards that left the field but are still drawn in their zones,
    /// waiting for their turn to fly to the graveyard.
    pub fn ghosts(&self) -> Vec<Ghost> {
        self.queue
            .iter()
            .flat_map(|c| {
                let one = match c.kind {
                    CueKind::ToGrave(g) => Some(g),
                    CueKind::Draw(Drawn { from: Some(g), .. }) => Some(g),
                    CueKind::Control(Control { from, .. }) => Some(from),
                    _ => None,
                };
                // Shown in its GY till it is revived.
                let revived = match &c.kind {
                    CueKind::Summon(s) => s.cards.iter().filter_map(|c| Some(Ghost::new(c.card, pile(c.grave?, Location::Grave), c.at))).collect(),
                    _ => Vec::new(),
                };
                one.into_iter().chain(wrecks(&c.kind).into_iter().map(|w| w.ghost)).chain(revived).filter(|g| !matches!(g.at.loc, Location::Deck | Location::Hand))
            })
            .collect()
    }

    /// Mark the queued cards leaving for the GY that are Tokens: they pop
    /// in their zones instead. Tokens
    /// Summoned pop up, all of them together.
    pub fn mark_tokens(&mut self, is_token: impl Fn(CardId) -> bool) {
        for cue in &mut self.queue {
            if let CueKind::Summon(s) = &mut cue.kind
                && matches!(s.how, Arrive::Special | Arrive::Become)
                && s.cards.iter().all(|c| is_token(c.card))
            {
                s.how = Arrive::Token;
                cue.dur = s.dur();
            }
            Self::pop_tokens(cue, &is_token);
            let dead: &mut [Wreck] = match &mut cue.kind {
                CueKind::Clash(c) => &mut c.dead,
                CueKind::Wreck(w) => std::slice::from_mut(w),
                CueKind::Summon(s) => &mut s.used,
                _ => &mut [],
            };
            for w in dead.iter_mut().filter(|w| is_token(w.ghost.card)) {
                w.ghost.token = true;
                w.pile = None;
            }
        }
    }

    /// Queue one cue for the numbers that changed on field cards between
    /// `before` and `after` (the same card in the same zone): counters
    /// placed or removed, turn timers counting down. It plays before the
    /// last batch's new-turn banner, if any (a timer counts in the End
    /// Phase), else after everything else.
    pub fn push_ticks(&mut self, before: &[FieldMarks], after: &[FieldMarks]) {
        if self.instant {
            return;
        }
        let mut ticks = Vec::new();
        for &(r, card, now) in after {
            let Some(&(_, _, was)) = before.iter().find(|(br, bc, _)| *br == r && *bc == card) else { continue };
            let counter = |m: &Marks| m.spell.map(|(n, max)| (n, max, true)).or(m.other.map(|n| (n, None, false)));
            let pairs = [
                (Badge::Timer, was.timer.map(|t| (t.left, Some(t.of), false)), now.timer.map(|t| (t.left, Some(t.of), false))),
                (Badge::Doom, was.doom.map(|t| (t.left, Some(t.of), false)), now.doom.map(|t| (t.left, Some(t.of), false))),
                (Badge::Counter, counter(&was), counter(&now)),
            ];
            for (badge, a, b) in pairs {
                let (from, to) = (a.map_or(0, |x| x.0), b.map_or(0, |x| x.0));
                // A timer that just started or ran out isn't a tick.
                if from == to || (badge != Badge::Counter && (a.is_none() || b.is_none())) {
                    continue;
                }
                let (max, spell) = b.or(a).map_or((None, false), |x| (x.1, x.2));
                ticks.push(Tick { at: r, badge, from, to, max, spell, card });
            }
        }
        if ticks.is_empty() {
            return;
        }
        let sfx = if ticks.iter().any(|t| t.to > t.from) { Sfx::AddCounter } else { Sfx::RemoveCounter };
        let cue = Cue::new(CueKind::Ticks(ticks), TICKS, Some(sfx));
        match self.turn_cue.take().filter(|&i| i <= self.queue.len()) {
            Some(i) => self.queue.insert(i, cue),
            None => self.queue.push_back(cue),
        }
    }

    /// A number changing on the badge `badge` of the card at `at`: its old
    /// and new values, and how far through its cue is (`None`: waiting, so
    /// the old value still shows).
    pub fn tick_of(&self, at: CardRef, badge: Badge, now: Instant) -> Option<(Tick, Option<f32>)> {
        if let Some((CueKind::Ticks(ts), t)) = self.current(now)
            && let Some(tk) = ts.iter().find(|tk| tk.at == at && tk.badge == badge)
        {
            return Some((*tk, Some(t)));
        }
        self.queue.iter().find_map(|c| match &c.kind {
            CueKind::Ticks(ts) => ts.iter().find(|tk| tk.at == at && tk.badge == badge).map(|tk| (*tk, None)),
            _ => None,
        })
    }

    /// The zones with a tick queued or playing (see [`Fx::tick_of`]).
    pub fn ticking_cards(&self, now: Instant) -> Vec<(CardRef, CardId)> {
        let active = self.current(now).map(|(k, _)| k);
        active
            .into_iter()
            .chain(self.queue.iter().map(|c| &c.kind))
            .filter_map(|k| match k {
                CueKind::Ticks(ts) => Some(ts.iter().map(|t| (t.at, t.card))),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// Queue the cues for `events`, produced by one action that turned the
    /// players' state from `before` into `after`.
    pub fn push_events(&mut self, events: &[Event], before: &[Player; 2], after: &[Player; 2]) {
        if self.instant {
            for e in events {
                if let Event::LpChanged { player, lp, .. } | Event::SavedAtZero { player, lp, .. } = e {
                    self.shown_lp[*player] = *lp;
                }
            }
            return;
        }
        self.turn_cue = None;
        self.batch = self.queue.len();
        self.resolved.clear();
        self.acted.clear();
        self.cut = None;
        (self.turned, self.struck, self.counting) = (None, None, None);
        let mut ghosted: Vec<CardRef> = Vec::new();
        // Each player's LP as of the events so far: the engine stops LP at
        // 0 but reports the whole hit, so a final blow's `lp - delta` would
        // count up from above the LP they had.
        let mut lp_now = [before[0].lp, before[1].lp];
        // The zone of the card being activated: where it stays, else where
        // it was set, else (from the hand) the first free zone, which is
        // where the engine puts it.
        let mut activated: Option<(CardId, CardRef)> = None;
        // Hand slots of cards that left them already accounted for.
        let mut discarded: Vec<CardRef> = Vec::new();
        // A card leaving field zone `at` (as it was before) for the GY.
        let leave_to = |at: CardRef, card: CardId, sfx: Option<Sfx>, to: CardRef| {
            let fc = match at.loc {
                Location::Monster => before[at.player].monsters[at.idx].as_ref(),
                Location::FieldZone => before[at.player].field_zone.as_ref(),
                _ => before[at.player].spell_traps[at.idx].as_ref(),
            };
            let pos = fc.map_or(Position::FaceUpAttack, |f| f.position);
            Cue::new(
                CueKind::ToGrave(Ghost {
                    card,
                    at,
                    defense: !pos.is_attack() && at.loc == Location::Monster,
                    // Activated cards are face-up by the time they leave.
                    face_down: !pos.is_face_up() && at.loc == Location::Monster,
                    nth: 0,
                    token: false,
                    token_from: fc.and_then(|f| f.token_from), aloft: false,
                    to,
                }),
                TO_GRAVE,
                sfx,
            )
        };
        // To its owner's, whoever controlled it.
        let leave = |at: CardRef, card: CardId, sfx: Option<Sfx>| leave_to(at, card, sfx, pile_of(before, after, at.player, card).unwrap_or(pile(at.player, Location::Grave)));
        // Where `card` was on the field before, on either side (a card
        // goes to its owner's hand or pile, whoever controlled it).
        let on_field = |card: CardId, ghosted: &[CardRef]| {
            (0..2).find_map(|q| gone_zone_of(before, after, q, card, ghosted)).map(|(r, _)| r)
        };
        // Monsters turned face-up earlier in this batch (a face-down monster
        // flipped by an attack): they leave the field face-up.
        let mut flipped_now: Vec<CardRef> = Vec::new();
        // Those Flip Summoned in it: in Attack Position too.
        let mut stood_up: Vec<CardRef> = Vec::new();
        // The Spell resolving (or just activated), and its player.
        let mut spell: Option<(PlayerId, CardId)> = None;
        // Its last link resolved in this batch.
        let mut chain_over = false;
        // This batch's own cues: what a Summon takes over.
        let first_cue = self.queue.len();
        self.paid = None;
        let hands = [before[0].hand.len(), before[1].hand.len()];
        // `card` arriving at `at`, `set` face-down (as it lies there now,
        // unless it's gone again).
        let arrival = |card: CardId, at: CardRef, set: bool| {
            let landed = after[at.player].monsters.get(at.idx).and_then(|m| m.as_ref()).filter(|m| duel_core::ridden::same(m.card, card) && at.loc == Location::Monster);
            Arrival {
                card,
                at,
                defense: landed.map_or(set && at.loc == Location::Monster, |m| !m.position.is_attack()),
                face_down: landed.map_or(set, |m| !m.position.is_face_up()),
                from: None,
                grave: None,
            }
        };
        // The same, played from the hand.
        let played = |card: CardId, at: CardRef, set: bool| {
            let hand = &before[at.player].hand;
            let copies = |pl: &Player| pl.hand.iter().filter(|&&c| c == card).count();
            let left = copies(&before[at.player]) > copies(&after[at.player]);
            Arrival { from: (0..hand.len()).find(|&i| left && hand[i] == card).map(|i| (i, 0)), ..arrival(card, at, set) }
        };
        let summon = |how: Arrive, card: Arrival, used: Vec<Wreck>, spell: Option<CardRef>| {
            let s = Summon { how, cards: vec![card], used, spell, hands, ace: None, sigil: None };
            Cue::new(CueKind::Summon(s.clone()), s.dur(), None)
        };
        for (i, e) in events.iter().enumerate() {
            self.blame(e);
            if matches!(e, Event::TurnStart { .. } | Event::PhaseChanged { .. }) {
                self.phase_no += 1;
            }
            if matches!(e, Event::TurnStart { .. }) {
                self.fell = Default::default();
            }
            if let Event::Destroyed { player, card, .. } = e
                && self.fire.contains(card)
                && let Some((at, _)) = left_zone_of(before, after, *player, *card, &ghosted)
            {
                self.fell[*player].push(at);
            }
            if !matches!(e, Event::Counted { .. } | Event::Banished { .. }) {
                self.count(first_cue);
            }
            let mut cue = match e {
                Event::DuelStart { .. } => continue,
                Event::TurnStart { player, .. } => {
                    self.turn_cue.get_or_insert(self.queue.len());
                    Cue::new(
                    CueKind::Banner(if *player == HUMAN { "Your Turn" } else { "Opponent's Turn" }.into()),
                    BANNER,
                    Some(Sfx::NextTurn),
                )
                }
                Event::PhaseChanged { phase, .. } => {
                    Cue::new(
                    CueKind::Banner(format!("{} Phase", phase.label())),
                    PHASE_BANNER,
                    Some(Sfx::Phase),
                )
                }
                Event::PhaseSkipped { phase, .. } => Cue::new(CueKind::Banner(format!("{} Phase skipped", phase.label())), PHASE_BANNER, None),
                Event::Draw { player, card } => {
                    // Drawn cards go to the end of the hand, so this one is
                    // the copy before any drawn later in the same batch.
                    let p = *player;
                    let nth = travel::slot(after, &events[i + 1..], p, *card);
                    Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: None }), DRAW, Some(Sfx::Draw))
                }
                Event::Summon { player, card, zone, set } => {
                    let to = played(*card, CardRef::monster(*player, *zone), *set);
                    // Its Tributes, just before it (what was equipped to
                    // them left in between).
                    let tributes: Vec<(PlayerId, CardId)> = if *set {
                        Vec::new()
                    } else {
                        tributed(&events[..i])
                    };
                    let used: Vec<Wreck> = tributes.into_iter().map(|(p, c)| self.claim(first_cue, before, after, p, c, &mut ghosted)).collect();
                    summon(if *set { Arrive::Set } else if used.is_empty() { Arrive::Normal } else { Arrive::Tribute }, to, used, None)
                }
                Event::SetSpellTrap { player, zone, card, field } => {
                    let at = if *field { CardRef::field_zone(*player) } else { CardRef::spell_trap(*player, *zone) };
                    summon(Arrive::Set, played(*card, at, true), Vec::new(), None)
                }
                Event::FlipSummon { player, zone, card } => {
                    stood_up.push(CardRef::monster(*player, *zone));
                    summon(Arrive::Flip, arrival(*card, CardRef::monster(*player, *zone), false), Vec::new(), None)
                }
                Event::Flip { player, zone, .. } => {
                    let at = CardRef::monster(*player, *zone);
                    flipped_now.push(at);
                    let pos = |s: &[Player; 2]| s[*player].monsters[*zone].as_ref().map(|m| m.position);
                    let was = pos(before).filter(|p| !p.is_face_up()).unwrap_or(Position::FaceDownDefense);
                    self.turns(before, after, at, (!was.is_attack(), false));
                    continue;
                }
                // With no activation, it is shown as one all the same.
                Event::Applies { card, at, .. } => {
                    if cast::goes_on(&events[..=i]) {
                        continue;
                    }
                    let at = cast::seen(*at);
                    let kind = match self.kinds.get(card) {
                        Some(CardKind::Trap) => CastKind::Trap,
                        Some(CardKind::Monster) => CastKind::Monster,
                        None if at.loc == Location::Monster => CastKind::Monster,
                        _ => CastKind::Spell,
                    };
                    let cast = Cast { kind, card: *card, at, defense: lies_defense(before, after, at), was_set: false, hand: hands[at.player], targets: Vec::new(), link: 0, from: None, spent: false };
                    let dur = cast.dur();
                    Cue::new(CueKind::Cast(cast), dur, None)
                }
                Event::Activate { player, card, targets, link, from } => {
                    let p = *player;
                    spell = Some((p, *card));
                    // A sigil or curse has no zone on the field to light.
                    let sigil = *card >= duel_core::SIGIL_ID_BASE;
                    // Played from the hand (another copy may be set already:
                    // that zone isn't this one).
                    let held = |pl: &Player| pl.hand.iter().filter(|&&c| c == *card).count();
                    let monster = self.kinds.get(card) == Some(&CardKind::Monster);
                    let from_hand = held(&before[p]) > held(&after[p]) && !monster;
                    // Up out of a pile (Sangan, in the GY), or what the
                    // engine says of a monster's effect.
                    let told = from.filter(|r| monster || matches!(r.loc, Location::Grave | Location::Banished)).map(cast::seen);
                    let zone = told.or_else(|| monster.then(|| Self::monster_at(before, after, p, *card)).flatten())
                        .or_else(|| new_spell_zone(&before[p], &after[p], p, *card))
                        .or_else(|| from_hand.then(|| before[p].free_spell_trap_zone().map(|z| CardRef::spell_trap(p, z))).flatten())
                        .or_else(|| spell_zone_of(&after[p], p, *card))
                        .or_else(|| spell_zone_of(&before[p], p, *card))
                        // A flip effect: the monster's zone.
                        .or_else(|| field_zone_of(&before[p], p, *card, &[]).map(|(r, _)| r))
                        .or_else(|| before[p].free_spell_trap_zone().map(|z| CardRef::spell_trap(p, z)))
                        .filter(|_| !sigil);
                    activated = zone.filter(|z| matches!(z.loc, Location::Monster | Location::SpellTrap | Location::FieldZone)).map(|z| (*card, z));
                    let mut aimed: Vec<(CardRef, CardId)> = Vec::new();
                    for &r in targets.iter().filter(|r| !matches!(r.loc, Location::Hand | Location::Deck | Location::Extra)) {
                        // A pile is pointed at once.
                        let pile = matches!(r.loc, Location::Grave | Location::Banished);
                        if !aimed.iter().any(|&(a, _)| a == r || (pile && a.player == r.player && a.loc == r.loc)) {
                            aimed.push((r, card_in(before, after, r)));
                        }
                    }
                    if *link <= 1 {
                        self.links.clear();
                        self.stamped.clear();
                    }
                    self.links.push(Linked { n: *link, player: p, card: *card, at: zone, targets: aimed.clone() });
                    if let Some(at) = zone {
                        // Not the effect of a Field Spell already there.
                        let old = before[p].field_zone.as_ref().filter(|f| f.position.is_face_up());
                        let field = at.loc == Location::FieldZone && (from_hand || old.is_none_or(|f| f.card != *card));
                        if field {
                            self.mats.retain(|m| m.0 != p);
                            self.mats.push((p, old.map(|f| f.card)));
                        }
                        let kind = match self.kinds.get(card) {
                            _ if field => CastKind::Field,
                            Some(CardKind::Trap) => CastKind::Trap,
                            Some(CardKind::Monster) => CastKind::Monster,
                            None if at.loc == Location::Monster => CastKind::Monster,
                            _ => CastKind::Spell,
                        };
                        let was = match at.loc {
                            Location::SpellTrap => before[p].spell_traps[at.idx].as_ref(),
                            Location::FieldZone => before[p].field_zone.as_ref(),
                            _ => None,
                        };
                        // Its effect in the hand, and it is what was discarded for it.
                        let spent = if kind == CastKind::Monster && at.loc == Location::Hand { self.spent(first_cue, events, i, before, after, p, *card, &mut discarded) } else { None };
                        let at = spent.map_or(at, |g| g.at);
                        let cast = Cast {
                            kind,
                            card: *card,
                            at,
                            defense: lies_defense(before, after, at),
                            was_set: was.is_some_and(|f| duel_core::ridden::same(f.card, *card) && !f.position.is_face_up()),
                            hand: hands[p],
                            targets: aimed,
                            link: *link,
                            // Straight up out of the hand, then dropped.
                            from: played(*card, at, false).from.filter(|_| from_hand),
                            spent: spent.is_some(),
                        };
                        let dur = cast.dur();
                        self.queue.push_back(Cue::new(CueKind::Cast(cast), dur, None));
                        self.queue.extend(spent.map(travel::to_pile));
                        continue;
                    }
                    if sigil {
                        self.sigil(p, *card, *link, aimed.into_iter().map(|t| t.0).collect());
                        continue;
                    }
                    Cue::new(
                        CueKind::Showcase {
                            card: *card,
                            style: ShowStyle::Activate,
                            glow: None,
                            at: None,
                            token_from: None,
                        },
                        ACTIVATE,
                        Some(Sfx::Activate),
                    )
                }
                Event::SentToGrave { player, card } => {
                    let from = match activated {
                        Some((c, z)) if c == *card && z.player == *player && !ghosted.contains(&z) => Some(z),
                        _ => gone_zone_of(before, after, *player, *card, &ghosted).map(|(r, _)| r),
                    };
                    // From the hand it goes like a discard; or from the
                    // Deck.
                    let to = pile_of(before, after, *player, *card).unwrap_or(pile(*player, Location::Grave));
                    if from.is_none()
                        && let Some(g) = travel::from_hand_or(before, after, *player, *card, &mut discarded, to, &[Location::Deck])
                    {
                        self.queue.push_back(travel::to_pile(g));
                        continue;
                    }
                    let again = || left_zone_of(before, after, *player, *card, &ghosted).map(|(r, _)| r).filter(|r| matches!(r.loc, Location::SpellTrap | Location::FieldZone));
                    let Some(from) = from.or_else(again) else { continue };
                    ghosted.push(from);
                    leave(from, *card, None)
                }
                Event::Tribute { player, card } => {
                    let Some((at, _)) = left_zone_of(before, after, *player, *card, &ghosted) else {
                        // Tributed from the hand (Valkyrion the Magna
                        // Warrior): it goes like a discard.
                        let to = pile_of(before, after, *player, *card).unwrap_or(pile(*player, Location::Grave));
                        self.queue.extend(travel::in_hand(before, after, *player, *card, &mut discarded, to, false).map(travel::to_pile));
                        continue;
                    };
                    ghosted.push(at);
                    leave(at, *card, None)
                }
                // Discards wait their turn (a cost's discard after the
                // activation it pays for), the card held in the hand till
                // it flies (see `Fx::hand_held`).
                Event::Discard { .. } if self.paid == Some(i) => continue,
                Event::Discard { player, card } => {
                    let to = pile_of(before, after, *player, *card).unwrap_or(pile(*player, Location::Grave));
                    let Some(ghost) = travel::in_hand(before, after, *player, *card, &mut discarded, to, false) else { continue };
                    travel::to_pile(ghost)
                }
                // The mark flies from the Equip Card to its monster.
                Event::Equip { player, card, to } => {
                    let from = match activated {
                        Some((c, z)) if c == *card => Some(z),
                        _ => spell_zone_of(&after[*player], *player, *card),
                    };
                    match from {
                        Some(from) if to.loc == Location::Monster => {
                            let on = |s: &[Player; 2]| s[to.player].monsters[to.idx].as_ref().map(|m| Body { card: m.card, at: *to, defense: !m.position.is_attack() });
                            let Some(body) = on(after).or_else(|| on(before)) else { continue };
                            let mut others = alter::worn(before, after, *to);
                            others.extend(self.queue.iter().skip(first_cue).filter_map(|c| match &c.kind {
                                CueKind::Equip(e) if e.to.at == *to => Some((e.from, e.card)),
                                _ => None,
                            }));
                            others.retain(|o| o.0 != from);
                            let e = Equipped { from, card: *card, to: body, others, change: None, barred: false, low: false };
                            Cue::new(CueKind::Equip(e.clone()), e.dur(), None)
                        }
                        _ => Cue::sound(Sfx::Equip),
                    }
                }
                Event::Attack { player, attacker, target } => {
                    let to = match target {
                        AttackTarget::Monster(z) => Some(CardRef::monster(1 - player, *z)),
                        AttackTarget::Direct => None,
                    };
                    Cue::new(CueKind::Attack { from: CardRef::monster(*player, *attacker), to }, ATTACK, Some(Sfx::Whoosh))
                }
                Event::Battled { attacker, card, atk, defender, against, defense } => {
                    // Nothing came between the attack and the battle: no
                    // arrow, the attacker goes straight for its target.
                    if self.queue.back().is_some_and(|c| matches!(c.kind, CueKind::Attack { from, .. } if from == *attacker)) {
                        self.queue.pop_back();
                    }
                    self.fought = std::iter::once((*attacker, *card)).chain(*defender).collect();
                    let clash = Clash {
                        attacker: *attacker,
                        card: *card,
                        atk: *atk,
                        target: *defender,
                        against: *against,
                        defense: *defense,
                        dead: Vec::new(),
                        damage: None,
                        blocked: None,
                        saved: Vec::new(),
                    };
                    Cue::new(CueKind::Clash(clash.clone()), clash.dur(), None)
                }
                // By battle: it breaks up where the clash left it.
                Event::Destroyed { player, card, battle: true } => {
                    let one = |r: CardRef| before[r.player].monsters.get(r.idx).and_then(|m| m.as_ref()).is_some_and(|m| duel_core::ridden::same(m.card, *card));
                    let fighter = |mine: bool| self.fought.iter().find(|&&(r, c)| c == *card && (r.player == *player) == mine && one(r) && !ghosted.contains(&r)).map(|f| f.0);
                    let at = fighter(true)
                        .or_else(|| fighter(false))
                        .or_else(|| left_zone_of(before, after, *player, *card, &ghosted).map(|(r, _)| r));
                    let Some(at) = at else {
                        self.queue.push_back(Cue::sound(Sfx::Destroyed));
                        continue;
                    };
                    ghosted.push(at);
                    let Cue { kind: CueKind::ToGrave(mut ghost), .. } = leave(at, *card, None) else { unreachable!() };
                    if flipped_now.contains(&at) {
                        ghost.face_down = false;
                    }
                    let pile = pile_of(before, after, *player, *card);
                    let wreck = Wreck { ghost, pile };
                    // What it wore goes after it.
                    let equips = self.unworn(first_cue, before, after, at);
                    let clash = self.queue.iter_mut().rev().find(|c| !matches!(c.kind, CueKind::ToGrave(_) | CueKind::Ruin(_) | CueKind::Sound));
                    if let Some(Cue { kind: CueKind::Clash(c), dur, .. }) = clash
                        && (c.attacker == at || c.target.is_some_and(|t| t.0 == at))
                    {
                        c.dead.push(wreck);
                        *dur = c.dur();
                    } else {
                        self.queue.push_back(Cue::new(CueKind::Wreck(wreck), WRECK, Some(Sfx::Destroyed)));
                    }
                    self.follow(at, equips);
                    continue;
                }
                Event::Destroyed { player, card, .. } => {
                    match left_zone_of(before, after, *player, *card, &ghosted) {
                        Some((at, _)) => {
                            ghosted.push(at);
                            let mut cue = leave(at, *card, None);
                            if flipped_now.contains(&at)
                                && let CueKind::ToGrave(g) = &mut cue.kind
                            {
                                g.face_down = false;
                            }
                            if stood_up.contains(&at)
                                && let CueKind::ToGrave(g) = &mut cue.kind
                            {
                                (g.face_down, g.defense) = (false, false);
                            }
                            cue
                        }
                        None => Cue::sound(Sfx::Destroyed),
                    }
                }
                Event::LpChanged { player, delta, lp, battle, burn } => {
                    let from = if *lp == 0 { (lp - delta).min(lp_now[*player]) } else { lp - delta };
                    lp_now[*player] = *lp;
                    if *battle
                        && *delta < 0
                        && let Some(Cue { kind: CueKind::Clash(c), dur, .. }) = self.queue.back_mut()
                        && c.damage.is_none()
                    {
                        c.damage = Some((*player, from, *lp));
                        *dur = c.dur();
                        continue;
                    }
                    if *burn || *delta > 0 {
                        self.life(*burn, LpChange { player: *player, from, to: *lp }, cast::goes_on(&events[..i]));
                        continue;
                    }
                    Cue::new(
                        CueKind::Lp {
                            player: *player,
                            from,
                            to: *lp,
                        },
                        LP,
                        Some(Sfx::Damage),
                    )
                }
                Event::DamageCut { player, full, left, battle, by } => {
                    self.blocked(*player, [*full, *left], *battle, by, lp_now[*player]);
                    continue;
                }
                Event::Saved { card, at, battle, by, .. } => {
                    self.saved(first_cue, after, *at, *card, *battle, *by);
                    continue;
                }
                Event::ClockStruck { strikes, stored, .. } => {
                    self.struck = Some((*strikes, *stored));
                    continue;
                }
                Event::TurnedAround { player, card, .. } => {
                    self.turned = Some(self.medal_of(*card, *player));
                    continue;
                }
                Event::Counted { player, card, by, n, of } => {
                    let medal = self.medal_of(*by, *player);
                    self.counting.get_or_insert(Count { medal, cards: Vec::new(), of: *of }).cards.push(Counted { player: *player, card: *card, n: *n });
                    continue;
                }
                // No chain, so nothing else says which it is.
                Event::SigilApplied { player, card } => {
                    self.sigil(*player, *card, 0, Vec::new());
                    self.acted.push(*card);
                    continue;
                }
                Event::SavedAtZero { player, card, lp, .. } => {
                    // The feather says enough.
                    if !self.medals.get(card).and_then(|m| m.own).is_some_and(Own::reborn) {
                        self.sigil(*player, *card, 0, Vec::new());
                    }
                    self.used_up.push(*card);
                    self.used_up.dedup();
                    lp_now[*player] = *lp;
                    let was = self.cause.replace((*card, CastKind::Spell, None));
                    self.life(false, LpChange { player: *player, from: 0, to: *lp }, false);
                    self.cause = was;
                    continue;
                }
                Event::DuelEnd { result } => Cue::new(
                    CueKind::Banner(
                        match result {
                            DuelResult::Draw => "Draw",
                            DuelResult::Win { winner, .. } if *winner == HUMAN => "You Win",
                            DuelResult::Win { .. } => "You Lose",
                        }
                        .into(),
                    ),
                    BANNER * 2,
                    None,
                ),
                Event::PositionChanged { player, zone, position } => {
                    self.turns(before, after, CardRef::monster(*player, *zone), (!position.is_attack(), !position.is_face_up()));
                    continue;
                }
                Event::FieldActivated { .. } => continue,
                // It breaks off the chain as it resolves; one negated went
                // with its stamp.
                Event::ChainLink { player, card, link, negated } => {
                    spell = Some((*player, *card));
                    self.resolved.push(*card);
                    if *card >= duel_core::SIGIL_ID_BASE {
                        self.acted.push(*card);
                    }
                    chain_over = *link == 1;
                    let Some(k) = self.links.iter().position(|l| l.n == *link) else { continue };
                    let l = self.links.remove(k);
                    let stamped = l.at.is_some_and(|at| self.stamped.contains(&(at, l.card)));
                    // The new field comes (or, negated or gone, doesn't).
                    let turned = l.at.filter(|at| at.loc == Location::FieldZone).and_then(|at| self.mats.iter().find(|m| m.0 == at.player).copied()).map(|(p, over)| {
                        let up = after[p].field_zone.as_ref().is_some_and(|f| duel_core::ridden::same(f.card, l.card) && f.position.is_face_up());
                        let turn = FieldTurn { player: p, card: Some(l.card).filter(|_| up && !stamped && !*negated) };
                        Cue::new(CueKind::Field(turn), turn.dur(over.is_some()), None)
                    });
                    if stamped || l.at.is_none() || !(self.resolving > 1 || !l.targets.is_empty()) {
                        self.queue.extend(turned);
                        continue;
                    }
                    let (dur, sfx) = if self.resolving > 1 { (UNLINK, Some(Sfx::PackClank)) } else { (Duration::ZERO, None) };
                    self.queue.push_back(Cue::new(CueKind::Unlink { link: *link }, dur, sfx));
                    self.queue.extend(turned);
                    continue;
                }
                Event::ChainResolving { links } => {
                    self.resolving = *links;
                    continue;
                }
                // (Cards on the field looked at are told this way.)
                Event::Revealed { player, card } if self.looked(after, *player, *card) => continue,
                Event::Revealed { card, .. } => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Reveal,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Flip),
                ),
                Event::HandRevealed { .. } => continue,
                // Only the one who looked sees which card.
                Event::Looked { viewer, card, .. } if *viewer == HUMAN => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Reveal,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Flip),
                ),
                Event::Looked { .. } => continue,
                // The materials are the cards that went to the GY (or were
                // banished) since the chain link began, but the Spell.
                Event::FusionSummon { player, card, zone } => {
                    let from = events[..i]
                        .iter()
                        .rposition(|e| matches!(e, Event::ChainLink { .. } | Event::ChainResolving { .. } | Event::Activate { .. }))
                        .map_or(0, |k| k + 1);
                    let cast = spell.map(|(_, c)| c);
                    // Nor what was equipped to them.
                    let equips: Vec<CardId> = self.queue.iter().skip(first_cue).filter_map(|c| match c.kind {
                        CueKind::ToGrave(g) if matches!(g.at.loc, Location::SpellTrap | Location::FieldZone) => Some(g.card),
                        _ => None,
                    }).collect();
                    let materials: Vec<(PlayerId, CardId)> = events[from..i]
                        .iter()
                        .filter_map(|e| match e {
                            Event::SentToGrave { player, card } | Event::Banished { player, card, .. } if Some(*card) != cast && !equips.contains(card) => Some((*player, *card)),
                            _ => None,
                        })
                        .collect();
                    let used: Vec<Wreck> = materials.into_iter().map(|(p, c)| self.claim(first_cue, before, after, p, c, &mut ghosted)).collect();
                    let by = spell.and_then(|(p, c)| spell_zone_of(&before[p], p, c));
                    let to = arrival(*card, CardRef::monster(*player, *zone), false);
                    match self.at_work().filter(|m| m.is(Own::Arch) && used.is_empty()) {
                        None => summon(Arrive::Fusion, to, used, by),
                        gate => {
                            let mut cue = summon(Arrive::Arch, to, used, None);
                            if let CueKind::Summon(s) = &mut cue.kind {
                                s.sigil = gate;
                            }
                            cue
                        }
                    }
                }
                Event::RitualSummon { player, card, zone } => {
                    let used = tributed(&events[..i]).into_iter().map(|(p, c)| self.claim(first_cue, before, after, p, c, &mut ghosted)).collect();
                    let by = spell.and_then(|(p, c)| spell_zone_of(&before[p], p, c));
                    summon(Arrive::Ritual, played(*card, CardRef::monster(*player, *zone), false), used, by)
                }
                Event::SpecialSummon { player, card, zone } => {
                    let at = CardRef::monster(*player, *zone);
                    let mut to = Arrival { grave: travel::revived(before, after, at, *card), ..arrival(*card, at, false) };
                    let ace = Ace::of(*card).is_some();
                    if ace && to.grave.is_none() {
                        to.from = played(*card, at, false).from;
                    }
                    let own = |m: &Medal| match m.own? {
                        Own::Circle => Some(Arrive::Circle),
                        Own::Hands if to.grave.is_some() => Some(Arrive::Hands),
                        _ => None,
                    };
                    let sigil = self.at_work().filter(|m| !ace || own(m).is_some());
                    let how = if let Some(how) = sigil.as_ref().and_then(own) { how } else if sigil.is_some() { Arrive::Become } else if to.grave.is_some() { Arrive::Revive } else { Arrive::Special };
                    // Several at once: one just after another.
                    if let Some(Cue { kind: CueKind::Summon(s), dur, .. }) = self.queue.back_mut()
                        && s.how == how
                        && s.sigil == sigil
                        && s.ace.is_none()
                        && !ace
                    {
                        s.cards.push(to);
                        *dur = s.dur();
                        continue;
                    }
                    let mut cue = summon(how, to, Vec::new(), None);
                    if let CueKind::Summon(s) = &mut cue.kind {
                        s.sigil = sigil;
                    }
                    cue
                }
                // Off the field into the hand: it flies from its zone to its
                // slot there, like a draw from the Deck.
                Event::ReturnedToHand { player, card } => {
                    let p = *player;
                    let Some(at) = on_field(*card, &ghosted) else {
                        self.queue.push_back(Cue::sound(Sfx::Set));
                        continue;
                    };
                    ghosted.push(at);
                    let Cue { kind: CueKind::ToGrave(ghost), .. } = leave(at, *card, None) else { unreachable!() };
                    let nth = travel::slot(after, &events[i + 1..], p, *card);
                    Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: Some(ghost) }), TO_GRAVE, None)
                }
                Event::ReturnedToDeck { player, card, .. } | Event::ReturnedToExtra { player, card } => {
                    let to = pile(*player, if matches!(e, Event::ReturnedToExtra { .. }) { Location::Extra } else { Location::Deck });
                    if let Some(at) = on_field(*card, &ghosted) {
                        ghosted.push(at);
                        leave_to(at, *card, None, to)
                    } else if let Some(g) = travel::from_hand_or(before, after, *player, *card, &mut discarded, to, &[Location::Grave, Location::Banished]) {
                        travel::to_pile(g)
                    } else {
                        Cue::sound(Sfx::Set)
                    }
                }
                Event::DeckShuffled { player } => {
                    // Both Decks at once.
                    if let Some(Cue { kind: CueKind::Shuffle(who), .. }) = self.queue.back_mut() {
                        who[*player] = true;
                        continue;
                    }
                    Cue::new(CueKind::Shuffle([*player == 0, *player == 1]), travel::SHUFFLE, None)
                }
                // From wherever it was to its owner's banished pile.
                Event::Banished { player, card, .. } => {
                    let to = pile_of(before, after, *player, *card).filter(|r| r.loc == Location::Banished).unwrap_or(pile(*player, Location::Banished));
                    if let Some(at) = on_field(*card, &ghosted) {
                        ghosted.push(at);
                        leave_to(at, *card, None, to)
                    } else if before[*player].graveyard.contains(card) {
                        travel::to_pile(Ghost::new(*card, pile(*player, Location::Grave), to))
                    } else if let Some(g) = travel::from_hand_or(before, after, *player, *card, &mut discarded, to, &[Location::Deck]) {
                        travel::to_pile(g)
                    } else if self.counted_out(*player, *card) {
                        continue;
                    } else {
                        Cue::sound(Sfx::Banished)
                    }
                }
                // From the Deck, seen by no one: only the sound.
                Event::BanishedFaceDown { .. } => Cue::sound(Sfx::Set),
                // Like EDOPro's MSG_TOSS_COIN popup: every result at once.
                Event::CoinToss { results, .. } => Cue::new(
                    CueKind::Coin { results: results.clone() },
                    coin_duration(results.len()),
                    Some(Sfx::Coin),
                ),
                // The human's own call needs no banner: they just made it.
                Event::CoinCalled { player, heads } if *player != HUMAN => Cue::new(
                    CueKind::Banner(format!("Opponent called {}", coin_face(*heads))),
                    BANNER,
                    None,
                ),
                Event::CoinCalled { .. } => continue,
                Event::Declared { player, label, .. } if *player != HUMAN => Cue::new(
                    CueKind::Banner(format!("Opponent declared {}", declared_label(*player, label))),
                    BANNER,
                    None,
                ),
                Event::Declared { .. } => continue,
                Event::TurnSkipped { player } => Cue::new(
                    CueKind::Banner(if *player == HUMAN { "Your turn is skipped".into() } else { "Opponent's turn is skipped".into() }),
                    BANNER,
                    None,
                ),
                Event::Negated { player, card, by } if *card < duel_core::SIGIL_ID_BASE => match self.stamp(before, after, *player, *card, *by) {
                    Some(cue) => cue,
                    None => continue,
                },
                Event::Negated { card, .. } => Cue::new(
                    CueKind::Showcase {
                        card: *card,
                        style: ShowStyle::Activate,
                        glow: None,
                        at: None,
                        token_from: None,
                    },
                    SHOWCASE,
                    Some(Sfx::Destroyed),
                ),
                // Taken (Change of Heart) or given back.
                Event::ControlChanged { player, card, zone } => {
                    let to = CardRef::monster(*player, *zone);
                    let landed = after[*player].monsters.get(*zone).and_then(|m| m.as_ref()).filter(|m| duel_core::ridden::same(m.card, *card));
                    // That very one, of several alike.
                    let same = before[1 - *player].monsters.iter().enumerate().find_map(|(z, m)| m.as_ref().filter(|m| landed.is_some_and(|l| l.uid == m.uid)).map(|m| (CardRef::monster(1 - *player, z), m)));
                    let was = same.or_else(|| left_zone_of(before, after, 1 - *player, *card, &ghosted)).filter(|(r, _)| r.loc == Location::Monster);
                    if let (Some(now), Some((from, m))) = (landed, was) {
                        ghosted.push(from);
                        let ghost = Ghost {
                            card: *card,
                            at: from,
                            defense: !m.position.is_attack(),
                            face_down: !m.position.is_face_up(),
                            nth: 0,
                            token: false,
                            token_from: m.token_from, aloft: false,
                            to,
                        };
                        let c = Control {
                            from: ghost,
                            to,
                            now: (!now.position.is_attack(), !now.position.is_face_up()),
                            home: now.owner.is_none_or(|o| o == *player),
                            by: spell.and_then(|(p, c)| spell_zone_of(&after[p], p, c).or_else(|| spell_zone_of(&before[p], p, c))),
                        };
                        self.queue.push_back(Cue::new(CueKind::Control(c), c.dur(), None));
                        continue;
                    }
                    Cue::new(
                        CueKind::Showcase {
                            card: *card,
                            style: ShowStyle::Reveal,
                            glow: landed.map(|_| CardRef::monster(*player, *zone)),
                            at: landed.map(|_| CardRef::monster(*player, *zone)),
                            token_from: None,
                        },
                        SHOWCASE,
                        Some(Sfx::Summon),
                    )
                }
                // From a GY (Magician of Faith) or the banished pile it
                // rises, then flies to its slot in the hand; from the Deck
                // it's drawn.
                Event::AddedToHand { player, card } => {
                    let p = *player;
                    let nth = travel::slot(after, &events[i + 1..], p, *card);
                    let from = [(p, Location::Grave), (1 - p, Location::Grave), (p, Location::Banished)].into_iter().find_map(|(q, loc)| travel::left(before, after, q, *card, loc));
                    match from {
                        Some(at) => Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: Some(Ghost::new(*card, at, at)) }), TO_GRAVE, None),
                        None if travel::left(before, after, p, *card, Location::Deck).is_some() && self.fetch(p, *card, nth) => continue,
                        None if travel::left(before, after, p, *card, Location::Deck).is_some() => Cue::new(CueKind::Draw(Drawn { player: p, card: *card, nth, from: None }), DRAW, Some(Sfx::Draw)),
                        None => Cue::sound(Sfx::Draw),
                    }
                }
                Event::Placed { .. } => Cue::sound(Sfx::Set),
                Event::BattlePhaseEnded { .. } => continue,
                Event::DiceRolled { player, result } => {
                    Cue::new(CueKind::Dice { player: *player, result: (*result).clamp(1, 6) }, DICE, Some(Sfx::Dice))
                }
                Event::AttackNegated { .. } => Cue::new(CueKind::Banner("Attack negated".into()), BANNER, Some(Sfx::Destroyed)),
                // Redirected (Shift, Ancient Lamp): the arrow again, to the
                // new target.
                Event::AttackChanged { player, attacker, target, own } => {
                    let from = CardRef::monster(*player, *attacker);
                    let to = match target {
                        AttackTarget::Monster(z) => Some(CardRef::monster(if *own { *player } else { 1 - player }, *z)),
                        AttackTarget::Direct => None,
                    };
                    Cue::new(CueKind::Attack { from, to }, ATTACK, Some(Sfx::Whoosh))
                }
            };
            // A Set card leaves face-down: only then is it seen (or, back in
            // the opponent's hand, never).
            if let CueKind::ToGrave(g) | CueKind::Draw(Drawn { from: Some(g), .. }) = &mut cue.kind {
                let was = match g.at.loc {
                    Location::SpellTrap => before[g.at.player].spell_traps[g.at.idx].as_ref(),
                    Location::FieldZone => before[g.at.player].field_zone.as_ref(),
                    _ => None,
                };
                g.face_down |= was.is_some_and(|f| duel_core::ridden::same(f.card, g.card) && !f.position.is_face_up()) && activated.is_none_or(|(_, z)| z != g.at);
            }
            if let CueKind::Summon(s) = &mut cue.kind {
                self.entrance(s, before, after);
                cue.dur = s.dur();
            }
            // What was negated breaks up under its stamp.
            if let CueKind::ToGrave(g) = cue.kind
                && !matches!(e, Event::Tribute { .. } | Event::Discard { .. })
                && matches!(g.to.loc, Location::Grave | Location::Banished)
                && let Some(broken) = self.broken(g, pile_of(before, after, g.at.player, g.card))
            {
                self.queue.extend(broken);
                continue;
            }
            if let (CueKind::ToGrave(g), Event::Destroyed { player, .. }) = (&cue.kind, e) {
                let (worn, equips) = (alter::worn(before, before, g.at), self.unworn(first_cue, before, after, g.at));
                self.ruin(first_cue, *g, pile_of(before, after, *player, g.card), worn, equips);
                continue;
            }
            self.queue.push_back(cue);
        }
        self.count(first_cue);
        if chain_over {
            self.stamped.clear();
        }
        // (Nor once the Duel is over.)
        self.sigils_done(!self.links.is_empty() || events.iter().any(|e| matches!(e, Event::DuelEnd { .. })));
    }

    /// The monster at `at` turns to lie as `now` (Defense Position,
    /// face-down); with those turned just before it, if any.
    fn turns(&mut self, before: &[Player; 2], after: &[Player; 2], at: CardRef, now: (bool, bool)) {
        let on = |s: &[Player; 2]| s[at.player].monsters[at.idx].as_ref().map(|m| (m.card, (!m.position.is_attack(), !m.position.is_face_up())));
        // How the turn before this one, in the same batch, left it.
        let left = self.queue.iter().skip(self.batch).rev().find_map(|c| match &c.kind {
            CueKind::Turn(ts) => ts.iter().find(|t| t.at == at).map(|t| (t.card, t.now)),
            _ => None,
        });
        let Some((card, was)) = left.or_else(|| on(before)).or_else(|| on(after)) else { return };
        let turned = Turned { card, at, was, now };
        let last = self.queue.len();
        if last > self.batch
            && let Some(Cue { kind: CueKind::Turn(ts), dur, .. }) = self.queue.back_mut()
            && ts.iter().all(|t| t.at != at)
        {
            ts.push(turned);
            *dur = alter::turns_dur(ts);
            return;
        }
        self.queue.push_back(Cue::new(CueKind::Turn(vec![turned]), alter::turns_dur(&[turned]), None));
    }

    /// `player`'s `card`, used for a Summon: its own way to its pile (among
    /// this batch's cues, which start at `first`) is taken out,
    /// for the Summon to show instead.
    fn claim(&mut self, first: usize, before: &[Player; 2], after: &[Player; 2], player: PlayerId, card: CardId, ghosted: &mut Vec<CardRef>) -> Wreck {
        let cue = (first..self.queue.len()).find(|&i| matches!(self.queue[i].kind, CueKind::ToGrave(g) if duel_core::ridden::same(g.card, card)));
        let ghost = if let Some(Cue { kind: CueKind::ToGrave(g), .. }) = cue.and_then(|i| self.queue.remove(i)) {
            g
        } else {
            let on_field = [player, 1 - player].into_iter().find_map(|q| left_zone_of(before, after, q, card, ghosted));
            let token_from = on_field.and_then(|(_, f)| f.token_from);
            // Neither: from the Deck.
            let (at, pos) = on_field.map_or((CardRef::new(player, Location::Deck, 0), Position::FaceUpAttack), |(r, f)| (r, f.position));
            ghosted.push(at);
            Ghost {
                card,
                at,
                defense: !pos.is_attack() && at.loc == Location::Monster,
                face_down: !pos.is_face_up(),
                nth: 0,
                token: false,
                token_from, aloft: false,
                to: pile(player, Location::Grave),
            }
        };
        Wreck { ghost, pile: pile_of(before, after, player, card) }
    }
}

/// The monsters Tributed at the end of `events`: whose, and which. What was
/// equipped to them left in between.
fn tributed(events: &[Event]) -> Vec<(PlayerId, CardId)> {
    let mut out: Vec<(PlayerId, CardId)> = events
        .iter()
        .rev()
        .take_while(|e| matches!(e, Event::Tribute { .. } | Event::SentToGrave { .. } | Event::Destroyed { .. }))
        .filter_map(|e| if let Event::Tribute { player, card } = e { Some((*player, *card)) } else { None })
        .collect();
    out.reverse();
    out
}

/// The pile `card` went to: its owner's GY or banished pile (`player`'s
/// first); neither for a Token, or one returned.
fn pile_of(before: &[Player; 2], after: &[Player; 2], player: PlayerId, card: CardId) -> Option<CardRef> {
    let count = |pile: &duel_core::pile::Pile| pile.iter().filter(|&&c| c == card).count();
    [player, 1 - player].into_iter().find_map(|p| {
        let (was, is) = (&before[p], &after[p]);
        if count(&is.graveyard) > count(&was.graveyard) {
            Some(CardRef::new(p, Location::Grave, 0))
        } else {
            (count(&is.banished) > count(&was.banished)).then(|| CardRef::new(p, Location::Banished, 0))
        }
    })
}

/// The monsters `cue` breaks up or uses.
fn wrecks(cue: &CueKind) -> Vec<Wreck> {
    match cue {
        CueKind::Clash(c) => c.dead.clone(),
        CueKind::Wreck(w) => vec![*w],
        CueKind::Ruin(r) => r.cards.iter().map(|c| c.wreck).collect(),
        CueKind::Summon(s) => s.used.clone(),
        CueKind::Stamp(s) => s.wreck.into_iter().collect(),
        _ => Vec::new(),
    }
}

/// The spell/trap zone (or field zone) holding `card`, if any.
/// A declaration as the human reads it: a zone the opponent named "Your
/// Monster Zone" is the opponent's own.
pub fn declared_label(player: PlayerId, label: &str) -> String {
    if player == HUMAN {
        return label.to_string();
    }
    if let Some(rest) = label.strip_prefix("Your ") {
        format!("Opponent's {rest}")
    } else if let Some(rest) = label.strip_prefix("Opponent's ") {
        format!("Your {rest}")
    } else {
        label.to_string()
    }
}

/// "Heads" or "Tails" (EDOPro's system strings 60 and 61).
pub fn coin_face(heads: bool) -> &'static str {
    if heads { "Heads" } else { "Tails" }
}

/// Coin results joined by `sep`, in the order tossed.
pub fn coin_faces(results: &[bool], sep: &str) -> String {
    results.iter().map(|&h| coin_face(h)).collect::<Vec<_>>().join(sep)
}

fn spell_zone_of(pl: &Player, p: PlayerId, card: CardId) -> Option<CardRef> {
    if pl.field_zone.as_ref().is_some_and(|f| duel_core::ridden::same(f.card, card)) {
        return Some(CardRef::field_zone(p));
    }
    let z = pl.spell_traps.iter().position(|s| s.as_ref().is_some_and(|f| duel_core::ridden::same(f.card, card)))?;
    Some(CardRef::spell_trap(p, z))
}

/// The Spell/Trap zone where `card` turned face-up between `before` and
/// `after` (put there, or a set copy flipped): the one just activated.
fn new_spell_zone(before: &Player, after: &Player, p: PlayerId, card: CardId) -> Option<CardRef> {
    let up = |f: &Option<FieldCard>| f.as_ref().is_some_and(|f| duel_core::ridden::same(f.card, card) && f.position.is_face_up());
    if up(&after.field_zone) && !up(&before.field_zone) {
        return Some(CardRef::field_zone(p));
    }
    let z = (0..after.spell_traps.len()).find(|&z| up(&after.spell_traps[z]) && !before.spell_traps.get(z).is_some_and(up))?;
    Some(CardRef::spell_trap(p, z))
}

/// The zone `p`'s `card` left between `before` and `after`: of several
/// copies, the one that is gone (events name the card, not which of them).
fn left_zone_of<'a>(before: &'a [Player; 2], after: &[Player; 2], p: PlayerId, card: CardId, used: &[CardRef]) -> Option<(CardRef, &'a FieldCard)> {
    // (One that left and came back leaves too.)
    gone_zone_of(before, after, p, card, used).or_else(|| field_zone_of(&before[p], p, card, used))
}

/// The zone of `p`'s `card` that isn't on the field any more, if one isn't:
/// a copy may have gone from a hand or a pile instead.
fn gone_zone_of<'a>(before: &'a [Player; 2], after: &[Player; 2], p: PlayerId, card: CardId, used: &[CardRef]) -> Option<(CardRef, &'a FieldCard)> {
    let on = |pl: &Player, uid| pl.monsters.iter().chain(&pl.spell_traps).chain([&pl.field_zone]).flatten().any(|f| f.uid == uid);
    let mut skip = used.to_vec();
    while let Some((r, f)) = field_zone_of(&before[p], p, card, &skip) {
        if !after.iter().any(|pl| on(pl, f.uid)) {
            return Some((r, f));
        }
        skip.push(r);
    }
    None
}

/// The field zone holding `card` (monsters first), skipping zones in `used`.
fn field_zone_of<'a>(pl: &'a Player, p: PlayerId, card: CardId, used: &[CardRef]) -> Option<(CardRef, &'a FieldCard)> {
    let monsters = pl.monsters.iter().enumerate().map(|(z, m)| (CardRef::monster(p, z), m));
    let spells = pl.spell_traps.iter().enumerate().map(|(z, s)| (CardRef::spell_trap(p, z), s));
    let field = std::iter::once((CardRef::field_zone(p), &pl.field_zone));
    monsters
        .chain(spells)
        .chain(field)
        .find_map(|(r, f)| f.as_ref().filter(|f| duel_core::ridden::same(f.card, card) && !used.contains(&r)).map(|f| (r, f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn players(lp: i32) -> [Player; 2] {
        let mut p = [Player::new(vec![]), Player::new(vec![])];
        p[0].lp = lp;
        p[1].lp = lp;
        p
    }

    #[test]
    fn of_several_alike_the_one_that_left_goes() {
        let token = |n: u8| {
            let mut t = FieldCard::new(9, Position::FaceUpDefense, 1);
            t.token_from = Some((73915051, n));
            Some(t)
        };
        let mut before = players(8000);
        before[0].monsters[..3].clone_from_slice(&[token(0), token(1), token(2)]);
        for z in 0..3 {
            let mut after = before.clone();
            after[0].monsters[z] = None;
            for e in [Event::Tribute { player: 0, card: 9 }, Event::Destroyed { player: 0, card: 9, battle: false }, Event::Destroyed { player: 0, card: 9, battle: true }] {
                let mut fx = Fx::new([8000, 8000]);
                fx.push_events(std::slice::from_ref(&e), &before, &after);
                let g = fx.ghosts()[0];
                assert_eq!((g.at, g.token_from), (CardRef::monster(0, z), Some((73915051, z as u8))), "{e:?}");
            }
            // Taken by the opponent.
            after[1].monsters[4] = before[0].monsters[z].clone();
            let mut fx = Fx::new([8000, 8000]);
            fx.push_events(&[Event::ControlChanged { player: 1, card: 9, zone: 4 }], &before, &after);
            assert!(matches!(fx.queue[0].kind, CueKind::Control(c) if c.from.at == CardRef::monster(0, z)));
        }
    }

    #[test]
    fn a_redirected_attack_points_again_at_its_new_target() {
        let before = players(8000);
        let events = [
            Event::Attack { player: 0, attacker: 1, target: AttackTarget::Monster(2) },
            // Ancient Lamp: the attacker's own monster in zone 3.
            Event::AttackChanged { player: 0, attacker: 1, target: AttackTarget::Monster(3), own: true },
            // Shift: an opponent's monster in zone 0.
            Event::AttackChanged { player: 0, attacker: 1, target: AttackTarget::Monster(0), own: false },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &before);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        let from = CardRef::monster(0, 1);
        assert_eq!(kinds, vec![
            CueKind::Attack { from, to: Some(CardRef::monster(1, 2)) },
            CueKind::Attack { from, to: Some(CardRef::monster(0, 3)) },
            CueKind::Attack { from, to: Some(CardRef::monster(1, 0)) },
        ]);
    }

    #[test]
    fn a_sigil_or_curse_activating_lights_no_zone() {
        let before = players(8000);
        let card = duel_core::SIGIL_ID_BASE + 3;
        let events = [Event::Activate { player: 1, card, targets: vec![], link: 1, from: None }];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &before);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        let medal = Medal { owner: 1, ..Medal::default() };
        assert_eq!(kinds, vec![CueKind::Sigil(SigilCue { show: SigilShow::Rise { link: 1, targets: vec![] }, medals: vec![medal] })]);
    }

    fn battled(target: Option<(usize, CardId)>, atk: i32, against: i32) -> Event {
        Event::Battled {
            attacker: CardRef::monster(0, 1),
            card: 5,
            atk,
            defender: target.map(|(z, c)| (CardRef::monster(1, z), c)),
            against,
            defense: false,
        }
    }

    #[test]
    fn a_direct_attack_shakes_the_field_and_takes_the_lp_as_it_lands() {
        let mut before = players(8000);
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        let mut fx = Fx::new([8000, 8000]);
        let t0 = Instant::now();
        fx.push_events(&[Event::Attack { player: 0, attacker: 1, target: AttackTarget::Direct }], &before, &before);
        fx.push_events(&[battled(None, 1000, 0), Event::LpChanged { player: 1, delta: -1000, lp: 7000, battle: true, burn: false }], &before, &before);
        assert_eq!(fx.queue.len(), 1, "all in the clash, no arrow before it");
        fx.update(t0);
        assert_eq!(fx.shake(t0), (0.0, 0.0));
        let hit = t0 + Duration::from_millis(Clash::HIT as u64 + 20);
        fx.update(hit);
        assert_ne!(fx.shake(hit), (0.0, 0.0));
        assert!(fx.take_mixed().iter().any(|s| s.0 == Sfx::DirectAttack));
        assert_eq!(fx.shown_lp(1, hit), 8000, "not before the number reaches it");
        let end = t0 + Duration::from_secs(2);
        fx.update(end);
        assert_eq!(fx.shown_lp(1, end), 7000);
        assert!(!fx.busy());
    }

    #[test]
    fn a_face_down_target_turns_over_between_the_arrow_and_the_clash() {
        let mut before = players(8000);
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        before[1].monsters[2] = Some(FieldCard::new(6, Position::FaceDownDefense, 1));
        let mut fx = Fx::new([8000, 8000]);
        let events = [
            Event::Attack { player: 0, attacker: 1, target: AttackTarget::Monster(2) },
            Event::Flip { player: 1, zone: 2, card: 6 },
            battled(Some((2, 6)), 1000, 2000),
        ];
        fx.push_events(&events, &before, &before);
        assert!(matches!(fx.queue[0].kind, CueKind::Attack { .. }));
        assert!(matches!(fx.queue[1].kind, CueKind::Turn(_)));
        assert!(matches!(fx.queue[2].kind, CueKind::Clash(_)));
    }

    #[test]
    fn a_monster_destroyed_after_an_effect_breaks_up_on_its_own() {
        // Two copies: the one that fought, not the first on the field.
        let mut before = players(8000);
        for z in [0, 2] {
            before[1].monsters[z] = Some(FieldCard::new(6, Position::FaceUpAttack, 1));
        }
        let mut after = before.clone();
        after[1].graveyard.push(duel_core::pile::Card::from(6));
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[battled(Some((2, 6)), 2000, 1000)], &before, &before);
        fx.push_events(&[Event::Destroyed { player: 1, card: 6, battle: true }], &before, &after);
        // Straight after its clash: part of it.
        assert_eq!(fx.queue.len(), 1);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[battled(Some((2, 6)), 2000, 1000), Event::Activate { player: 1, card: 9, targets: vec![], link: 1, from: None }], &before, &before);
        fx.push_events(&[Event::Destroyed { player: 1, card: 6, battle: true }], &before, &after);
        let CueKind::Wreck(w) = &fx.queue.back().unwrap().kind else { panic!("{:?}", fx.queue) };
        assert_eq!(w.ghost.at, CardRef::monster(1, 2));
        assert_eq!(w.pile, Some(CardRef::new(1, Location::Grave, 0)));
        // A Token goes to no pile.
        fx.mark_tokens(|c| c == 6);
        assert!(fx.queue.iter().flat_map(|c| wrecks(&c.kind)).all(|w| w.pile.is_none()));
    }

    #[test]
    fn a_final_blow_counts_down_from_the_lp_left() {
        // 1000 LP hit for 3000: the engine reports the whole hit and LP 0.
        let before = players(1000);
        let mut after = before.clone();
        after[1].lp = 0;
        let events = [Event::LpChanged { player: 1, delta: -3000, lp: 0, battle: true, burn: false }];
        let mut fx = Fx::new([1000, 1000]);
        fx.push_events(&events, &before, &after);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        assert_eq!(kinds, vec![CueKind::Lp { player: 1, from: 1000, to: 0 }]);
    }

    #[test]
    fn a_battle_is_one_clash_with_what_it_destroys_and_its_damage() {
        let mut before = players(8000);
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        before[1].monsters[2] = Some(FieldCard::new(77, Position::FaceUpAttack, 1));
        let mut after = before.clone();
        after[1].monsters[2] = None;
        after[1].graveyard.push(duel_core::pile::Card::from(77));
        after[1].lp = 7500;
        let events = [
            Event::Attack { player: 0, attacker: 1, target: AttackTarget::Monster(2) },
            battled(Some((2, 77)), 1500, 1000),
            Event::LpChanged { player: 1, delta: -500, lp: 7500, battle: true, burn: false },
            Event::Destroyed { player: 1, card: 77, battle: true },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert_eq!(fx.queue.len(), 1, "{:?}", fx.queue);
        let CueKind::Clash(c) = fx.queue[0].kind.clone() else { panic!() };
        assert_eq!(c.damage, Some((1, 8000, 7500)));
        assert!(c.kills(CardRef::monster(1, 2)) && !c.kills(CardRef::monster(0, 1)) && !c.held());
        let t0 = Instant::now();
        assert_eq!(fx.ghosts().len(), 1, "on the field until it starts");
        assert_eq!(fx.grave_pending(1, t0), vec![77]);
        fx.update(t0);
        assert!(fx.ghosts().is_empty(), "the clash draws it");
        assert_eq!(fx.grave_pending(1, t0), vec![77]);
        let late = t0 + Duration::from_millis(1400);
        fx.update(late);
        assert!(fx.grave_pending(1, late).is_empty(), "its lights are there");
        let lp = fx.shown_lp(1, late);
        assert!(lp < 8000 && lp > 7500, "counting: {lp}");
        let sounds: Vec<Sfx> = fx.take_mixed().into_iter().map(|s| s.0).collect();
        assert_eq!(sounds, [Sfx::Whoosh, Sfx::Attack, Sfx::PackBoom, Sfx::Destroyed, Sfx::Damage]);
        assert!(fx.take_mixed().is_empty(), "each sound once");
        fx.update(t0 + c.dur());
        assert_eq!(fx.shown_lp(1, t0 + c.dur()), 7500);
        assert!(!fx.busy());
    }

    #[test]
    fn hand_spell_rests_in_its_zone_then_goes_to_the_graveyard() {
        let mut before = players(8000);
        before[0].spell_traps[0] = Some(FieldCard::new(9, Position::FaceDownDefense, 1));
        let mut after = before.clone();
        after[0].graveyard.push(duel_core::pile::Card::from(42));
        after[1].lp = 7500;
        let events = [
            Event::Activate {
                player: 0,
                card: 42,
                targets: vec![],
                link: 1,
                from: None,
            },
            Event::LpChanged {
                player: 1,
                delta: -500,
                lp: 7500,
                battle: false,
                burn: true,
            },
            Event::SentToGrave { player: 0, card: 42 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        let zone = CardRef::spell_trap(0, 2);
        let kinds: Vec<_> = fx.queue.iter().map(|c| c.kind.clone()).collect();
        assert!(matches!(&kinds[0], CueKind::Cast(c) if (c.kind, c.card, c.at, c.was_set, c.link) == (CastKind::Spell, 42, zone, false, 1)), "{:?}", kinds[0]);
        let lasts = fx.queue[0].dur;
        assert!(matches!(kinds[1], CueKind::Life(_)));
        let burns = fx.queue[1].dur;
        let held = Ghost {
            card: 42,
            at: zone,
            defense: false,
            face_down: false,
            nth: 0,
            token: false,
            token_from: None, aloft: false,
            to: pile(0, Location::Grave),
        };
        assert_eq!(kinds[2], CueKind::ToGrave(held));

        // Held in the zone, not yet in the graveyard, until its move.
        let t0 = Instant::now();
        fx.update(t0);
        assert_eq!(fx.grave_pending(0, t0), vec![42]);
        assert!(fx.grave_pending(1, t0).is_empty());
        assert_eq!(fx.ghosts(), vec![held]);
        assert!(fx.take_moves().is_empty());

        assert_eq!(fx.queue.front().map(|c| c.dur), Some(burns), "after the activation");
        let t1 = t0 + lasts + burns;
        fx.update(t0 + lasts);
        fx.update(t1);
        assert_eq!(fx.take_moves(), vec![held]);
        assert!(fx.take_moves().is_empty(), "each move once");
        assert!(fx.ghosts().is_empty(), "drawn on its way now");
        assert_eq!(fx.grave_pending(0, t1), vec![42]);
        let closes = t1 + Duration::from_millis(700);
        assert!(fx.grave_pending(0, closes).is_empty(), "shown as the graveyard closes over it");
    }

    #[test]
    fn a_card_discarded_for_its_own_effect_goes_from_where_it_activates() {
        let mut before = players(8000);
        before[0].hand = vec![7, 5, 5].into();
        let mut after = players(8000);
        after[0].hand = vec![7, 5].into();
        after[0].graveyard.push(duel_core::pile::Card::from(5));
        let activate = Event::Activate { player: 0, card: 5, targets: vec![], link: 1, from: Some(CardRef::hand(0, 1)) };
        let discard = Event::Discard { player: 0, card: 5 };
        for events in [[activate.clone(), discard.clone()], [discard, activate]] {
            let mut fx = Fx::new([8000, 8000]);
            fx.learn(5, CardKind::Monster);
            fx.push_events(&events, &before, &after);
            let CueKind::Cast(c) = &fx.queue[0].kind else { panic!("{:?}", fx.queue) };
            assert!(c.spent && c.at == CardRef::hand(0, 1));
            assert!(matches!(fx.queue[1].kind, CueKind::ToGrave(g) if g.aloft && g.at == c.at), "{:?}", fx.queue);
            assert_eq!(fx.queue.len(), 2, "it goes once");
        }
    }

    #[test]
    fn an_effect_in_the_graveyard_comes_up_out_of_it() {
        // Another copy is on the field: that isn't the one.
        let mut before = players(8000);
        before[0].monsters[0] = up(5);
        before[0].monsters[1] = up(5);
        let mut after = players(8000);
        after[0].monsters[0] = up(5);
        after[0].graveyard.push(duel_core::pile::Card::from(5));
        let grave = CardRef::new(0, Location::Grave, 0);
        let mut fx = Fx::new([8000, 8000]);
        fx.learn(5, CardKind::Monster);
        fx.push_events(&[Event::Activate { player: 0, card: 5, targets: vec![], link: 1, from: Some(grave) }], &before, &after);
        assert!(matches!(&fx.queue[0].kind, CueKind::Cast(c) if c.at == grave && c.kind == CastKind::Monster), "{:?}", fx.queue);
        let t = Instant::now();
        assert!(fx.grave_pending(0, t).is_empty(), "it lies there till then");
        fx.update(t);
        assert_eq!(fx.grave_pending(0, t), vec![5], "not on the pile while it is up");
        let end = play_out(&mut fx, t);
        assert!(fx.grave_pending(0, end).is_empty());
    }

    /// Player 0's Spell 42 (zone 2), and player 1's Trap 43 (Set in zone
    /// 1) chained to it, as they are before and with the chain built.
    fn chained() -> (Fx, [Player; 2], [Player; 2]) {
        let mut before = players(8000);
        before[0].hand = vec![42].into();
        before[1].spell_traps[1] = Some(FieldCard::new(43, Position::FaceDownDefense, 1));
        let mut one = before.clone();
        one[0].hand = Vec::<CardId>::new().into();
        one[0].spell_traps[2] = up(42);
        let mut two = one.clone();
        two[1].spell_traps[1] = up(43);
        let mut fx = Fx::new([8000, 8000]);
        fx.learn(42, CardKind::Spell);
        fx.learn(43, CardKind::Trap);
        fx.push_events(&[Event::Activate { player: 0, card: 42, targets: vec![], link: 1, from: None }], &before, &one);
        fx.push_events(&[Event::Activate { player: 1, card: 43, targets: vec![CardRef::spell_trap(0, 2)], link: 2, from: None }], &one, &two);
        (fx, one, two)
    }

    /// Plays everything queued; the time it is over.
    fn play_out(fx: &mut Fx, mut t: Instant) -> Instant {
        fx.update(t);
        while fx.busy() {
            t += Duration::from_millis(10);
            fx.update(t);
        }
        t
    }

    #[test]
    fn a_chain_shows_its_links_and_a_set_trap_lies_face_down_till_its_turn() {
        let (mut fx, ..) = chained();
        assert_eq!(fx.held_positions(), vec![(CardRef::spell_trap(1, 1), false, true)]);
        let casts: Vec<_> = fx.queue.iter().filter_map(|c| if let CueKind::Cast(c) = &c.kind { Some((c.kind, c.was_set)) } else { None }).collect();
        assert_eq!(casts, [(CastKind::Spell, false), (CastKind::Trap, true)]);
        let t = play_out(&mut fx, Instant::now());
        let links = fx.chain_view(t);
        assert_eq!(links.iter().map(|l| (l.n, l.chained)).collect::<Vec<_>>(), [(1, true), (2, true)]);
        assert!(fx.held_positions().is_empty());
    }

    #[test]
    fn a_negated_card_is_stamped_and_breaks_on_its_way_to_the_graveyard() {
        let (mut fx, _, two) = chained();
        let t = play_out(&mut fx, Instant::now());
        let mut after = two.clone();
        after[0].spell_traps[2] = None;
        after[1].spell_traps[1] = None;
        after[0].graveyard.push(duel_core::pile::Card::from(42));
        after[1].graveyard.push(duel_core::pile::Card::from(43));
        let events = [
            Event::ChainResolving { links: 2 },
            Event::ChainLink { player: 1, card: 43, link: 2, negated: false },
            Event::Negated { player: 0, card: 42, by: Some(43) },
            Event::SentToGrave { player: 0, card: 42 },
            Event::ChainLink { player: 0, card: 42, link: 1, negated: true },
            Event::SentToGrave { player: 1, card: 43 },
        ];
        fx.push_events(&events, &two, &after);
        let stamp = fx.queue.iter().find_map(|c| if let CueKind::Stamp(s) = &c.kind { Some(s.clone()) } else { None }).expect("stamped");
        assert_eq!((stamp.card, stamp.at, stamp.link), (42, CardRef::spell_trap(0, 2), 1));
        let wreck = stamp.wreck.expect("it breaks");
        assert_eq!((wreck.ghost.card, wreck.pile), (42, Some(CardRef::new(0, Location::Grave, 0))));
        assert!(!fx.queue.iter().any(|c| matches!(c.kind, CueKind::ToGrave(g) if g.card == 42)), "it doesn't slide there too");
        assert!(fx.queue.iter().any(|c| matches!(c.kind, CueKind::ToGrave(g) if g.card == 43)));
        let end = play_out(&mut fx, t);
        assert!(fx.chain_view(end).is_empty());
        assert!(fx.grave_pending(0, end).is_empty());
    }

    #[test]
    fn a_new_field_spell_waits_for_its_wave() {
        let mut before = players(8000);
        before[0].hand = vec![7].into();
        before[0].field_zone = up(6);
        let mut after = players(8000);
        after[0].field_zone = up(7);
        after[0].graveyard.push(duel_core::pile::Card::from(6));
        let mut fx = Fx::new([8000, 8000]);
        let events = [Event::SentToGrave { player: 0, card: 6 }, Event::Activate { player: 0, card: 7, targets: vec![], link: 1, from: None }];
        fx.push_events(&events, &before, &after);
        let t = play_out(&mut fx, Instant::now());
        assert_eq!(fx.field_pending(), vec![(0, Some(6))], "activated, not resolved");
        // Negated, it never comes: only the old one goes.
        let mut gone = after.clone();
        gone[0].field_zone = None;
        gone[0].graveyard.push(duel_core::pile::Card::from(7));
        let mut no = Fx::new([8000, 8000]);
        no.push_events(&events, &before, &after);
        let negated = [Event::ChainResolving { links: 1 }, Event::Negated { player: 0, card: 7, by: None }, Event::SentToGrave { player: 0, card: 7 }, Event::ChainLink { player: 0, card: 7, link: 1, negated: true }];
        no.push_events(&negated, &after, &gone);
        let turn = |fx: &Fx| fx.queue.iter().find_map(|c| if let CueKind::Field(f) = c.kind { Some(f.card) } else { None });
        assert_eq!(turn(&no), Some(None));
        play_out(&mut no, t);
        assert!(no.field_pending().is_empty());
        fx.push_events(&[Event::ChainResolving { links: 1 }, Event::ChainLink { player: 0, card: 7, link: 1, negated: false }], &after, &after);
        assert_eq!(turn(&fx), Some(Some(7)));
        assert_eq!(fx.field_pending(), vec![(0, Some(6))], "the old field till then");
        play_out(&mut fx, Instant::now());
        assert!(fx.field_pending().is_empty());
    }

    #[test]
    fn equip_goes_to_the_graveyard_from_its_zone() {
        let mut before = players(8000);
        before[0].monsters[0] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        before[0].spell_traps[3] = Some(FieldCard::new(6, Position::FaceUpAttack, 1));
        let after = players(8000);
        let events = [
            Event::SentToGrave { player: 0, card: 6 },
            Event::Destroyed { player: 0, card: 5, battle: false },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert!(matches!(fx.queue[0].kind, CueKind::ToGrave(g) if g.card == 6 && g.at == CardRef::spell_trap(0, 3)));
        assert!(matches!(&fx.queue[1].kind, CueKind::Ruin(r) if r.cards[0].wreck.ghost.card == 5 && r.cards[0].wreck.ghost.at == CardRef::monster(0, 0)));
    }

    #[test]
    fn tributes_fly_from_their_zone_and_discards_wait_their_turn() {
        let mut before = players(8000);
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceDownDefense, 1));
        before[0].hand = vec![7, 8, 7].into();
        let after = players(8000);
        let events = [
            Event::Tribute { player: 0, card: 5 },
            Event::PhaseChanged {
                player: 0,
                phase: Phase::End,
            },
            Event::Discard { player: 0, card: 7 },
            Event::Discard { player: 0, card: 7 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert_eq!(fx.queue[0].kind, CueKind::ToGrave(Ghost {
            card: 5,
            at: CardRef::monster(0, 1),
            defense: true,
            face_down: true,
            nth: 0,
            token: false,
            token_from: None, aloft: false,
            to: pile(0, Location::Grave),
        }));
        // Discards wait behind the banner, held in the hand meanwhile.
        assert!(fx.take_moves().is_empty());
        assert_eq!(fx.hand_held(0), vec![(7, 0, 0), (7, 1, 1)], "card 8 left the hand too: the second 7 sits after the first");
        assert_eq!(fx.grave_pending(0, Instant::now()), vec![5, 7, 7]);
    }

    fn summons(fx: &Fx) -> Vec<Summon> {
        fx.queue.iter().filter_map(|c| if let CueKind::Summon(s) = &c.kind { Some(s.clone()) } else { None }).collect()
    }

    fn up(card: CardId) -> Option<FieldCard> {
        Some(FieldCard::new(card, Position::FaceUpAttack, 1))
    }

    #[test]
    fn a_tribute_summon_takes_its_tributes_into_its_own_cue() {
        let mut before = players(8000);
        before[0].hand = vec![8, 9].into();
        before[0].monsters[1] = up(5);
        before[0].monsters[3] = up(6);
        let mut after = players(8000);
        after[0].hand = vec![8].into();
        after[0].monsters[1] = up(9);
        after[0].graveyard.push(duel_core::pile::Card::from(5));
        after[0].graveyard.push(duel_core::pile::Card::from(6));
        let events = [Event::Tribute { player: 0, card: 5 }, Event::Tribute { player: 0, card: 6 }, Event::Summon { player: 0, card: 9, zone: 1, set: false }];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert_eq!(fx.queue.len(), 1, "{:?}", fx.queue);
        let s = summons(&fx).remove(0);
        assert_eq!((s.how, s.cards[0].at, s.cards[0].from), (Arrive::Tribute, CardRef::monster(0, 1), Some((1, 0))));
        assert_eq!(s.used.iter().map(|w| w.ghost.at).collect::<Vec<_>>(), [CardRef::monster(0, 1), CardRef::monster(0, 3)]);
        assert!(s.used.iter().all(|w| w.pile == Some(CardRef::new(0, Location::Grave, 0))));
        let t0 = Instant::now();
        fx.update(t0);
        assert!(fx.ghosts().is_empty(), "the Summon draws them");
        assert_eq!(fx.grave_pending(0, t0), vec![5, 6]);
        fx.update(t0 + s.dur());
        assert!(!fx.busy() && fx.grave_pending(0, t0 + s.dur()).is_empty());
    }

    #[test]
    fn a_ritual_takes_tributes_from_the_hand_and_the_field() {
        let mut before = players(8000);
        before[1].hand = vec![7, 9].into();
        before[1].monsters[2] = up(5);
        let mut after = players(8000);
        after[1].monsters[2] = up(9);
        for c in [5, 7] {
            after[1].graveyard.push(duel_core::pile::Card::from(c));
        }
        let events = [Event::Tribute { player: 1, card: 7 }, Event::Tribute { player: 1, card: 5 }, Event::RitualSummon { player: 1, card: 9, zone: 2 }];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        let s = summons(&fx).remove(0);
        assert_eq!((fx.queue.len(), s.how), (1, Arrive::Ritual));
        assert_eq!(s.used.iter().map(|w| w.ghost.at.loc).collect::<Vec<_>>(), [Location::Hand, Location::Monster]);
    }

    #[test]
    fn an_opponents_monster_is_held_up_longer_to_be_read() {
        let lasts = |p: usize| {
            let mut before = players(8000);
            before[p].hand = vec![9].into();
            let mut after = players(8000);
            after[p].monsters[0] = up(9);
            let mut fx = Fx::new([8000, 8000]);
            fx.push_events(&[Event::Summon { player: p, card: 9, zone: 0, set: false }], &before, &after);
            summons(&fx).remove(0).dur()
        };
        let longer = (lasts(1) - lasts(0)).as_secs_f32() * 1000.0;
        assert!((longer - THEIRS).abs() < 0.1, "{longer}");
    }

    #[test]
    fn monsters_summoned_together_share_a_cue_and_tokens_pop() {
        let before = players(8000);
        let mut after = players(8000);
        let events: Vec<_> = (0..4)
            .map(|zone| {
                after[0].monsters[zone] = up(9);
                Event::SpecialSummon { player: 0, card: 9, zone }
            })
            .collect();
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        let s = summons(&fx).remove(0);
        assert_eq!((fx.queue.len(), s.how, s.cards.len()), (1, Arrive::Special, 4));
        assert_eq!(fx.summon_pending().len(), 4, "not there till they arrive");
        fx.mark_tokens(|_| true);
        let t = summons(&fx).remove(0);
        assert_eq!(t.how, Arrive::Token);
        assert_eq!(fx.queue[0].dur, t.dur(), "as long as the pops take");
    }

    #[test]
    fn a_flip_summoned_monster_lies_face_down_till_its_turn() {
        let mut before = players(8000);
        before[0].monsters[2] = Some(FieldCard::new(9, Position::FaceDownDefense, 1));
        let mut after = players(8000);
        after[0].monsters[2] = up(9);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::FlipSummon { player: 0, card: 9, zone: 2 }], &before, &after);
        assert_eq!(summons(&fx)[0].how, Arrive::Flip);
        assert_eq!(fx.held_positions(), vec![(CardRef::monster(0, 2), true, true)]);
        assert!(fx.summon_pending().is_empty());
    }

    #[test]
    fn destroyed_as_it_is_flip_summoned_it_breaks_face_up_in_attack_position() {
        let mut before = players(8000);
        before[0].monsters[2] = Some(FieldCard::new(9, Position::FaceDownDefense, 1));
        let mut after = players(8000);
        after[0].graveyard.push(duel_core::pile::Card::from(9));
        let mut fx = Fx::new([8000, 8000]);
        let events = [Event::FlipSummon { player: 0, card: 9, zone: 2 }, Event::Applies { player: 1, card: 5, at: CardRef::spell_trap(1, 0) }, Event::Destroyed { player: 0, card: 9, battle: false }, Event::SentToGrave { player: 0, card: 9 }];
        fx.push_events(&events, &before, &after);
        let ruined = fx.queue.iter().find_map(|c| if let CueKind::Ruin(r) = &c.kind { Some(r.cards[0].wreck.ghost) } else { None }).expect("destroyed");
        assert!(!ruined.face_down && !ruined.defense);
    }

    #[test]
    fn turns_and_phases_get_banners_and_instant_skips_everything() {
        let p = players(8000);
        let events = [
            Event::TurnStart { turn: 2, player: 1 },
            Event::PhaseChanged {
                player: 1,
                phase: Phase::Draw,
            },
            Event::Draw { player: 1, card: 5 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &p, &p);
        assert_eq!(fx.queue[0].kind, CueKind::Banner("Opponent's Turn".into()));
        assert_eq!(fx.queue[1].kind, CueKind::Banner("Draw Phase".into()));
        assert_eq!(fx.queue[2].sfx, Some(Sfx::Draw));
        assert_eq!(fx.queue[2].kind, CueKind::Draw(Drawn { player: 1, card: 5, nth: 0, from: None }));

        let mut fx = Fx::instant([8000, 8000]);
        fx.push_events(&events, &p, &p);
        assert!(!fx.busy());
    }

    #[test]
    fn coins_and_dice_get_their_own_cues() {
        let p = players(8000);
        let mut fx = Fx::new([8000, 8000]);
        let events = [
            Event::CoinToss { player: 0, results: vec![true, false, true] },
            Event::DiceRolled { player: 1, result: 4 },
        ];
        fx.push_events(&events, &p, &p);
        assert_eq!(fx.queue[0].kind, CueKind::Coin { results: vec![true, false, true] });
        assert_eq!(fx.queue[0].sfx, Some(Sfx::Coin));
        assert_eq!(fx.queue[0].dur, COIN + COIN_STAGGER * 2, "later coins start staggered");
        assert_eq!(fx.queue[1].kind, CueKind::Dice { player: 1, result: 4 });
        assert_eq!(fx.queue[1].sfx, Some(Sfx::Dice));
    }

    #[test]
    fn draws_wait_in_the_deck_then_fly_once_each() {
        let before = players(8000);
        let mut after = before.clone();
        // One copy of 7 was already in hand; two more and a 9 are drawn.
        after[0].hand = vec![7, 7, 9, 7].into();
        let events = [
            Event::Draw { player: 0, card: 7 },
            Event::Draw { player: 0, card: 9 },
            Event::Draw { player: 0, card: 7 },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        assert_eq!(fx.draw_pending(0), vec![(7, 1), (9, 0), (7, 2)]);
        assert!(fx.draw_pending(1).is_empty());

        let t0 = Instant::now();
        fx.update(t0);
        assert_eq!(fx.take_draws(), vec![Drawn { player: 0, card: 7, nth: 1, from: None }]);
        assert!(fx.take_draws().is_empty(), "each draw once");
        assert_eq!(fx.draw_pending(0), vec![(9, 0), (7, 2)]);

        // Each starts once the one before has had its turn.
        fx.update(t0 + Duration::from_secs(5));
        fx.update(t0 + Duration::from_secs(10));
        assert_eq!(fx.take_draws().len(), 2);
        assert!(fx.draw_pending(0).is_empty());
    }

    fn timer(left: u32, of: u32) -> Option<duel_core::Timer> {
        Some(duel_core::Timer { left, of })
    }

    #[test]
    fn a_timer_counting_down_ticks_before_the_turn_banner() {
        let swords = CardRef::spell_trap(0, 2);
        let library = CardRef::monster(1, 0);
        let marks = |t: u32, n: u32| {
            vec![
                (swords, 72302403, Marks { timer: timer(t, 3), ..Default::default() }),
                (library, 70791313, Marks { spell: Some((n, Some(3))), ..Default::default() }),
            ]
        };
        let p = players(8000);
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::TurnStart { turn: 2, player: 1 }], &p, &p);
        let banner = fx.queue.len() - 1;
        fx.push_ticks(&marks(3, 1), &marks(2, 1));
        let CueKind::Ticks(ts) = &fx.queue[banner].kind else { panic!("no tick cue before the banner: {:?}", fx.queue) };
        assert_eq!(ts.len(), 1, "only the timer changed");
        assert_eq!((ts[0].at, ts[0].badge, ts[0].from, ts[0].to, ts[0].max), (swords, Badge::Timer, 3, 2, Some(3)));
        assert_eq!(fx.queue[banner].sfx, Some(Sfx::RemoveCounter));
        // Waiting: the badge still shows the old number.
        assert_eq!(fx.tick_of(swords, Badge::Timer, Instant::now()).map(|(t, k)| (t.from, k)), Some((3, None)));

        // A Spell Counter placed: one cue, the add sound.
        let mut fx = Fx::new([8000, 8000]);
        fx.push_ticks(&marks(2, 1), &marks(2, 2));
        let CueKind::Ticks(ts) = &fx.queue[0].kind else { panic!() };
        assert_eq!((ts[0].at, ts[0].badge, ts[0].from, ts[0].to, ts[0].spell), (library, Badge::Counter, 1, 2, true));
        assert_eq!(fx.queue[0].sfx, Some(Sfx::AddCounter));
    }

    #[test]
    fn timers_starting_or_ending_and_other_cards_are_no_ticks() {
        let r = CardRef::spell_trap(0, 0);
        let on = |m: Marks| vec![(r, 1, m)];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_ticks(&[], &on(Marks { timer: timer(3, 3), ..Default::default() }));
        fx.push_ticks(&on(Marks { timer: timer(1, 3), ..Default::default() }), &[]);
        fx.push_ticks(&on(Marks { timer: timer(1, 3), ..Default::default() }), &on(Marks::default()));
        // Another card now in the zone.
        fx.push_ticks(&on(Marks { other: Some(2), ..Default::default() }), &[(r, 2, Marks { other: Some(1), ..Default::default() })]);
        assert!(fx.queue.is_empty(), "{:?}", fx.queue);
        // The last counter removed is a tick (to 0).
        fx.push_ticks(&on(Marks { other: Some(1), ..Default::default() }), &on(Marks::default()));
        assert!(matches!(&fx.queue[0].kind, CueKind::Ticks(ts) if ts[0].from == 1 && ts[0].to == 0));
    }

    #[test]
    fn a_token_leaving_breaks_up_without_reaching_the_gy() {
        let mut before = players(8000);
        before[0].monsters[0] = Some(FieldCard::new(73915052, Position::FaceUpDefense, 1));
        before[0].monsters[1] = Some(FieldCard::new(5, Position::FaceUpAttack, 1));
        let after = players(8000);
        let events = [
            Event::Destroyed { player: 0, card: 73915052, battle: false },
            Event::Destroyed { player: 0, card: 5, battle: false },
        ];
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&events, &before, &after);
        fx.mark_tokens(|c| c == 73915052);
        let CueKind::Ruin(r) = fx.queue[0].kind.clone() else { panic!() };
        assert_eq!(r.cards.iter().map(|c| c.how).collect::<Vec<_>>(), [How::Pop, How::Shatter]);
        assert!(r.cards[0].wreck.pile.is_none());
        // Tributed, it pops too.
        fx.push_events(&[Event::Tribute { player: 0, card: 73915052 }, Event::Tribute { player: 0, card: 5 }], &before, &after);
        fx.mark_tokens(|c| c == 73915052);
        assert!(matches!(&fx.queue[1].kind, CueKind::Ruin(r) if r.cards[0].how == How::Pop));
        let t0 = Instant::now();
        let mut moved = Vec::new();
        for i in 0..6 {
            fx.update(t0 + Duration::from_secs(10 * i));
            moved.extend(fx.take_moves().iter().map(|g| g.card));
        }
        assert_eq!(moved, vec![5], "only the real card flies to the GY");
    }
}
