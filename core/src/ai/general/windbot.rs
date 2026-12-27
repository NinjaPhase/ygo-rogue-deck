//! WindBot's `DefaultExecutor`: the generic Main and Battle Phase play of
//! IceYGO/windbot, as `GameAI` drives it. Summon or Set, reposition, Set
//! Spells/Traps, and attack. Activations are left to the rule list.

use crate::action::{Action, AttackTarget};
use crate::card::{CardKind, Subtype};
use crate::effects::Trigger;
use crate::engine::PromptKind;
use crate::phase::Phase;
use crate::state::{CardRef, Location, Position};
use crate::CardId;

use super::super::behaviour::aim::Choice;
use super::super::view::View;

/// `DefaultMonsterSummon`: Level 4 or lower, or enough of our monsters
/// weaker than it to tribute (and no face-up copy of it already).
///
/// Not WindBot's: the monsters weaker than it are the ones Tributed
/// ([`worth_tributing`]), not just there.
pub fn monster_summon_ok(v: &View, legal: &[Action], i: usize, id: CardId) -> bool {
    if v.card(id).is_none() {
        return false;
    }
    if v.no_tributes(i) {
        return true;
    }
    let unique = !v.monsters(v.me).iter().any(|&r| v.face_up(r) && v.id_at(r) == Some(id));
    if !unique {
        return false;
    }
    legal.iter().any(|a| summons(a) == Some(i) && worth_tributing(v, a))
}

/// The hand index of the card a Normal Summon or Set plays.
fn summons(a: &Action) -> Option<usize> {
    match a {
        Action::NormalSummon { hand_idx, .. } | Action::SetMonster { hand_idx, .. } => Some(*hand_idx),
        _ => None,
    }
}

/// What Tributing `z` (`action::tribute_ref`) costs: little from the GY.
fn tribute_cost(v: &View, z: usize) -> i32 {
    let r = crate::action::tribute_ref(v.me, z);
    let n = v.monster_value(r);
    if r.loc == Location::Grave { n / 4 } else { n }
}

/// Every Tribute of a Normal Summon or Set is weaker than the monster it is
/// for. Theirs (Soul Exchange) and one that goes back to them this turn
/// (Change of Heart) cost us nothing.
fn worth_tributing(v: &View, a: &Action) -> bool {
    let (Action::NormalSummon { hand_idx, tributes } | Action::SetMonster { hand_idx, tributes }) = a else { return true };
    let Some(&id) = v.hand().get(*hand_idx) else { return true };
    let atk = v.played(id).0;
    tributes.iter().map(|&z| crate::action::tribute_ref(v.me, z)).all(|r| {
        r.loc != Location::Monster || r.player != v.me || v.borrowed(r) || v.atk(r).max(v.power(r)) < atk
    })
}

/// A monster whose effect works only when it is attacked face-down (Blast
/// Sphere, Kiseitai): always Set, never flipped face-up by us. Not WindBot's.
pub fn ambush(v: &View, id: CardId) -> bool {
    has_trigger(v, id, Trigger::AttackedFaceDown)
}

/// A FLIP monster (Man-Eater Bug): always Set, and flipped face-up by us only
/// when its effect is worth it. Not WindBot's.
pub fn flips(v: &View, id: CardId) -> bool {
    has_trigger(v, id, Trigger::Flip)
}

fn has_trigger(v: &View, id: CardId, t: Trigger) -> bool {
    v.card(id).is_some_and(|c| c.effects.iter().any(|e| e.trigger == t))
}

/// Whether a monster with these stats should start in Attack Position: it
/// beats one of their monsters (with `boost` more ATK), or they have none and
/// it attacks better than it defends, or its attack wins the Duel this turn.
/// Not WindBot's.
pub fn starts_in_attack(v: &View, (atk, def): (i32, i32), boost: i32) -> bool {
    let theirs = v.monsters(v.op);
    if theirs.is_empty() && atk > def || theirs.iter().any(|&r| v.beats(atk + boost, r)) {
        return true;
    }
    atk > 0 && v.opens_lethal(&[], &[atk])
}

