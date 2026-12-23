//! What the duel's in-frame HUD and effects show now.

use std::time::Instant;

use crate::battle::Battle;
use crate::fx::{Badge, CastKind, CueKind, DICE_LAND, LinkView};
use crate::scene::clash::{self, summon::SummonView};
use crate::scene::clash::{ClashView, Playing, lights};
use crate::scene::hud::{CardBadges, ChipKind, Hud, HudEffect, PlayerHud, ShowFace, Shown, StatPlate};
use crate::scene::{FxView, HUMAN};
use crate::theme;

/// What the in-frame HUD shows now. Its phase track only shows where the
/// duel is (nothing in it is clickable: the phase overlay changes phase).
pub(crate) fn build_hud(b: &Battle, now: Instant) -> Hud {
    let d = &b.duel;
    let players = [0, 1].map(|p| PlayerHud {
        name: b.name(p),
        lp: b.fx.shown_lp(p, now),
        start_lp: if p == HUMAN { duel_core::state::STARTING_LP } else { b.stats.opponent_start_lp },
        active: d.turn_player == p && !d.is_over(),
        avatar: if p == HUMAN { b.player_portrait.is_some() } else { b.opponent_portrait.is_some() },
    });
    let center = b.result_text().unwrap_or_else(|| {
        let mut s = format!(
            "Turn {} \u{B7} {}",
            d.turn,
            if d.turn_player == HUMAN { "Your turn" } else { "Opponent's turn" }
        );
        // Final Countdown: the furthest on, and whose it is.
        if let Some((p, n)) = d.countdowns().into_iter().max_by_key(|&(_, n)| n) {
            s += &format!(" \u{B7} {} countdown {n}/20", if p == HUMAN { "Your" } else { "Their" });
        }
        s
    });
    let clash = clash_view(b, now);
    // The fighters' plates and badges go while they fight (the clash shows
    // its own numbers), a Summoned monster's till it has landed.
    let away = |r| clash.as_ref().is_some_and(|c| c.hides_plate(r));
    let effect = b.fx.current(now).and_then(|(kind, t)| match kind {
        CueKind::Banner(text) => Some(HudEffect::Banner { text: text.clone(), t }),
        CueKind::Showcase { card, style, token_from, .. } => Some(HudEffect::Showcase {
            card: *card,
            style: *style,
            token_from: *token_from,
            t,
            face: show_face(b, *card),
        }),
        CueKind::Lp { player, from, to, .. } => Some(HudEffect::Lp {
            player: *player,
            delta: to - from,
            t,
        }),
        CueKind::Clash(_) | CueKind::Stamp(_) => clash_view(b, now).map(|c| HudEffect::Clash(Box::new(c))),
        CueKind::Coin { results } => Some(HudEffect::Coin { results: results.clone(), t }),
        CueKind::Dice { player, result } => Some(HudEffect::Dice { mine: *player == HUMAN, result: *result, t }),
        _ => None,
    });
    Hud {
        players,
        center,
        turn: d.turn,
        // Not before the blow that ends it has been shown.
        over: d.is_over() && !b.fx.busy(),
        shadow: theme::shadow(),
        // Only a Shadow Duel's marquee moves with it (it's in the frame's
        // cache key: another duel's frame stays cached).
        clock: if theme::shadow() { crate::widgets::backdrop::clock_at(now) } else { 0.0 },
        phase: d.phase,
        enabled: Vec::new(),
        hover: None,
        pad_focus: None,
        // Not over a zone whose monster is still to arrive.
        labels: {
            let pending = b.fx.summon_pending();
            stat_plates(b, now).into_iter().filter(|l| !pending.contains(&l.r) && !away(l.r)).collect()
        },
        badges: {
            let pending = b.fx.summon_pending();
            let mut out: Vec<CardBadges> = badges(b, now).into_iter().filter(|c| !pending.contains(&c.r) && !away(c.r)).collect();
            for (r, delta, t) in dice_chips(b, now) {
                match out.iter_mut().find(|c| c.r == r) {
                    Some(c) => c.chip = Some((delta, ChipKind::Stats, t)),
                    None => out.push(CardBadges {
                        r,
                        defense: d.field_card(r).is_some_and(|f| !f.position.is_attack()),
                        timer: None,
                        doom: None,
                        counter: None,
                        spell: false,
                        chip: Some((delta, ChipKind::Stats, t)),
                    }),
                }
            }
            out
        },
        chain: chain_view(b, now),
        effect,
    }
}

/// The chain on the field, its targets only where they still are.
fn chain_view(b: &Battle, now: Instant) -> Vec<LinkView> {
    let mut links = b.fx.chain_view(now);
    for l in &mut links {
        l.targets.retain(|&(r, card)| b.duel.card_at(r) == Some(card));
    }
    links
}

