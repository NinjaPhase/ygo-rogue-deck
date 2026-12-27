//! Tweens card placements so the scene animates between states.
//!
//! Each frame the scene asks [`Animator::place`] where a card should be drawn,
//! giving the placement the duel state calls for. When that target changes,
//! the card eases from wherever it currently is to the new target.

use std::collections::HashMap;
use duel_core::plat::time::{Duration, Instant};

use duel_core::{CardId, CardRef, PlayerId};

use super::layout::Placement;
use super::math::Vec3;

pub const DURATION: Duration = Duration::from_millis(150);

/// How a card moves to a new target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub dur: Duration,
    /// Extra height (world units) at the middle of the move.
    pub arc: f32,
    /// Ease in and out (a flight) rather than only out (a nudge).
    pub ease_in_out: bool,
    /// It leaves a trail of light.
    pub trail: bool,
}

/// Small adjustments: hover lift, hand reflow, position changes.
pub const NUDGE: Motion = Motion {
    dur: DURATION,
    arc: 0.0,
    ease_in_out: false,
    trail: false,
};

/// A card played from hand, arcing onto the field.
pub const PLAY: Motion = Motion {
    dur: Duration::from_millis(350),
    arc: 0.6,
    ease_in_out: true,
    trail: false,
};

/// A card drawn from the Deck, arcing into the hand (and turning face-up on
/// the way, for a hand the human sees).
pub const DRAW: Motion = Motion {
    dur: Duration::from_millis(460),
    arc: 1.1,
    ease_in_out: true,
    trail: true,
};

/// A card thrown back to the hand from the field.
pub const THROWN: Motion = Motion {
    dur: Duration::from_millis(500),
    arc: 1.1,
    ease_in_out: false,
    trail: true,
};

/// A card up out of a pile, floating to the hand.
pub const FLOAT: Motion = Motion {
    dur: Duration::from_millis(440),
    arc: 0.4,
    ease_in_out: true,
    trail: true,
};

/// The rest of a hand sliding over to make room for a card flying in with
/// `m`, in step with it.
pub const fn hand_shift(m: Motion) -> Motion {
    Motion { arc: 0.0, ease_in_out: true, trail: false, ..m }
}

/// A card flying in a trail of light.
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    pub at: Placement,
    /// The Deck it was drawn from, which lights up.
    pub from: Option<Vec3>,
    /// Ms since it did, and how far through it is (0..1).
    pub ms: f32,
    pub k: f32,
    /// Where it was just before, the latest first.
    pub trail: Vec<Vec3>,
}

/// Identifies one drawn card across frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimKey {
    /// A card on the field, in a zone. Includes the card so a different card
    /// arriving in the same zone does not inherit the old one's motion.
    Field(CardRef, CardId),
    /// The `nth` copy of `card` in a player's hand: stable while other cards
    /// enter or leave the hand, so the rest slide into their new spots.
    Hand(PlayerId, CardId, usize),
}

#[derive(Debug, Clone, Copy)]
struct Tween {
    from: Placement,
    to: Placement,
    start: Instant,
    motion: Motion,
    /// The motion for the next retarget (set by [`Animator::start_from`]).
    pending: Option<Motion>,
    seen: bool,
}

impl Tween {
    fn progress(&self, now: Instant) -> f32 {
        let dur = crate::settings::scaled(self.motion.dur);
        let t = now.saturating_duration_since(self.start).as_secs_f32() / dur.as_secs_f32();
        t.clamp(0.0, 1.0)
    }

    fn at(&self, now: Instant) -> Placement {
        let t = self.progress(now);
        if t >= 1.0 {
            return self.to;
        }
        let e = if self.motion.ease_in_out {
            // ease-in-out cubic
            if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
        } else {
            1.0 - (1.0 - t).powi(3) // ease-out cubic
        };
        let lerp = |a: Vec3, b: Vec3| a + (b - a) * e;
        let mut pos = lerp(self.from.pos, self.to.pos);
        pos.z += (t * std::f32::consts::PI).sin() * self.motion.arc;
        Placement {
            pos,
            rot: lerp(self.from.rot, self.to.rot),
            roll: self.from.roll + (self.to.roll - self.from.roll) * e,
            face_down: self.to.face_down,
        }
    }
}

#[derive(Default)]
pub struct Animator {
    tweens: HashMap<AnimKey, Tween>,
}

impl Animator {
    /// Where to draw `key` now, given where the duel state puts it.
    pub fn place(&mut self, key: AnimKey, target: Placement, now: Instant) -> Placement {
        let tw = self.tweens.entry(key).or_insert(Tween {
            from: target,
            to: target,
            start: now - DURATION,
            motion: NUDGE,
            pending: None,
            seen: false,
        });
        tw.seen = true;
        if tw.to != target {
            tw.from = tw.at(now);
            tw.to = target;
            tw.start = now;
            tw.motion = tw.pending.take().unwrap_or(NUDGE);
        }
        tw.at(now)
    }

    /// Where `key` is drawn at `now`, if it is on screen.
    pub fn current(&self, key: AnimKey, now: Instant) -> Option<Placement> {
        self.tweens.get(&key).map(|t| t.at(now))
    }

    /// Make `key` start its next move from `from` with `motion` (a card
    /// arriving from another zone). Takes effect at the next
    /// [`Animator::place`], which supplies the destination.
    pub fn start_from(&mut self, key: AnimKey, from: Placement, motion: Motion, now: Instant) {
        self.tweens.insert(key, Tween {
            from,
            to: from,
            start: now,
            motion: NUDGE,
            pending: Some(motion),
            seen: true,
        });
    }