/// `OnSelectMonsterSummonOrSet`, but not WindBot's choice: a monster is Set
/// unless it [`starts_in_attack`], with what an equip in our hand or a Field
/// Spell on the field would add. [`flips`] and [`ambush`] monsters are always
/// Set, and one with 0 ATK. An Effect Monster worth a Tribute (Jinzo) is
/// always summoned: face-down its effect does nothing.
pub fn prefers_set(v: &View, id: CardId) -> bool {
    let Some(c) = v.card(id) else { return false };
    if ambush(v, id) || flips(v, id) {
        return true;
    }
    if c.level > 4 && c.subtypes.contains(&Subtype::Effect) {
        return false;
    }
    let stats = v.played(id);
    stats.0 == 0 || !starts_in_attack(v, stats, boost_available(v, c))
}

/// The most ATK `c` could gain once summoned: the best equip in our hand
/// that fits it, plus Field Spells on the field (not yet in its printed ATK; with
/// sigils in the duel [`View::played`] has counted them).
fn boost_available(v: &View, c: &crate::card::CardData) -> i32 {
    use crate::effects::Continuous;
    let race_ok = |races: &[String]| races.iter().any(|r| c.race.as_deref().is_some_and(|cr| cr.eq_ignore_ascii_case(r)));
    let equip = v.equip_gain(c.id);
    if v.has_sigils() {
        return equip;
    }
    let active: i32 = v
        .field_spells()
        .into_iter()
        .flat_map(|d| d.effects.iter().flat_map(|e| e.continuous.iter()))
        .map(|k| match k {
            Continuous::Boost { races, atk, .. } if race_ok(races) => *atk,
            _ => 0,
        })
        .sum();
    equip + active
}

/// The Normal Summon (or Set) of the card at `hand_idx`, tributing the
/// monsters that cost least by `cost` (lowest first), none of them stronger
/// than it ([`worth_tributing`]).
pub fn summon_action(v: &View, legal: &[Action], hand_idx: usize, set: bool, cost: &dyn Fn(usize) -> i32) -> Option<Action> {
    legal
        .iter()
        .filter(|a| match a {
            Action::NormalSummon { hand_idx: h, .. } => !set && *h == hand_idx,
            Action::SetMonster { hand_idx: h, .. } => set && *h == hand_idx,
            _ => false,
        })
        .filter(|a| worth_tributing(v, a))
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
pub fn summon_or_set_card(v: &View, legal: &[Action], hand_idx: usize, set: bool, why: String) -> Choice {
    let cost = |z: usize| tribute_cost(v, z);
    let a = if set {
        summon_action(v, legal, hand_idx, true, &cost).or_else(|| summon_action(v, legal, hand_idx, false, &cost))
    } else {
        summon_action(v, legal, hand_idx, false, &cost).or_else(|| summon_action(v, legal, hand_idx, true, &cost))
    }?;
    let verb = if sets(&a) { "set" } else { "summon" };
    Some((a, format!("{verb}: {why}")))
}

/// A Normal Summon or Set an effect allows (Ultimate Offering): what the
/// deck would summon in its Main Phase, else the cheapest way to summon
/// any monster (the effect makes the player summon, so one must).
pub fn effect_summon(v: &View, legal: &[Action]) -> Choice {
    summon_or_set(v, legal).or_else(|| {
        let cost = |a: &Action| match a {
            Action::NormalSummon { hand_idx, tributes } | Action::SetMonster { hand_idx, tributes } => {
                let hand = v.hand();
                let power = hand.get(*hand_idx).map_or(0, |&id| v.played(id).0);
                (tributes.iter().map(|&z| tribute_cost(v, z)).sum::<i32>(), -power)
            }
            _ => (0, 0),
        };
        legal
            .iter()
            .filter(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. }))
            .min_by_key(|a| (!worth_tributing(v, a), cost(a)))
            .map(|a| (a.clone(), "summon: the effect makes us summon one".into()))
    })
}

