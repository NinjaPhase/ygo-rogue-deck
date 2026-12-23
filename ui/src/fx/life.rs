//! LP changing by a card's effect, as it is shown (the mockup's Fireballs
//! and Stream, see `docs/design/ui-themes/card-fx.html`; drawn by
//! `scene::clash::life`). LP paid or lost otherwise is a [`CueKind::Lp`],
//! battle damage part of its [`Clash`].

use super::*;

const FIRE_PRINCESS: CardId = 64752646;

/// One player's LP, from and to what.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LpChange {
    pub player: PlayerId,
    pub from: i32,
    pub to: i32,
}

/// Effect damage, or LP gained: to both players at once if one effect does
/// it to both.
#[derive(Debug, Clone, PartialEq)]
pub struct Life {
    /// Damage (else a gain).
    pub burn: bool,
    pub who: Vec<LpChange>,
    /// The card that does it, where it lies. `None`: none does, or it is
    /// nowhere to be seen.
    pub by: Option<CardRef>,
}

impl Life {
    /// How long a fireball flies.
    pub const FLIGHT: f32 = 330.0;
    /// The first fireball lands, or the light reaches the LP: they count
    /// from here.
    const HIT: [f32; 2] = [440.0, 370.0];

    pub fn hit(&self) -> f32 {
        Self::HIT[self.burn as usize]
    }

    /// When each of the fireballs for `c` lands: the more damage, the more
    /// of them.
    pub fn lands(c: &LpChange) -> Vec<f32> {
        let n = (2 + (c.from - c.to).abs() / 500).min(7);
        let gap = 120f32.min(420.0 / (n - 1) as f32);
        (0..n).map(|i| Self::HIT[1] + i as f32 * gap).collect()
    }

    /// When the LP have counted off (or up).
    pub fn counted(&self) -> f32 {
        if !self.burn {
            return self.hit() + 460.0;
        }
        self.who.iter().filter_map(|c| Self::lands(c).last().copied()).fold(0.0, f32::max) + 150.0
    }

    pub fn dur(&self) -> Duration {
        Duration::from_millis((self.counted() + if self.burn { 480.0 } else { 400.0 }) as u64)
    }

    /// `p`'s LP `ms` into it, if they change.
    pub fn lp(&self, p: PlayerId, ms: f32) -> Option<i32> {
        let c = self.who.iter().find(|c| c.player == p)?;
        let k = ((ms - self.hit()) / (self.counted() - self.hit())).clamp(0.0, 1.0);
        Some(c.from + ((c.to - c.from) as f32 * k).round() as i32)
    }

    pub(super) fn jolts(&self) -> Vec<(f32, f32)> {
        if !self.burn {
            return Vec::new();
        }
        self.who
            .iter()
            .flat_map(|c| {
                let amp = 4.0 + 6.0 * ((c.from - c.to) as f32 / 2000.0).min(1.0);
                Self::lands(c).into_iter().map(move |at| (at, amp))
            })
            .collect()
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        if self.burn {
            vec![(20.0, Sfx::PackFire, 0.8, 1.0), (self.hit(), Sfx::Damage, 1.0, 1.0)]
        } else {
            vec![(self.hit() - 40.0, Sfx::Recover, 1.0, 1.0)]
        }
    }

    pub(super) fn cue(self) -> Cue {
        let dur = self.dur();
        Cue::new(CueKind::Life(self), dur, None)
    }
}

impl Fx {
    /// The effect's `change`, after the events `so_far`.
    pub(super) fn life(&self, burn: bool, change: LpChange, so_far: &[Event], after: &[Player; 2]) -> Cue {
        // Fire Princess answers a gain by its player, not whatever gave it.
        let other = 1 - change.player;
        let answers = burn
            && so_far.iter().rev().find(|e| !matches!(e, Event::LpChanged { burn: true, .. })).is_some_and(|e| matches!(e, Event::LpChanged { player, delta, .. } if *player == other && *delta > 0));
        let princess = || after[other].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == FIRE_PRINCESS && m.position.is_face_up()));
        let by = match answers.then(princess).flatten() {
            Some(z) => Some(CardRef::monster(other, z)),
            None => self.cause.and_then(|c| c.2).filter(|at| at.loc != Location::Hand),
        };
        Life { burn, who: vec![change], by }.cue()
    }

    /// `life` with what follows it for the other player by the same effect.
    pub(super) fn both(&mut self, mut life: Life) -> Cue {
        while let Some(Cue { kind: CueKind::Life(n), .. }) = self.queue.front()
            && n.burn == life.burn
            && n.by == life.by
            && n.who.iter().all(|c| life.who.iter().all(|w| w.player != c.player))
        {
            life.who.extend(n.who.iter().copied());
            self.queue.pop_front();
        }
        life.cue()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn players() -> [Player; 2] {
        [Player::new(vec![]), Player::new(vec![])]
    }

    fn lp(player: PlayerId, delta: i32, burn: bool) -> Event {
        Event::LpChanged { player, delta, lp: 8000 + delta, battle: false, burn }
    }

    fn cues(events: &[Event], after: &[Player; 2]) -> Fx {
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(events, &players(), after);
        fx
    }

    #[test]
    fn damage_burns_a_gain_streams_and_a_cost_is_only_a_number() {
        let kind = |e| cues(&[e], &players()).queue[0].kind.clone();
        assert!(matches!(kind(lp(1, -500, true)), CueKind::Life(Life { burn: true, .. })));
        assert!(matches!(kind(lp(0, 1000, false)), CueKind::Life(Life { burn: false, .. })));
        assert!(matches!(kind(lp(0, -800, false)), CueKind::Lp { .. }));
    }

    #[test]
    fn both_players_burn_at_once_and_count_from_the_first_hit() {
        let mut fx = cues(&[lp(0, -1000, true), lp(1, -1000, true), lp(1, -500, true)], &players());
        let t0 = Instant::now();
        fx.update(t0);
        let Some((CueKind::Life(l), _)) = fx.current(t0) else { panic!() };
        let l = l.clone();
        assert_eq!(l.who.len(), 2, "the second hit on one player waits");
        let ms = |ms: f32| t0 + Duration::from_secs_f32(ms * crate::settings::anim_scale() / 1000.0);
        for p in 0..2 {
            assert_eq!(fx.shown_lp(p, ms(l.hit() - 5.0)), 8000);
            assert_eq!(fx.shown_lp(p, ms(l.counted() + 5.0)), 7000);
        }
    }

    #[test]
    fn more_damage_more_fireballs() {
        let n = |lost| Life::lands(&LpChange { player: 0, from: 8000, to: 8000 - lost }).len();
        assert_eq!([n(200), n(500), n(1000), n(8000)], [2, 3, 4, 7]);
    }

    #[test]
    fn fire_princess_throws_her_own() {
        let mut after = players();
        after[0].monsters[3] = Some(FieldCard::new(FIRE_PRINCESS, Position::FaceUpAttack, 1));
        let fx = cues(&[lp(0, 1000, false), lp(1, -500, true)], &after);
        let by: Vec<_> = fx.queue.iter().filter_map(|c| if let CueKind::Life(l) = &c.kind { Some(l.by) } else { None }).collect();
        assert_eq!(by, vec![None, Some(CardRef::monster(0, 3))]);
    }
}
