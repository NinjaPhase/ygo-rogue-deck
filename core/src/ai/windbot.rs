//! WindBot's `DefaultExecutor`: the generic Main and Battle Phase play of
//! IceYGO/windbot, as `GameAI` drives it. Summon or Set, reposition, Set
//! Spells/Traps, and attack. Activations are left to the rule list.

use crate::action::{Action, AttackTarget};
use crate::card::{CardKind, Subtype};
use crate::engine::PromptKind;
use crate::phase::Phase;
use crate::state::{CardRef, Position};
use crate::CardId;

use super::scores::Ctx;

pub type Choice = Option<(Action, String)>;

/// `DefaultMonsterSummon`: Level 4 or lower, or enough of our monsters
/// weaker than it to tribute (and no face-up copy of it already).
pub fn monster_summon_ok(cx: &Ctx, id: CardId) -> bool {
    let Some(c) = cx.duel.card(id) else { return false };
    if c.level <= 4 {
        return true;
    }
    let unique = !cx.monsters(cx.me).iter().any(|&r| cx.face_up(r) && cx.duel.card_at(r) == Some(id));
    if !unique {
        return false;
    }
    let needed = (c.level as i32 - 4 + 1) / 2;
    let weaker = cx.monsters(cx.me).iter().filter(|&&r| cx.power(r) < c.atk).count() as i32;
    weaker >= needed
}

/// A monster whose effect works only when it is attacked face-down (Blast
/// Sphere, Kiseitai, Marshmallon): always Set, never flipped face-up by us.
/// Not WindBot's.
pub fn ambush(cx: &Ctx, id: CardId) -> bool {
    let _ = (cx, id);
    false
}

/// `OnSelectMonsterSummonOrSet`: Set a Level 4 or lower monster when we
/// have no face-up monster and every opponent monster beats it. A 0 ATK
/// monster is Set too (WindBot puts it in face-up Defense, which a Normal
/// Summon here can't).
///
/// Not WindBot's: it is also Set when one of their face-up Attack Position
/// monsters would run it over, and we can't destroy that monster in battle
/// ourselves, unless an equip in our hand or a Field Spell on the field
/// lifts it past them. An [`ambush`] monster is always Set.
pub fn prefers_set(cx: &Ctx, id: CardId) -> bool {
    let Some(c) = cx.duel.card(id) else { return false };
    if ambush(cx, id) {
        return true;
    }
    if c.level > 4 {
        return false;
    }
    if c.atk == 0 {
        return true;
    }
    let atk = c.atk + boost_available(cx, c);
    if !cx.monsters(cx.me).iter().any(|&r| cx.face_up(r)) && cx.all_enemy_better_than(atk, true) {
        return true;
    }
    let ours = cx.best_power(cx.me, true);
    cx.monsters(cx.op)
        .into_iter()
        .any(|r| cx.face_up(r) && cx.is_attack(r) && cx.duel.atk(r) > atk && cx.duel.atk(r) >= ours)
}

/// The most ATK `c` could gain once summoned: the best helpful equip in
/// our hand, plus Field Spells on the field (not yet in its printed ATK).
fn boost_available(cx: &Ctx, c: &crate::card::CardData) -> i32 {
    use crate::effects::Continuous;
    let race_ok = |races: &[String]| races.iter().any(|r| c.race.as_deref().is_some_and(|cr| cr.eq_ignore_ascii_case(r)));
    let equip = cx.duel.players[cx.me]
        .hand
        .iter()
        .filter_map(|&id| cx.duel.card(id))
        .filter(|d| d.effects.iter().any(|e| e.is_equip()))
        .map(|_| 300)
        .max()
        .unwrap_or(0);
    let active: i32 = [cx.me, cx.op]
        .into_iter()
        .filter_map(|p| cx.duel.players[p].field_zone.as_ref())
        .filter(|f| f.position.is_face_up())
        .filter_map(|f| cx.duel.card(f.card))
        .flat_map(|d| d.effects.iter().flat_map(|e| e.continuous.iter()))
        .map(|k| match k {
            Continuous::Boost { races, atk, .. } if race_ok(races) => *atk,
            _ => 0,
        })
        .sum();
    equip + active
}

/// The Normal Summon (or Set) of the card at `hand_idx`, tributing the
/// monsters that cost least by `cost` (lowest first).
pub fn summon_action(legal: &[Action], hand_idx: usize, set: bool, cost: &dyn Fn(usize) -> i32) -> Option<Action> {
    legal
        .iter()
        .filter(|a| match a {
            Action::NormalSummon { hand_idx: h, .. } => !set && *h == hand_idx,
            Action::SetMonster { hand_idx: h, .. } => set && *h == hand_idx,
            _ => false,
        })
        .min_by_key(|a| match a {
            Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. } => {
                tributes.iter().map(|&z| cost(z)).sum::<i32>()
            }
            _ => 0,
        })
        .cloned()
}