/// The monsters' ATK/DEF plates: as they were before a die was rolled
/// until it lands (Skull Dice's loss shows once the result does).
fn stat_plates(b: &Battle, now: Instant) -> Vec<StatPlate> {
    let mut plates = b.monster_stats();
    if b.fx.dice_rolling(now).is_some_and(|t| t < DICE_LAND) {
        for p in &mut plates {
            if let Some(was) = b.stats_held.iter().find(|h| h.r == p.r) {
                (p.atk, p.def) = (was.atk, was.def);
            }
        }
    }
    plates
}

/// Once a die lands, a chip rising over each monster whose ATK/DEF it
/// changed: where, by how much, 0..1 through the rest of the roll.
fn dice_chips(b: &Battle, now: Instant) -> Vec<(duel_core::CardRef, i32, f32)> {
    let Some(t) = b.fx.dice_rolling(now).filter(|&t| t >= DICE_LAND) else { return Vec::new() };
    let t = (t - DICE_LAND) / (1.0 - DICE_LAND);
    b.monster_stats()
        .into_iter()
        .filter_map(|p| {
            let was = b.stats_held.iter().find(|h| h.r == p.r)?;
            let delta = if p.atk != was.atk { p.atk - was.atk } else { p.def - was.def };
            (delta != 0).then_some((p.r, delta, t))
        })
        .collect()
}

/// The battle or Summon playing now, with each fighter's lights by its
/// attribute.
fn clash_view(b: &Battle, now: Instant) -> Option<ClashView> {
    let of = |card| lights(b.duel.card(card).and_then(|c| c.attribute.as_deref()));
    let (kind, ms) = b.fx.current_ms(now)?;
    match kind {
        CueKind::Clash(c) => Some(ClashView { playing: Playing::Clash(c.clone()), ms, lights: [of(c.card), of(c.target.map_or(c.card, |t| t.1))] }),
        CueKind::Wreck(w) => Some(ClashView { playing: Playing::Wreck(*w), ms, lights: [of(w.ghost.card); 2] }),
        CueKind::Summon(s) => {
            let level = |card| b.duel.card(card).map_or(1, |c| c.level.max(1));
            let first = s.cards.first()?.card;
            let view = SummonView { summon: s.clone(), level: level(first), used: s.used.iter().map(|w| level(w.ghost.card)).collect() };
            Some(ClashView { playing: Playing::Summon(view), ms, lights: [of(first); 2] })
        }
        CueKind::Cast(c) => Some(ClashView { playing: Playing::Cast(c.clone()), ms, lights: [of(c.card); 2] }),
        CueKind::Field(f) => Some(ClashView { playing: Playing::Field(*f), ms, lights: [of(f.card.unwrap_or(0)); 2] }),
        CueKind::Stamp(s) => Some(ClashView { playing: Playing::Stamp(*s), ms, lights: [of(s.card); 2] }),
        _ => None,
    }
}

/// The field part of the effect playing now, for the 3D scene.
pub(crate) fn fx_view(b: &Battle, now: Instant) -> FxView {
    let mut v = FxView {
        ghosts: b.fx.ghosts(),
        grave_pending: [0, 1].map(|p| b.fx.grave_pending(p, now)),
        banish_pending: [0, 1].map(|p| b.fx.banish_pending(p, now)),
        draw_pending: [0, 1].map(|p| b.fx.draw_pending(p)),
        hand_held: [0, 1].map(|p| b.fx.hand_held(p)),
        upcoming: b.fx.upcoming(),
        summon_pending: b.fx.summon_pending(),
        held: b.fx.held_positions(),
        field_pending: b.fx.field_pending(),
        equip_pending: b.fx.equip_pending(),
        time: b.fx.elapsed(now),
        chain: chain_view(b, now),
        ..Default::default()
    };
    if let Some((CueKind::Field(f), ms)) = b.fx.current_ms(now) {
        match f.card {
            Some(_) => v.wave = Some((f.player, clash::cast::wave(ms))),
            None => v.field_fade = Some((f.player, 1.0 - (ms / 300.0).min(1.0))),
        }
    }
    match b.fx.current(now) {
        Some((CueKind::Attack { from, to }, _)) => v.arrow = Some((*from, *to)),
        Some((CueKind::Clash(_) | CueKind::Wreck(_) | CueKind::Summon(_) | CueKind::Cast(_) | CueKind::Stamp(_) | CueKind::Field(_), _)) => v.clash = clash_view(b, now),
        Some((CueKind::Showcase { glow, .. }, _)) => v.glow = *glow,
        Some((CueKind::Ticks(ticks), t)) => v.pops = ticks.iter().map(|tk| (tk.at, t)).collect(),
        Some((CueKind::ToGrave(g), t)) if g.token => v.vanish = Some((*g, t)),
        Some((CueKind::EquipFly { from, to }, t)) => v.equip_fly = Some((*from, *to, t)),
        _ => {}
    }
    v
}

