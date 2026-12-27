//! LP changing by a card's effect, as it is shown (the mockup's Fireballs
//! and Stream, see `docs/design/ui-themes/card-fx.html`; drawn by
//! `scene::clash::life`). LP paid or lost otherwise is a [`CueKind::Lp`],
//! battle damage part of its [`Clash`].

use super::*;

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
    /// The sigil or curse that does: its medal fires, or pours.
    pub sigil: Option<Medal>,
    /// The damage sigils stopped or cut: `who`'s one is what is left.
    pub blocked: Option<Blocked>,
    /// The way of its own it is told in, if it has one.
    pub own: Option<LifeOwn>,
}

impl Life {
    /// How long a fireball flies.
    pub const FLIGHT: f32 = 330.0;
    /// The first fireball lands, or the light reaches the LP: they count
    /// from here.
    const HIT: [f32; 2] = [440.0, 370.0];

    /// Every change of LP in it.
    pub fn changes(&self) -> impl Iterator<Item = &LpChange> {
        self.who.iter().chain(self.back())
    }

    /// What a sigil sends back of the damage.
    pub fn back(&self) -> Option<&LpChange> {
        if let Some(LifeOwn::Reflect { back }) = &self.own { Some(back) } else { None }
    }

    /// When what is sent back lands.
    pub fn returns(&self) -> f32 {
        self.wards().map_or(0.0, |w| w.0) + LifeOwn::REFLECTS
    }

    /// The medals it is told with, over the HUD (but for a shield's).
    pub fn medals(&self) -> Vec<Medal> {
        match &self.own {
            Some(LifeOwn::Turned { by }) => vec![by.clone()],
            // The feather too.
            Some(LifeOwn::Rebirth { .. }) => self.sigil.iter().flat_map(|m| [m.clone(), m.beside("PhoenixFeather.png")]).collect(),
            _ => self.sigil.iter().cloned().collect(),
        }
    }

    pub fn hit(&self) -> f32 {
        if let Some(at) = self.own.as_ref().and_then(LifeOwn::hit) {
            return at;
        }
        if let Some((at, b)) = self.wards() {
            return at + if b.left > 0 { Blocked::FALLS } else { 0.0 };
        }
        Self::HIT[self.burn as usize] + self.lead()
    }

    /// When it lands on a sigil's shield, if it does.
    pub fn wards(&self) -> Option<(f32, &Blocked)> {
        self.blocked.as_ref().map(|b| (self.lead() + if b.left > 0 { 560.0 } else { 620.0 }, b))
    }

    /// How much later all of it comes: a sigil's medal is out first.
    pub fn lead(&self) -> f32 {
        match self.sigil {
            Some(_) if self.burn => 250.0,
            Some(_) => 110.0,
            None => 0.0,
        }
    }

    /// When each of the fireballs for `c` lands: the more damage, the more
    /// of them.
    pub fn lands(&self, c: &LpChange) -> Vec<f32> {
        if let Some((at, _)) = self.wards() {
            return vec![at];
        }
        if let Some(at) = self.own.as_ref().and_then(LifeOwn::hit) {
            return vec![at];
        }
        let n = (2 + (c.from - c.to).abs() / 500).min(7);
        let gap = 120f32.min(420.0 / (n - 1) as f32);
        (0..n).map(|i| Self::HIT[1] + self.lead() + i as f32 * gap).collect()
    }

    /// When the LP have counted off (or up).
    pub fn counted(&self) -> f32 {
        if !self.burn || self.blocked.is_some() || self.own.is_some() {
            return self.hit() + 460.0;
        }
        self.who.iter().filter_map(|c| self.lands(c).last().copied()).fold(0.0, f32::max) + 150.0
    }