/// Whether the action Sets the monster.
pub fn sets(a: &Action) -> bool {
    matches!(a, Action::SetMonster { .. })
}

/// Hand indexes with a legal Normal Summon or Set.
pub fn summonable(legal: &[Action]) -> Vec<usize> {
    let mut out: Vec<usize> = legal
        .iter()
        .filter_map(|a| match a {
            Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } => Some(*hand_idx),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Summon (or Set, per `prefers_set`) the card at `hand_idx`.
pub fn summon_or_set_card(cx: &Ctx, legal: &[Action], hand_idx: usize, set: bool, why: String) -> Choice {
    let cost = |z: usize| cx.monster_value(crate::action::tribute_ref(cx.me, z));
    let a = if set {
        summon_action(legal, hand_idx, true, &cost).or_else(|| summon_action(legal, hand_idx, false, &cost))
    } else {
        summon_action(legal, hand_idx, false, &cost).or_else(|| summon_action(legal, hand_idx, true, &cost))
    }?;
    let verb = if sets(&a) { "set" } else { "summon" };
    Some((a, format!("{verb}: {why}")))
}

/// A Normal Summon or Set an effect allows (Ultimate Offering): what the
/// deck would summon in its Main Phase, else the cheapest way to summon
/// any monster (the effect makes the player summon, so one must).
pub fn effect_summon(cx: &Ctx, legal: &[Action]) -> Choice {
    summon_or_set(cx, legal).or_else(|| {
        let cost = |a: &Action| match a {
            Action::NormalSummon { hand_idx, tributes } | Action::SetMonster { hand_idx, tributes } => {
                let hand = &cx.duel.players[cx.me].hand;
                let power = hand.get(*hand_idx).and_then(|&id| cx.duel.card(id)).map_or(0, |c| c.atk);
                (tributes.iter().map(|&z| cx.monster_value(crate::action::tribute_ref(cx.me, z))).sum::<i32>(), -power)
            }
            _ => (0, 0),
        };
        legal
            .iter()
            .filter(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. }))
            .min_by_key(|a| cost(a))
            .map(|a| (a.clone(), "summon: the effect makes us summon one".into()))
    })
}

/// Generic decks: the strongest monster `DefaultMonsterSummon` allows.
fn summon_or_set(cx: &Ctx, legal: &[Action]) -> Choice {
    let hand = &cx.duel.players[cx.me].hand;
    let mut cands: Vec<(usize, CardId)> =
        summonable(legal).into_iter().filter_map(|i| hand.get(i).map(|&id| (i, id))).collect();
    cands.sort_by_key(|&(i, id)| (-cx.duel.card(id).map_or(0, |c| c.atk), i));
    let (i, id) =
        cands.into_iter().find(|&(_, id)| monster_summon_ok(cx, id))?;
    let set = prefers_set(cx, id);
    let name = cx.duel.card(id).map_or(String::new(), |c| c.name.clone());
    let why = if ambush(cx, id) {
        format!("{name} works face-down")
    } else if set {
        format!("{name} can't beat their monsters")
    } else {
        format!("{name}, the strongest we can summon")
    };
    summon_or_set_card(cx, legal, i, set, why)
}

/// `DefaultMonsterRepos`, for each monster that can change position (a
/// face-down one by Flip Summon, unless it's an [`ambush`] monster).
pub fn reposition(cx: &Ctx, legal: &[Action]) -> Choice {
    for a in legal {
        let zone = match a {
            Action::ChangePosition { zone } | Action::FlipSummon { zone } => *zone,
            _ => continue,
        };
        let r = CardRef::monster(cx.me, zone);
        let Some(pos) = cx.position(r) else { continue };
        if pos == Position::FaceDownDefense && cx.duel.card_at(r).is_some_and(|id| ambush(cx, id)) {
            continue;
        }
        let (atk, def) = (cx.duel.atk(r), cx.duel.def(r));
        if atk == 0 {
            match pos {
                Position::FaceUpAttack => return Some((a.clone(), "0 ATK: to Defense Position".into())),
                Position::FaceUpDefense => continue,
                Position::FaceDownDefense => {}
            }
        }
        let enemy_better = cx.all_enemy_better(false);
        if pos.is_attack() && enemy_better {
            return Some((a.clone(), format!("every opponent monster beats our best ({atk} ATK): to Defense")));
        }
        if !pos.is_attack()
            && !enemy_better
            && (atk > def || (cx.duel.phase == Phase::Main1 && atk >= cx.best_power(cx.op, false)))
        {
            return Some((a.clone(), format!("{atk} ATK can fight: to Attack Position")));
        }
    }
    None
}