/// The badges on field cards (see `docs/design/ui-themes/counters.js`):
/// each number as the duel has it, or (its tick still waiting) as it was,
/// or rolling over while its tick plays; and the chip over a card whose
/// number is changing.
pub(crate) fn badges(b: &Battle, now: Instant) -> Vec<CardBadges> {
    let mut out = Vec::new();
    let d = &b.duel;
    for (r, _, m) in b.field_marks().into_iter().chain(ticking_only(b, now)) {
        let defense = d.field_card(r).is_some_and(|f| !f.position.is_attack());
        let mut chip = None;
        let mut shown = |badge: Badge, now_val: Option<(u32, Option<u32>)>| -> Option<Shown> {
            match b.fx.tick_of(r, badge, now) {
                Some((tk, None)) => (tk.from > 0).then_some(Shown { n: tk.from, max: tk.max, from: None, roll: 1.0 }),
                Some((tk, Some(t))) => {
                    let kind = match badge {
                        Badge::Counter if tk.spell => ChipKind::SpellCounter,
                        Badge::Counter => ChipKind::Counter,
                        Badge::Timer | Badge::Doom => ChipKind::Turn,
                    };
                    // One chip a card: the timer's, else the doom's.
                    if chip.is_none() || badge == Badge::Timer {
                        chip = Some((tk.to as i32 - tk.from as i32, kind, t));
                    }
                    (tk.to > 0 || t < 0.2).then_some(Shown { n: if t < 0.2 && tk.to == 0 { tk.from } else { tk.to }, max: tk.max, from: Some(tk.from), roll: t })
                }
                None => now_val.map(|(n, max)| Shown { n, max, from: None, roll: 1.0 }),
            }
        };
        // While the last action's effects play, badges it brought stay
        // hidden until they're done (the card lands, then its timer shows).
        let was = b.fx.busy().then(|| b.marks_before.iter().find(|(br, bc, _)| *br == r && Some(*bc) == d.card_at(r)).map(|x| x.2).unwrap_or_default());
        let m = match was {
            Some(w) => duel_core::Marks {
                timer: m.timer.filter(|_| w.timer.is_some()),
                doom: m.doom.filter(|_| w.doom.is_some()),
                spell: m.spell.filter(|_| w.spell.is_some()),
                other: m.other.filter(|_| w.other.is_some()),
            },
            None => m,
        };
        let timer = shown(Badge::Timer, m.timer.map(|t| (t.left, Some(t.of))));
        let doom = shown(Badge::Doom, m.doom.map(|t| (t.left, Some(t.of))));
        let spell = m.spell.is_some() || (m.other.is_none() && b.fx.tick_of(r, Badge::Counter, now).is_some_and(|(tk, _)| tk.spell));
        let counter = shown(Badge::Counter, m.spell.map(|(n, max)| (n, max)).or(m.other.map(|n| (n, None))));
        if timer.is_some() || doom.is_some() || counter.is_some() || chip.is_some() {
            out.push(CardBadges { r, defense, timer, doom, counter, spell, chip });
        }
    }
    out
}

/// Cards with a tick queued or playing whose marks are gone now (their
/// last counters removed): kept so the old number and the chip still show.
fn ticking_only(b: &Battle, now: Instant) -> Vec<crate::fx::FieldMarks> {
    let marked: Vec<_> = b.field_marks().into_iter().map(|(r, ..)| r).collect();
    let mut out: Vec<crate::fx::FieldMarks> = Vec::new();
    for (r, card) in b.fx.ticking_cards(now) {
        if !marked.contains(&r) && b.duel.card_at(r) == Some(card) && !out.iter().any(|(o, ..)| *o == r) {
            out.push((r, card, duel_core::Marks::default()));
        }
    }
    out
}

/// The face a sigil or curse is shown with (it has no card picture).
pub(crate) fn show_face(b: &Battle, card: duel_core::CardId) -> Option<ShowFace> {
    let s = b.sigil_badge(card)?;
    Some(ShowFace {
        name: s.name.clone(),
        curse: s.curse,
        owner: b.sigil_owner(s),
        theirs: s.owner != HUMAN,
        text: s.text.clone(),
        icon: (!s.curse).then(|| s.icon.clone()),
    })
}