    pub fn dur(&self) -> Duration {
        if let Some((at, b)) = self.wards() {
            let back = self.back().map_or(0.0, |_| self.returns() + 860.0);
            return Duration::from_millis((at + b.after()).max(back) as u64);
        }
        if let Some(own) = &self.own {
            return Duration::from_millis(own.end() as u64);
        }
        Duration::from_millis((self.counted() + if self.burn { 480.0 } else { 400.0 }) as u64)
    }

    /// `p`'s LP `ms` into it, if they change.
    pub fn lp(&self, p: PlayerId, ms: f32) -> Option<i32> {
        if let Some(c) = self.back().filter(|c| c.player == p) {
            let k = ((ms - self.returns()) / 460.0).clamp(0.0, 1.0);
            return Some(c.from + ((c.to - c.from) as f32 * k).round() as i32);
        }
        let c = self.who.iter().find(|c| c.player == p)?;
        let k = ((ms - self.hit()) / (self.counted() - self.hit())).clamp(0.0, 1.0);
        Some(c.from + ((c.to - c.from) as f32 * k).round() as i32)
    }

    pub(super) fn jolts(&self) -> Vec<(f32, f32)> {
        if let Some((at, b)) = self.wards() {
            let mut out = if b.left > 0 { vec![(at, 5.0), (self.hit(), 4.0)] } else { vec![(at, 7.0)] };
            out.extend(self.back().map(|_| (self.returns(), 6.0)));
            return out;
        }
        if let Some(own) = &self.own {
            return own.jolts(self.burn);
        }
        if !self.burn {
            return Vec::new();
        }
        self.who
            .iter()
            .flat_map(|c| {
                let amp = 4.0 + 6.0 * ((c.from - c.to) as f32 / 2000.0).min(1.0);
                self.lands(c).into_iter().map(move |at| (at, amp))
            })
            .collect()
    }

    pub(super) fn sounds(&self) -> Vec<TimedSound> {
        if let Some(own) = self.own.as_ref().filter(|_| self.blocked.is_none()) {
            return own.sounds(self.burn);
        }
        let back = self.back().into_iter().flat_map(|_| [(self.returns() - 400.0, Sfx::Whoosh, 1.0, 1.2), (self.returns(), Sfx::Damage, 1.0, 1.0)]);
        let out = self.sigil.iter().map(|_| (60.0, Sfx::PopIn, 0.8, 1.0));
        out.chain(if let Some((at, b)) = self.wards() {
            [(at - Self::FLIGHT, Sfx::PackFire, 0.8, 1.0)].into_iter().chain(b.sounds(at)).collect()
        } else if self.burn {
            vec![(self.lead() + 20.0, Sfx::PackFire, 0.8, 1.0), (self.hit(), Sfx::Damage, 1.0, 1.0)]
        } else {
            vec![(self.hit() - 40.0, Sfx::Recover, 1.0, 1.0)]
        }).chain(back).collect()
    }

    pub(super) fn cue(self) -> Cue {
        let dur = self.dur();
        Cue::new(CueKind::Life(self), dur, None)
    }
}

impl Fx {
    /// The effect does `change`. `more`: it goes on from the damage before
    /// it, and adds to that.
    pub(super) fn life(&mut self, burn: bool, change: LpChange, more: bool) {
        let by = self.cause.and_then(|c| c.2).filter(|at| at.loc != Location::Hand);
        let sigil = self.at_work();
        let blocked = self.cut.take_if(|b| burn && b.player == change.player);
        let own = self.life_own(burn, sigil.as_ref()).filter(|_| blocked.is_none());
        // Its own damage done, the effect it came amid goes on. (A sigil
        // that came amid none may do more.)
        if let Some(was) = self.applied.take_if(|was| sigil.is_none() || was.is_some()) {
            self.cause = was;
        }
        if burn && blocked.is_none() && own.is_none() && sigil.as_ref().is_some_and(|m| m.is(Own::Reflect)) && self.sent_back(change) {
            return;
        }
        if more
            && own.is_none()
            && blocked.is_none()
            && let Some(cue) = self.queue.iter_mut().rev().find(|c| matches!(&c.kind, CueKind::Life(l) if l.burn && l.by == by && l.sigil == sigil && l.blocked.is_none() && l.own.is_none()))
            && let CueKind::Life(l) = &mut cue.kind
        {
            match l.who.iter_mut().find(|c| c.player == change.player) {
                Some(c) => c.to = change.to,
                None => l.who.push(change),
            }
            cue.dur = l.dur();
            return;
        }
        self.queue.push_back(Life { burn, who: vec![change], by, sigil, blocked, own }.cue());
    }