/// `DefaultSpellSet`: Set Traps and Quick-Play Spells while fewer than 4
/// Spell/Trap Zones are used.
pub fn spell_set(cx: &Ctx, legal: &[Action]) -> Choice {
    if cx.spell_count_without_field(cx.me) >= 4 {
        return None;
    }
    let hand = &cx.duel.players[cx.me].hand;
    legal.iter().find_map(|a| {
        let Action::SetSpellTrap { hand_idx } = a else { return None };
        let c = hand.get(*hand_idx).and_then(|&id| cx.duel.card(id))?;
        (c.kind == CardKind::Trap || c.subtypes.contains(&Subtype::QuickPlay))
            .then(|| (a.clone(), format!("set {}", c.name)))
    })
}

/// `OnSelectAttackTarget` for `attacker`, against `defenders` (strongest
/// first): the first one it beats; equal power only for the last attacker
/// into an Attack Position monster; else a direct attack if it can.
fn attack_target(cx: &Ctx, legal: &[Action], attacker: usize, last: bool, defenders: &[CardRef]) -> Choice {
    let atk = cx.duel.atk(CardRef::monster(cx.me, attacker));
    for &d in defenders {
        let p = cx.power(d);
        let a = Action::Attack { attacker, target: AttackTarget::Monster(d.idx) };
        if !legal.contains(&a) {
            continue;
        }
        if atk > p || (atk >= p && last && cx.is_attack(d)) {
            let what = if cx.known(d).is_some() { p.to_string() } else { format!("face-down ({p})") };
            return Some((a, format!("{atk} ATK beats {what}")));
        }
    }
    let direct = Action::Attack { attacker, target: AttackTarget::Direct };
    legal.contains(&direct).then(|| (direct, format!("direct attack for {atk}")))
}

/// `OnSelectBattleCmd`: strongest attackers first; with no defenders, the
/// weakest attacks directly first.
pub fn attack(cx: &Ctx, legal: &[Action]) -> Choice {
    let mut attackers: Vec<usize> = legal
        .iter()
        .filter_map(|a| if let Action::Attack { attacker, .. } = a { Some(*attacker) } else { None })
        .collect();
    attackers.sort_unstable();
    attackers.dedup();
    if attackers.is_empty() {
        return None;
    }
    attackers.sort_by_key(|&z| std::cmp::Reverse(cx.duel.atk(CardRef::monster(cx.me, z))));
    let mut defenders = cx.monsters(cx.op);
    defenders.sort_by_key(|&r| std::cmp::Reverse(cx.power(r)));
    if defenders.is_empty() {
        let z = *attackers.last()?;
        let a = Action::Attack { attacker: z, target: AttackTarget::Direct };
        if legal.contains(&a) {
            return Some((a, "no defenders: weakest attacks directly first".into()));
        }
    }
    let n = attackers.len();
    attackers.iter().enumerate().find_map(|(k, &z)| attack_target(cx, legal, z, k + 1 == n, &defenders))
}

/// `OnSelectBattleReplay`: attack again only if the attacker still wins.
fn replay(cx: &Ctx, legal: &[Action], attacker: usize) -> Choice {
    let mut defenders = cx.monsters(cx.op);
    defenders.sort_by_key(|&r| std::cmp::Reverse(cx.power(r)));
    attack_target(cx, legal, attacker, false, &defenders)
        .or_else(|| legal.contains(&Action::Pass).then(|| (Action::Pass, "replay: no attack worth making".into())))
}

/// The Main/Battle Phase decisions WindBot's `GameAI` makes for every
/// deck. `summon` picks what to Normal Summon or Set (decks override it).
pub fn main(cx: &Ctx, legal: &[Action], summon: &dyn Fn(&Ctx, &[Action]) -> Choice) -> Choice {
    match cx.duel.prompt().kind {
        PromptKind::Replay { attacker } => replay(cx, legal, attacker),
        PromptKind::Idle if cx.duel.phase == Phase::Battle => attack(cx, legal),
        PromptKind::Idle => summon(cx, legal).or_else(|| reposition(cx, legal)).or_else(|| spell_set(cx, legal)),
        _ => None,
    }
}

pub fn decide(cx: &Ctx, legal: &[Action]) -> Choice {
    main(cx, legal, &summon_or_set)
}