/// Generic decks: the strongest monster `DefaultMonsterSummon` allows.
fn summon_or_set(v: &View, legal: &[Action]) -> Choice {
    let hand = v.hand();
    let mut cands: Vec<(usize, CardId)> =
        summonable(legal).into_iter().filter_map(|i| hand.get(i).map(|&id| (i, id))).collect();
    cands.sort_by_key(|&(i, id)| (-v.played(id).0, i));
    let (i, id) =
        cands.into_iter().find(|&(i, id)| monster_summon_ok(v, legal, i, id))?;
    let set = prefers_set(v, id);
    let name = v.card(id).map_or(String::new(), |c| c.name.clone());
    let why = if ambush(v, id) || flips(v, id) {
        format!("{name} works face-down")
    } else if set {
        format!("{name} can't beat their monsters")
    } else {
        format!("{name}, the strongest we can summon")
    };
    summon_or_set_card(v, legal, i, set, why)
}

/// `DefaultMonsterRepos`, for each monster that can change position (a
/// face-down one by Flip Summon, unless it's an [`ambush`] monster).
///
/// Not WindBot's: a [`flips`] monster is Flip Summoned for its effect, when
/// that leaves us better off by `flip_gain`; and a monster that wouldn't
/// have started in Attack Position isn't turned to it either.
pub fn reposition(v: &View, legal: &[Action]) -> Choice {
    for a in legal {
        let zone = match a {
            Action::ChangePosition { zone } | Action::FlipSummon { zone } => *zone,
            _ => continue,
        };
        let r = CardRef::monster(v.me, zone);
        let Some(pos) = v.position(r) else { continue };
        if pos == Position::FaceDownDefense && v.id_at(r).is_some_and(|id| ambush(v, id)) {
            continue;
        }
        if pos == Position::FaceDownDefense && v.id_at(r).is_some_and(|id| flips(v, id)) {
            match v.gain(a) {
                Some(n) if n >= v.t.n("flip_gain", 300) => return Some((a.clone(), format!("its FLIP effect is worth {n}"))),
                _ => continue,
            }
        }
        let (atk, def) = (v.atk(r), v.def(r));
        if atk == 0 {
            match pos {
                Position::FaceUpAttack => return Some((a.clone(), "0 ATK: to Defense Position".into())),
                Position::FaceUpDefense => continue,
                Position::FaceDownDefense => {}
            }
        }
        let enemy_better = v.all_enemy_better(false);
        if pos.is_attack() && enemy_better {
            return Some((a.clone(), format!("every opponent monster beats our best ({atk} ATK): to Defense")));
        }
        if !pos.is_attack()
            && !enemy_better
            && (atk > def || (v.phase() == Phase::Main1 && atk >= v.best_power(v.op, false)))
            && starts_in_attack(v, (atk, def), 0)
        {
            return Some((a.clone(), format!("{atk} ATK can fight: to Attack Position")));
        }
    }
    None
}

/// `DefaultSpellSet`: Set Traps and Quick-Play Spells while fewer than 4
/// Spell/Trap Zones are used.
pub fn spell_set(v: &View, legal: &[Action]) -> Choice {
    if v.spell_count_without_field(v.me) >= 4 {
        return None;
    }
    let hand = v.hand();
    legal.iter().find_map(|a| {
        let Action::SetSpellTrap { hand_idx } = a else { return None };
        let c = hand.get(*hand_idx).and_then(|&id| v.card(id))?;
        (c.kind == CardKind::Trap || c.subtypes.contains(&Subtype::QuickPlay))
            .then(|| (a.clone(), format!("set {}", c.name)))
    })
}

