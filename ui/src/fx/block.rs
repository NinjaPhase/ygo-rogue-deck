//! What sigils and curses stop, as it is shown (the lab's "Blocks",
//! `docs/design/ui-themes/sigil-fx.html`; drawn by
//! `scene::clash::sigil::block`): damage that lands on a shield at the LP
//! box ([`Blocked`], in a [`Clash`] or a [`Life`]), and cards a shell keeps
//! from being destroyed ([`Shell`], in a [`Clash`] or a [`Guard`]). What
//! they negate is a [`Stamp`] with a medal in it.

use super::*;

/// Damage that sigils or curses stop, or cut down.
#[derive(Debug, Clone, PartialEq)]
pub struct Blocked {
    /// Whose LP it was for.
    pub player: PlayerId,
    /// What it would have been, and what is left of it.
    pub full: i32,
    pub left: i32,
    pub medals: Vec<Medal>,
    /// Left out of `medals`.
    pub more: usize,
}

impl Blocked {
    /// The most medals beside the shield.
    pub const MOST: usize = 3;
    /// After it lands on the shield: the number is cut, and what is left
    /// reaches the LP.
    pub const CUT: f32 = 160.0;
    pub const FALLS: f32 = 300.0;

    /// How long it goes on after it landed.
    pub fn after(&self) -> f32 {
        if self.left > 0 { 1190.0 } else { 880.0 }
    }

    pub(super) fn sounds(&self, lands: f32) -> Vec<TimedSound> {
        let mut out = vec![(lands - 340.0, Sfx::PopIn, 0.9, 0.8), (lands, Sfx::PackClank, 1.0, if self.left > 0 { 1.2 } else { 1.0 })];
        if self.left > 0 {
            out.push((lands + Self::FALLS, Sfx::Damage, 1.0, 1.0));
        } else {
            out.push((lands + 10.0, Sfx::PackBoom, 0.4, 1.4));
        }
        out
    }
}

/// A card that would be destroyed, but for a sigil or curse.
#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub at: CardRef,
    pub card: CardId,
    pub defense: bool,
    pub face_down: bool,
    pub medal: Medal,
}

impl Shell {
    /// After the hit: it falls apart, and all is gone.
    pub const FALLS: f32 = 380.0;
    pub const OVER: f32 = 1000.0;

    /// `hit`, `falls`: when.
    pub(super) fn sounds(hit: f32, falls: f32) -> Vec<TimedSound> {
        vec![(hit - 260.0, Sfx::PopIn, 0.9, 0.8), (hit, Sfx::PackClank, 1.0, 1.0), (falls, Sfx::Destroyed, 0.4, 1.6)]
    }
}

/// Cards kept from an effect that would destroy them.
#[derive(Debug, Clone, PartialEq)]
pub struct Guard {
    pub on: Vec<Shell>,
}

impl Guard {
    pub const HIT: f32 = 600.0;
    pub const END: f32 = Self::HIT + Shell::OVER;

    pub(super) fn cue(self) -> Cue {
        Cue::new(CueKind::Guard(self), Duration::from_millis(Self::END as u64), None)
    }
}

impl Fx {
    pub(super) fn medal_of(&self, card: CardId, player: PlayerId) -> Medal {
        self.medals.get(&card).cloned().unwrap_or(Medal { owner: player, ..Medal::default() })
    }

    /// `by` leaves `left` of the `full` damage to `player`, whose LP are
    /// `lp`. The [`Event::LpChanged`] of what is left comes next.
    pub(super) fn blocked(&mut self, player: PlayerId, [full, left]: [i32; 2], battle: bool, by: &[CardId], lp: i32) {
        let mut medals: Vec<Medal> = by.iter().map(|&c| self.medal_of(c, player)).collect();
        let more = medals.len().saturating_sub(Blocked::MOST);
        // (Straw Doll is always seen.)
        medals.sort_by_key(|m| !m.is(Own::Doll));
        medals.truncate(Blocked::MOST);
        let b = Blocked { player, full, left, medals, more };
        if battle
            && let Some(Cue { kind: CueKind::Clash(c), dur, .. }) = self.queue.back_mut()
            && c.blocked.is_none()
        {
            c.blocked = Some(b);
            *dur = c.dur();
            return;
        }
        self.cut = Some(b);
        if left == 0 {
            self.life(true, LpChange { player, from: lp, to: lp }, false);
        }
    }