    /// `life` with what follows it for the other player by the same effect.
    pub(super) fn both(&mut self, mut life: Life) -> Cue {
        while let Some(Cue { kind: CueKind::Life(n), .. }) = self.queue.front()
            && n.burn == life.burn
            && n.by == life.by
            && n.sigil == life.sigil
            && n.blocked.is_none()
            && life.blocked.is_none()
            && n.own.is_none()
            && life.own.is_none()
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
        let n = |lost| {
            let c = LpChange { player: 0, from: 8000, to: 8000 - lost };
            Life { burn: true, who: vec![c], by: None, sigil: None, blocked: None, own: None }.lands(&c).len()
        };
        assert_eq!([n(200), n(500), n(1000), n(8000)], [2, 3, 4, 7]);
    }

    fn applies(at: CardRef) -> Event {
        Event::Applies { player: at.player, card: 9, at }
    }

    fn shown(fx: &Fx) -> Vec<(Option<CardRef>, usize)> {
        fx.queue
            .iter()
            .filter_map(|c| match &c.kind {
                CueKind::Cast(c) => Some((Some(c.at), 0)),
                CueKind::Life(l) => Some((l.by, l.who.len())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn what_applies_with_no_chain_is_shown_activating_first() {
        let her = CardRef::monster(0, 3);
        // Twice: she answers each gain. Then the gain's own card burns.
        let fx = cues(&[lp(0, 1000, false), applies(her), lp(1, -500, true), lp(0, 1000, false), applies(her), lp(1, -500, true), lp(1, -300, true)], &players());
        let her = Some(her);
        assert_eq!(shown(&fx), vec![(None, 1), (her, 0), (her, 1), (None, 1), (her, 0), (her, 1), (None, 1)]);
    }

    #[test]
    fn damage_for_each_of_many_cards_is_shown_once() {
        let it = CardRef::spell_trap(0, 1);
        let burn = |player, lp| Event::LpChanged { player, delta: -300, lp, battle: false, burn: true };
        let fx = cues(&[applies(it), burn(1, 7700), applies(it), burn(1, 7400), applies(it), burn(0, 7700)], &players());
        assert_eq!(shown(&fx), vec![(Some(it), 0), (Some(it), 2)]);
        let CueKind::Life(l) = &fx.queue[1].kind else { panic!() };
        assert_eq!(l.who[0], LpChange { player: 1, from: 8000, to: 7400 });
    }

    #[test]
    fn what_applies_amid_a_chain_leaves_the_chain_as_it_was() {
        let mut fx = Fx::new([8000, 8000]);
        let mut now = Instant::now();
        let on = |link, z| Event::Activate { player: 0, card: 5 + link as CardId, targets: vec![], link, from: Some(CardRef::spell_trap(0, z)) };
        let mut field = players();
        for z in 0..2 {
            field[0].spell_traps[z] = Some(FieldCard::new(6 + z as CardId, Position::FaceUpAttack, 1));
        }
        fx.push_events(&[on(1, 0), on(2, 1), applies(CardRef::monster(0, 3))], &field, &field);
        for _ in 0..40 {
            fx.update(now);
            now += Duration::from_millis(500);
        }
        assert_eq!(fx.chain_view(now).iter().map(|l| l.n).collect::<Vec<_>>(), vec![1, 2]);
    }
}