/// `OnSelectAttackTarget` for `attacker`, against `defenders` (strongest
/// first): the first one it beats; equal power only for the last attacker
/// into an Attack Position monster; else a direct attack if it can.
///
/// Not WindBot's: who beats whom is what damage calculation would do
/// ([`View::clash`]), so a monster that can't be destroyed by battle isn't
/// attacked for nothing, but is for the damage if there is some. A direct
/// attack that wins comes first.
fn attack_target(v: &View, legal: &[Action], attacker: usize, last: bool, defenders: &[CardRef]) -> Choice {
    let me = CardRef::monster(v.me, attacker);
    let atk = v.atk(me);
    let direct = Action::Attack { attacker, target: AttackTarget::Direct };
    let can_direct = legal.contains(&direct);
    if can_direct && v.clash(me, None).is_some_and(|c| c.we_deal >= v.their_lp()) {
        return Some((direct, format!("direct attack for {atk} wins")));
    }
    let mut chip: Option<(i32, Action)> = None;
    for &d in defenders {
        let p = v.power(d);
        let a = Action::Attack { attacker, target: AttackTarget::Monster(d.idx) };
        if !legal.contains(&a) {
            continue;
        }
        let good = match v.clash(me, Some(d)) {
            Some(c) if c.we_take >= v.my_lp() => false,
            Some(c) if c.we_deal >= v.their_lp() => true,
            Some(c) => {
                if !c.kills_theirs && !c.kills_ours && c.we_take == 0 && c.we_deal > chip.as_ref().map_or(0, |(n, _)| *n) {
                    chip = Some((c.we_deal, a.clone()));
                }
                c.kills_theirs && (!c.kills_ours || last && v.is_attack(d))
            }
            // One we can't see.
            None => atk > p,
        };
        if good {
            let what = if v.known(d).is_some() { p.to_string() } else { format!("face-down ({p})") };
            return Some((a, format!("{atk} ATK beats {what}")));
        }
    }
    if can_direct {
        return Some((direct, format!("direct attack for {atk}")));
    }
    chip.map(|(n, a)| (a, format!("{n} damage, though it isn't destroyed")))
}

/// `OnSelectBattleCmd`: strongest attackers first; with no defenders, the
/// weakest attacks directly first.
pub fn attack(v: &View, legal: &[Action]) -> Choice {
    let mut attackers: Vec<usize> = legal
        .iter()
        .filter_map(|a| if let Action::Attack { attacker, .. } = a { Some(*attacker) } else { None })
        .collect();
    attackers.sort_unstable();
    attackers.dedup();
    if attackers.is_empty() {
        return None;
    }
    attackers.sort_by_key(|&z| std::cmp::Reverse(v.atk(CardRef::monster(v.me, z))));
    let mut defenders = v.monsters(v.op);
    defenders.sort_by_key(|&r| std::cmp::Reverse(v.power(r)));
    if defenders.is_empty() {
        let z = *attackers.last()?;
        let a = Action::Attack { attacker: z, target: AttackTarget::Direct };
        if legal.contains(&a) {
            return Some((a, "no defenders: weakest attacks directly first".into()));
        }
    }
    let n = attackers.len();
    attackers.iter().enumerate().find_map(|(k, &z)| attack_target(v, legal, z, k + 1 == n, &defenders))
}

/// `OnSelectBattleReplay`: attack again only if the attacker still wins.
fn replay(v: &View, legal: &[Action], attacker: usize) -> Choice {
    let mut defenders = v.monsters(v.op);
    defenders.sort_by_key(|&r| std::cmp::Reverse(v.power(r)));
    attack_target(v, legal, attacker, false, &defenders)
        .or_else(|| legal.contains(&Action::Pass).then(|| (Action::Pass, "replay: no attack worth making".into())))
}

/// The Main/Battle Phase decisions WindBot's `GameAI` makes for every
/// deck. `summon` picks what to Normal Summon or Set (decks override it).
pub fn main(v: &View, legal: &[Action], summon: &dyn Fn(&View, &[Action]) -> Choice) -> Choice {
    match v.prompt() {
        PromptKind::Replay { attacker } => replay(v, legal, attacker),
        PromptKind::Idle if v.phase() == Phase::Battle => attack(v, legal),
        PromptKind::Idle => summon(v, legal).or_else(|| reposition(v, legal)).or_else(|| spell_set(v, legal)),
        _ => None,
    }
}

pub fn decide(v: &View, legal: &[Action]) -> Choice {
    main(v, legal, &summon_or_set)
}