    /// `card` at `at` is kept by the sigil or curse `by`. `first`: this
    /// batch's first cue.
    pub(super) fn saved(&mut self, first: usize, after: &[Player; 2], at: CardRef, card: CardId, battle: bool, by: CardId) {
        let pl = &after[at.player];
        let lies = match at.loc {
            Location::Monster => pl.monsters.get(at.idx).and_then(|m| m.as_ref()),
            Location::SpellTrap => pl.spell_traps.get(at.idx).and_then(|m| m.as_ref()),
            Location::FieldZone => pl.field_zone.as_ref(),
            _ => return,
        }
        .map(|f| f.position);
        let shell = Shell {
            at,
            card,
            defense: at.loc == Location::Monster && lies.is_some_and(|p| !p.is_attack()),
            face_down: lies.is_some_and(|p| !p.is_face_up()),
            medal: self.medal_of(by, at.player),
        };
        if battle
            && let Some(Cue { kind: CueKind::Clash(c), dur, .. }) = self.queue.back_mut()
        {
            c.saved.push(shell);
            *dur = c.dur();
            return;
        }
        // Before what the same effect does destroy; with the others it
        // doesn't.
        let mut i = self.queue.len();
        while i > first && matches!(self.queue[i - 1].kind, CueKind::Ruin(_) | CueKind::ToGrave(_) | CueKind::Sound) {
            i -= 1;
        }
        if i > first
            && let CueKind::Guard(g) = &mut self.queue[i - 1].kind
        {
            if g.on.iter().all(|s| s.at != at) {
                g.on.push(shell);
            }
            return;
        }
        self.queue.insert(i, Guard { on: vec![shell] }.cue());
        self.turn_cue = self.turn_cue.map(|t| if i <= t { t + 1 } else { t });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: CardId = duel_core::SIGIL_ID_BASE;

    fn fx() -> Fx {
        let mut fx = Fx::new([8000, 8000]);
        fx.know_sigils((0..8).map(|n| (S + n, Medal { name: format!("S{n}"), ..Medal::default() })));
        fx
    }

    fn up(card: CardId) -> Option<FieldCard> {
        Some(FieldCard::new(card, Position::FaceUpAttack, 1))
    }

    fn field(mine: &[CardId], theirs: &[CardId]) -> [Player; 2] {
        [mine, theirs].map(|cards| {
            let mut p = Player::new(vec![]);
            for (z, &c) in cards.iter().enumerate() {
                p.monsters[z] = up(c);
            }
            p
        })
    }

    fn cut(full: i32, left: i32, battle: bool) -> Event {
        Event::DamageCut { player: 0, full, left, battle, by: vec![S] }
    }

    fn lost(n: i32, battle: bool) -> Event {
        Event::LpChanged { player: 0, delta: -n, lp: 8000 - n, battle, burn: !battle }
    }

    fn pushed(events: &[Event], before: &[Player; 2], after: &[Player; 2]) -> Fx {
        let mut fx = fx();
        fx.push_events(events, before, after);
        fx
    }

    /// The LP shown `ms` into the cue playing.
    fn shown(fx: &mut Fx, ms: f32) -> i32 {
        let t0 = Instant::now();
        fx.update(t0);
        fx.shown_lp(0, t0 + Duration::from_secs_f32(ms * crate::settings::anim_scale() / 1000.0))
    }

    #[test]
    fn effect_damage_lands_on_the_shield_and_only_the_rest_on_the_lp() {
        let none = field(&[], &[]);
        let mut fx = pushed(&[cut(800, 400, false), lost(400, false)], &none, &none);
        assert_eq!(fx.queue.len(), 1);
        let CueKind::Life(l) = fx.queue[0].kind.clone() else { panic!("{:?}", fx.queue[0].kind) };
        assert_eq!(l.lands(&l.who[0]).len(), 1, "one ball, one number");
        assert!(l.hit() > l.lands(&l.who[0])[0]);
        assert_eq!((shown(&mut fx, l.hit() - 5.0), shown(&mut fx, l.counted() + 5.0)), (8000, 7600));
        // Stopped: no LP change comes, and it is shown all the same.
        let fx = pushed(&[cut(500, 0, false)], &none, &none);
        assert!(matches!(&fx.queue[0].kind, CueKind::Life(l) if l.blocked.as_ref().is_some_and(|b| b.left == 0) && l.who[0].from == l.who[0].to));
        // The next damage, not cut, is its own.
        let fx = pushed(&[cut(500, 0, false), lost(400, false)], &none, &none);
        assert_eq!(fx.queue.iter().map(|c| matches!(&c.kind, CueKind::Life(l) if l.blocked.is_some())).collect::<Vec<_>>(), [true, false]);
    }

    fn battled(direct: bool) -> Event {
        Event::Battled { attacker: CardRef::monster(1, 0), card: 2, atk: 2000, defender: (!direct).then_some((CardRef::monster(0, 0), 1)), against: 1000, defense: false }
    }

    #[test]
    fn battle_damage_lands_on_the_shield_in_the_clash() {
        let f = field(&[1], &[2]);
        let clash = |fx: &Fx| match fx.queue.iter().collect::<Vec<_>>()[..] {
            [Cue { kind: CueKind::Clash(c), dur, .. }] => (c.clone(), dur.as_secs_f32() * 1000.0),
            _ => panic!("{:?}", fx.queue),
        };
        let (c, end) = clash(&pushed(&[battled(true), cut(2000, 0, true)], &f, &f));
        assert_eq!((c.wards(), c.struck_for(), c.damage), (Some(Clash::HIT), 2000, None));
        assert!(end > Clash::HIT + 880.0);
        let (c, _) = clash(&pushed(&[battled(false), cut(1000, 500, true), lost(500, true)], &f, &f));
        assert_eq!((c.wards(), c.struck_for(), c.damage), (Some(Clash::LP_AT), 1000, Some((0, 8000, 7500))));
        assert!(c.lp_at() > Clash::LP_AT);
        let mut fx = pushed(&[battled(false), cut(1000, 500, true), lost(500, true)], &f, &f);
        assert_eq!((shown(&mut fx, c.lp_at() - 5.0), shown(&mut fx, 2100.0)), (8000, 7500));
    }

    fn save(z: usize, battle: bool) -> Event {
        Event::Saved { player: 0, card: 1, at: CardRef::monster(0, z), battle, by: S }
    }

    #[test]
    fn what_survives_is_shelled_before_the_rest_breaks() {
        let (before, after) = (field(&[1, 3, 1, 4], &[]), {
            let mut f = field(&[1, 3, 1, 4], &[]);
            (f[0].monsters[1], f[0].monsters[3]) = (None, None);
            f[0].graveyard = vec![3, 4].into();
            f
        });
        let gone = |card| Event::Destroyed { player: 0, card, battle: false };
        let fx = pushed(&[save(0, false), gone(3), save(2, false), gone(4)], &before, &after);
        let kinds: Vec<_> = fx.queue.iter().map(|c| match &c.kind {
            CueKind::Guard(g) => ("shells", g.on.len()),
            CueKind::Ruin(r) => ("breaks", r.cards.len()),
            k => panic!("{k:?}"),
        }).collect();
        assert_eq!(kinds, [("shells", 2), ("breaks", 2)]);
        // By battle, it is in the clash.
        let fx = pushed(&[battled(false), save(0, true)], &before, &before);
        assert!(matches!(fx.queue.iter().collect::<Vec<_>>()[..], [Cue { kind: CueKind::Clash(c), .. }] if c.saved.len() == 1));
    }

    #[test]
    fn a_sigils_negation_has_its_medal() {
        let f = field(&[1], &[]);
        let stamp = |by| {
            let fx = pushed(&[Event::Negated { player: 0, card: 1, by }], &f, &f);
            let Some(CueKind::Stamp(s)) = fx.queue.front().map(|c| c.kind.clone()) else { panic!() };
            s
        };
        let (plain, clamped) = (stamp(None), stamp(Some(S)));
        assert!(plain.sigil.is_none() && clamped.sigil.as_ref().is_some_and(|m| m.name == "S0"));
        assert!(clamped.hit() > plain.hit() && clamped.dur() > plain.dur());
    }
}
