//! What the duel's in-frame HUD and effects show now.

use duel_core::plat::time::Instant;

use crate::battle::Battle;
use crate::fx::{Badge, CueKind, LinkView};
use crate::scene::clash::{self, summon::SummonView};
use crate::scene::clash::alter::{Snap, Standing, Wiring};
use crate::scene::clash::{ClashView, Playing, lights};
use crate::scene::hud::{CardBadges, ChipKind, Hud, HudEffect, PlayerHud, ShowFace, Shown, StatPlate};
use crate::scene::{FxView, HUMAN};
use crate::theme;
use duel_core::{CardRef, Location};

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
        glow: match b.fx.current_ms(now) {
            Some((CueKind::Life(l), ms)) if l.changes().any(|c| c.player == p) => Some((if l.burn { 0xff9a3b } else { 0x8dff3b }, clash::life::glow(l, p, ms))),
            _ => None,
        },
        counters: d.uses_spirit_counters(p).then(|| (d.spirit_counters(p), d.spirit_counter_max(p))),
        coins: {
            let promised = d.coins_if_won(p).iter().map(|c| c.1).sum();
            (promised > 0 || d.ranks(p).iter().any(|(id, _)| id == "treasury")).then(|| (d.coins(p), promised))
        },
    });
    let center = b.result_text().unwrap_or_else(|| {
        let mut s = format!(
            "Turn {} \u{B7} {}",
            d.turn,
            if d.turn_player == HUMAN { "Your turn" } else { "Opponent's turn" }
        );
        // Final Countdown: the furthest on, and whose it is.
        if let Some((p, n, of)) = d.countdowns().into_iter().min_by_key(|&(_, n, of)| of - n) {
            s += &format!(" \u{B7} {} countdown {n}/{of}", if p == HUMAN { "Your" } else { "Their" });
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
        CueKind::Life(l) => b.fx.current_ms(now).map(|(_, ms)| HudEffect::Life(l.clone(), ms)),
        CueKind::Clash(_) | CueKind::Stamp(_) | CueKind::Equip(_) | CueKind::Stats(_) | CueKind::Imprint(_) => clash_view(b, now).map(|c| HudEffect::Clash(Box::new(c))),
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
            badges(b, now).into_iter().filter(|c| !pending.contains(&c.r) && !away(c.r)).collect()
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

/// The monsters' ATK/DEF plates: as they were until a change to them (or
/// their turn) plays, and counting while it does.
fn stat_plates(b: &Battle, now: Instant) -> Vec<StatPlate> {
    let held = b.fx.held_positions();
    let mut plates = b.monster_stats();
    for p in &mut plates {
        if let Some([atk, def]) = b.duel.card_at(p.r).and_then(|c| b.fx.shown_stats(p.r, c, now)) {
            (p.atk, p.def) = (atk, def);
        }
        if let Some(&(_, defense, _)) = held.iter().find(|h| h.0 == p.r) {
            p.defense = defense;
        }
    }
    plates
}

/// The equip badges, the strings on borrowed monsters, and (nothing
/// playing) the wiring of what's pointed at.
fn standing(b: &Battle, clash: Option<&ClashView>, now: Instant) -> Standing {
    let d = &b.duel;
    let (mut ghosts, waiting, coming, leaving) = (b.fx.ghosts(), b.fx.equips_pending(), b.fx.summon_pending(), b.fx.leaving(now));
    // Being destroyed, but not broken yet.
    ghosts.extend(leaving.iter().filter(|l| l.1 < 0.0).map(|l| l.0));
    let drawn = |r| clash.is_some_and(|c| c.draws(r) && !c.under_badges());
    let low = |r| d.marks(r).doom.is_some();
    let mut out = Standing::default();
    // (The count going on draws its own.)
    if !matches!(clash, Some(ClashView { playing: Playing::Count(_), .. })) {
        out.count = d.grave_count().map(|(n, of, _)| (b.fx.count_shown().unwrap_or(n), of));
    }
    for r in (0..2).flat_map(|p| (0..duel_core::state::MONSTER_ZONES).map(move |z| CardRef::monster(p, z))) {
        // One that left waits to be seen leaving, with what it wore.
        let gone = ghosts.iter().find(|g| g.at == r);
        let Some(card) = gone.map(|g| g.card).or_else(|| d.card_at(r).filter(|_| !coming.contains(&r))) else { continue };
        let was = b.worn_before.iter().find(|w| w.0 == r && w.1 == card).map_or(&[][..], |w| &w.2);
        let mut equips: Vec<crate::fx::Worn> = if gone.is_some() { Vec::new() } else { d.equips_of(r).into_iter().map(|(id, at)| (at, id)).filter(|e| !waiting.contains(&e.0)).collect() };
        equips.extend(was.iter().filter(|w| (gone.is_some() || ghosts.iter().any(|g| g.at == w.0 && g.card == w.1)) && !equips.contains(w)).copied().collect::<Vec<_>>());
        if gone.is_none()
            && let Some(&(g, ms)) = leaving.iter().find(|(g, ms)| (0.0..360.0).contains(ms) && was.contains(&(g.at, g.card)) && !equips.contains(&(g.at, g.card)))
        {
            out.snap = Some(Snap { from: g.at, to: r, ms });
        }
        if drawn(r) {
            continue;
        }
        if !equips.is_empty() {
            equips.sort_by_key(|e| (e.0.player, e.0.idx));
            out.badges.push(clash::alter::Badge { at: r, low: low(r), equips });
        }
        if gone.is_none() && let Some(f) = d.field_card(r).filter(|f| f.owner.is_some_and(|o| o != r.player)) {
            out.borrowed.push((r, !f.position.is_attack()));
        }
    }
    if !b.fx.busy() && let Some(h) = b.hover {
        let equips = |r| d.equips_of(r).into_iter().map(|(_, at)| at).collect::<Vec<_>>();
        let (at, equips) = match h.loc {
            Location::Monster => (h, equips(h)),
            // An Equip Card: only it.
            _ => match (0..2).flat_map(|p| (0..duel_core::state::MONSTER_ZONES).map(move |z| CardRef::monster(p, z))).find(|&m| equips(m).contains(&h)) {
                Some(m) => (m, vec![h]),
                None => return out,
            },
        };
        if let Some(f) = d.field_card(at).filter(|_| !equips.is_empty()) {
            let total = if equips.len() > 1 { gives(d, at, &equips) } else { String::new() };
            out.wiring = Some(Wiring {
                at,
                defense: !f.position.is_attack(),
                low: low(at),
                equips: equips.iter().map(|&e| (e, gives(d, at, &[e]))).collect(),
                total,
            });
        }
    }
    out
}

/// What `equips` do to the monster at `r`, in short: what its ATK and DEF
/// would lose without them, or that it can't attack.
fn gives(d: &duel_core::Duel, r: CardRef, equips: &[CardRef]) -> String {
    let mut without = d.clone();
    for e in equips {
        if let Some(f) = &mut without.players[e.player].spell_traps[e.idx] {
            f.equipped_to = None;
        }
    }
    let (atk, def) = (d.atk(r) - without.atk(r), d.def(r) - without.def(r));
    let num = |n: i32| if n < 0 { format!("\u{2212}{}", -n) } else { format!("+{n}") };
    match (atk, def) {
        (0, 0) if d.attack_barred_by_equip(r) && !without.attack_barred_by_equip(r) => "NO ATTACK".into(),
        (0, 0) => String::new(),
        (a, 0) => num(a),
        (0, x) => format!("DEF {}", num(x)),
        (a, x) => format!("{} / {}", num(a), num(x)),
    }
}

/// The battle or Summon playing now, with each fighter's lights by its
/// attribute.
fn clash_view(b: &Battle, now: Instant) -> Option<ClashView> {
    let mut view = playing(b, now)?;
    let on_field = (0..2).flat_map(|p| b.duel.players[p].monsters.iter().enumerate().filter_map(move |(z, m)| Some((CardRef::monster(p, z), m.as_ref()?))));
    view.tokens = on_field.filter_map(|(r, m)| Some((r, m.card, m.token_from?))).collect();
    // Those still to go in what plays next.
    view.tokens.extend(b.fx.ghosts().iter().filter_map(|g| Some((g.at, g.card, g.token_from?))));
    Some(view)
}

fn playing(b: &Battle, now: Instant) -> Option<ClashView> {
    let of = |card| lights(b.duel.card(card).and_then(|c| c.attribute.as_deref()));
    let (kind, ms) = b.fx.current_ms(now)?;
    match kind {
        CueKind::Clash(c) => Some(ClashView { playing: Playing::Clash(c.clone()), ms, lights: [of(c.card), of(c.target.map_or(c.card, |t| t.1))], tokens: Vec::new() }),
        CueKind::Wreck(w) => Some(ClashView { playing: Playing::Wreck(*w), ms, lights: [of(w.ghost.card); 2], tokens: Vec::new() }),
        CueKind::Ruin(r) => Some(ClashView { playing: Playing::Ruin(r.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Summon(s) => {
            let level = |card| b.duel.card(card).map_or(1, |c| c.level.max(1));
            let first = s.cards.first()?.card;
            let view = SummonView { summon: s.clone(), level: level(first), used: s.used.iter().map(|w| level(w.ghost.card)).collect() };
            Some(ClashView { playing: Playing::Summon(view), ms, lights: [of(first); 2], tokens: Vec::new() })
        }
        CueKind::CutIn(card) => {
            let c = b.duel.card(*card)?;
            let view = clash::ace::CutIn { card: *card, name: c.name.clone(), level: c.level, atk: c.atk, def: c.def };
            Some(ClashView { playing: Playing::CutIn(view), ms, lights: [of(*card); 2], tokens: Vec::new() })
        }
        CueKind::Cast(c) => Some(ClashView { playing: Playing::Cast(c.clone()), ms, lights: [of(c.card); 2], tokens: Vec::new() }),
        CueKind::Field(f) => Some(ClashView { playing: Playing::Field(*f), ms, lights: [of(f.card.unwrap_or(0)); 2], tokens: Vec::new() }),
        CueKind::Stamp(s) => Some(ClashView { playing: Playing::Stamp(s.clone()), ms, lights: [of(s.card); 2], tokens: Vec::new() }),
        CueKind::Guard(g) => Some(ClashView { playing: Playing::Guard(g.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Equip(e) => Some(ClashView { playing: Playing::Equip(e.clone()), ms, lights: [of(e.card); 2], tokens: Vec::new() }),
        CueKind::Stats(c) => Some(ClashView { playing: Playing::Stats(c.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Turn(t) => Some(ClashView { playing: Playing::Turn(t.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Control(c) => Some(ClashView { playing: Playing::Control(*c), ms, lights: [of(c.from.card); 2], tokens: Vec::new() }),
        CueKind::Travel(t) => Some(ClashView { playing: Playing::Travel(t.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Sigil(s) => Some(ClashView { playing: Playing::Sigil(s.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Imprint(i) => Some(ClashView { playing: Playing::Imprint(i.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Fetch(f) => Some(ClashView { playing: Playing::Fetch(f.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Eye(e) => Some(ClashView { playing: Playing::Eye(e.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Count(c) => Some(ClashView { playing: Playing::Count(c.clone()), ms, lights: [of(0); 2], tokens: Vec::new() }),
        CueKind::Shuffle(who) => Some(ClashView { playing: Playing::Shuffle(*who), ms, lights: [of(0); 2], tokens: Vec::new() }),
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
        time: b.fx.elapsed(now),
        chain: chain_view(b, now),
        shutting: b.fx.shutting(),
        rattle: b.fx.rattling(now),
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
        Some((CueKind::Clash(_) | CueKind::Wreck(_) | CueKind::Ruin(_) | CueKind::Summon(_) | CueKind::CutIn(_) | CueKind::Cast(_) | CueKind::Stamp(_) | CueKind::Guard(_) | CueKind::Field(_) | CueKind::Equip(_) | CueKind::Stats(_) | CueKind::Turn(_) | CueKind::Control(_) | CueKind::Travel(_) | CueKind::Shuffle(_) | CueKind::Sigil(_) | CueKind::Imprint(_) | CueKind::Fetch(_) | CueKind::Eye(_) | CueKind::Count(_), _)) => v.clash = clash_view(b, now),
        Some((CueKind::Life(l), _)) => v.life = b.fx.current_ms(now).map(|(_, ms)| (l.clone(), ms)),
        Some((CueKind::Showcase { glow, .. }, _)) => v.glow = *glow,
        Some((CueKind::Ticks(ticks), t)) => v.pops = ticks.iter().map(|tk| (tk.at, t)).collect(),
        _ => {}
    }
    v.standing = standing(b, v.clash.as_ref(), now);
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
        word: b.called().upper,
        owner: b.sigil_owner(s),
        theirs: s.owner != HUMAN,
        text: s.text.clone(),
        icon: (!s.curse).then(|| s.icon.clone()),
    })
}