    /// Give `player`'s hand cards (all but `except`) `motion` for their next
    /// move, so the hand reflows smoothly around a card arriving.
    pub fn shift_hand(&mut self, player: PlayerId, except: AnimKey, motion: Motion) {
        for (key, tw) in &mut self.tweens {
            if matches!(key, AnimKey::Hand(p, ..) if *p == player) && *key != except {
                tw.pending = Some(motion);
            }
        }
    }

    /// Forget cards not placed since the last sweep (they left the scene).
    pub fn sweep(&mut self) {
        self.tweens.retain(|_, t| std::mem::take(&mut t.seen));
    }

    /// The cards flying in a trail of light.
    pub fn flights(&self, now: Instant) -> Vec<Flight> {
        let flying = self.tweens.values().filter(|t| t.motion.trail && t.progress(now) < 1.0);
        flying
            .map(|t| {
                let k = t.progress(now);
                let ago = |i: u32| now.checked_sub(crate::settings::scaled(Duration::from_millis(16)) * i).unwrap_or(now).max(t.start);
                Flight { at: t.at(now), from: (t.motion == DRAW).then_some(t.from.pos), ms: k * t.motion.dur.as_secs_f32() * 1000.0, k, trail: (1..9).map(|i| t.at(ago(i)).pos).collect() }
            })
            .collect()
    }

    /// Whether any card is still moving.
    pub fn busy(&self, now: Instant) -> bool {
        self.tweens.values().any(|t| t.progress(now) < 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::math::v3;

    fn at(x: f32) -> Placement {
        Placement {
            pos: v3(x, 0.0, 0.0),
            rot: v3(0.0, 0.0, 0.0),
            roll: 0.0,
            face_down: false,
        }
    }

    #[test]
    fn animator_interpolates_and_settles() {
        let key = AnimKey::Hand(0, 1, 0);
        let mut a = Animator::default();
        let t0 = Instant::now();
        // A new card appears in place, without motion.
        assert_eq!(a.place(key, at(0.0), t0), at(0.0));
        assert!(!a.busy(t0));
        // Retargeting starts from the current spot and eases to the target.
        assert_eq!(a.place(key, at(1.0), t0), at(0.0));
        assert!(a.busy(t0));
        let mid = a.place(key, at(1.0), t0 + DURATION / 2).pos.x;
        assert!(mid > 0.5 && mid < 1.0, "ease-out is past halfway: {mid}");
        let end = t0 + DURATION;
        assert_eq!(a.place(key, at(1.0), end), at(1.0));
        assert!(!a.busy(end));
    }

    #[test]
    fn sweep_drops_unseen_and_start_from_moves() {
        let mut a = Animator::default();
        let t0 = Instant::now();
        let (k1, k2) = (AnimKey::Hand(0, 1, 0), AnimKey::Hand(0, 2, 0));
        a.place(k1, at(0.0), t0);
        a.place(k2, at(0.0), t0);
        a.sweep();
        a.place(k1, at(0.0), t0);
        a.sweep();
        assert!(a.tweens.contains_key(&k1) && !a.tweens.contains_key(&k2));

        a.start_from(k2, at(-2.0), NUDGE, t0);
        assert_eq!(a.place(k2, at(3.0), t0), at(-2.0));
        assert_eq!(a.place(k2, at(3.0), t0 + DURATION), at(3.0));
    }

    #[test]
    fn shift_hand_slows_the_next_reflow_once() {
        let mut a = Animator::default();
        let t0 = Instant::now();
        let (mine, other, theirs) = (AnimKey::Hand(0, 1, 0), AnimKey::Hand(0, 2, 0), AnimKey::Hand(1, 3, 0));
        for k in [mine, other, theirs] {
            a.place(k, at(0.0), t0);
        }
        a.shift_hand(0, other, hand_shift(DRAW));
        a.place(mine, at(1.0), t0);
        a.place(other, at(1.0), t0);
        a.place(theirs, at(1.0), t0);
        let later = t0 + DURATION;
        assert_ne!(a.place(mine, at(1.0), later), at(1.0), "still sliding with the drawn card");
        assert_eq!(a.place(other, at(1.0), later), at(1.0), "the drawn card itself is left alone");
        assert_eq!(a.place(theirs, at(1.0), later), at(1.0), "the other hand is left alone");
        assert_eq!(a.place(mine, at(1.0), t0 + DRAW.dur), at(1.0));
        // The next move is an ordinary nudge again.
        a.place(mine, at(2.0), t0 + DRAW.dur);
        assert!(!a.busy(t0 + DRAW.dur + DURATION));
    }

    #[test]
    fn play_motion_arcs_and_lands() {
        let mut a = Animator::default();
        let key = AnimKey::Hand(0, 5, 0);
        let t0 = Instant::now();
        a.start_from(key, at(0.0), PLAY, t0);
        assert_eq!(a.place(key, at(4.0), t0), at(0.0));
        let mid = a.place(key, at(4.0), t0 + PLAY.dur / 2);
        assert!((mid.pos.x - 2.0).abs() < 1e-3, "halfway along: {mid:?}");
        assert!((mid.pos.z - PLAY.arc).abs() < 1e-3, "lifted at the top of the arc: {mid:?}");
        // Still flying after the short nudge time, landed after the play time.
        assert!(a.busy(t0 + DURATION));
        assert_eq!(a.place(key, at(4.0), t0 + PLAY.dur), at(4.0));
        assert!(!a.busy(t0 + PLAY.dur));
        // The next retarget is an ordinary nudge again.
        a.place(key, at(5.0), t0 + PLAY.dur);
        assert!(!a.busy(t0 + PLAY.dur + DURATION));
    }
}
