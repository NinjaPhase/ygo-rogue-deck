//! `Classic2004SmartExecutor` (Thronior/ygo-rogue-duelist), a WindBot deck
//! executor for the 2004 format, on top of [`super::windbot`].
//!
//! Each card it knows has a handler, tried in the executor's registration
//! order. A card with a handler belongs to it: when the handler declines,
//! nothing else activates the card (WindBot's `DefaultNoExecutor`). Every
//! number comes from the AI file's `tables` (`assets/data/ai/2004.json`).
//!
//! Where this differs from the C#:
//! - Mirror Force looks at the monster actually attacking, not the first
//!   in the opponent's zone list.
//! - Tribute monsters other than Jinzo and Airknight are summoned too (by
//!   value, if `DefaultMonsterSummon` allows): the C# never summons them,
//!   which suits its fixed deck but not ours.
//! - Choosing a card from our own GY or Deck to add takes the best one;
//!   the C# routes Magician of Faith's pick to the cheapest.
//! - Which Level 4 or lower monster to summon is chosen among those that
//!   can be summoned now (the C# looks at the whole hand), and one that
//!   would attack is scored by its ATK, not max(ATK, DEF).

use crate::action::{Action, AttackTarget};
use crate::card::Subtype;
use crate::engine::{PromptKind, WindowCause};
use crate::phase::Phase;
use crate::state::{CardRef, Location};
use crate::CardId;

use super::scores::Ctx;
use super::windbot::{self, Choice};

pub mod id {
    use crate::CardId;
    pub const BLACK_LUSTER_SOLDIER: CardId = 72989439;
    pub const JINZO: CardId = 77585513;
    pub const AIRKNIGHT_PARSHATH: CardId = 18036057;
    pub const BREAKER: CardId = 71413901;
    pub const DD_WARRIOR_LADY: CardId = 7572887;
    pub const KYCOO: CardId = 88240808;
    pub const SINISTER_SERPENT: CardId = 8131171;
    pub const MAGICIAN_OF_FAITH: CardId = 31560081;
    pub const TSUKUYOMI: CardId = 34853266;

    pub const POT_OF_GREED: CardId = 55144522;
    pub const GRACEFUL_CHARITY: CardId = 79571449;
    pub const DELINQUENT_DUO: CardId = 44763025;
    pub const FORCEFUL_SENTRY: CardId = 42829885;
    pub const CONFISCATION: CardId = 17375316;
    pub const CHANGE_OF_HEART: CardId = 4031928;
    pub const SNATCH_STEAL: CardId = 45986603;
    pub const MONSTER_REBORN: CardId = 83764718;
    pub const PREMATURE_BURIAL: CardId = 70828912;
    pub const HARPIES_FEATHER_DUSTER: CardId = 18144506;
    pub const HEAVY_STORM: CardId = 19613556;
    pub const MYSTICAL_SPACE_TYPHOON: CardId = 5318639;
    pub const DARK_HOLE: CardId = 53129443;
    pub const RAIGEKI: CardId = 12580477;
    pub const BOOK_OF_MOON: CardId = 14087893;

    pub const MIRROR_FORCE: CardId = 44095762;
    pub const TORRENTIAL_TRIBUTE: CardId = 53582587;
    pub const RING_OF_DESTRUCTION: CardId = 83555666;
    pub const CALL_OF_THE_HAUNTED: CardId = 97077563;
    pub const SOLEMN_JUDGMENT: CardId = 41420027;
}

/// A card's handler: given its legal activations (one per choice of
/// targets), the one to make and why, or `None` to hold it.
type Handler = fn(&Ctx, &[&Action]) -> Choice;

/// The executor's `AddExecutor(ExecutorType.Activate, ...)` list, in order.
const HANDLERS: &[(CardId, &str, Handler)] = &[
    // Reactive and defensive cards first.
    (id::SOLEMN_JUDGMENT, "Solemn Judgment", solemn_judgment),
    (id::MIRROR_FORCE, "Mirror Force", mirror_force),
    (id::TORRENTIAL_TRIBUTE, "Torrential Tribute", torrential_tribute),
    (id::RING_OF_DESTRUCTION, "Ring of Destruction", ring_of_destruction),
    (id::BOOK_OF_MOON, "Book of Moon", book_of_moon),
    (id::CALL_OF_THE_HAUNTED, "Call of the Haunted", call_of_the_haunted),
    (id::MYSTICAL_SPACE_TYPHOON, "Mystical Space Typhoon", mystical_space_typhoon),
    // Power spells.
    (id::HARPIES_FEATHER_DUSTER, "Harpie's Feather Duster", feather_duster),
    (id::HEAVY_STORM, "Heavy Storm", heavy_storm),
    (id::RAIGEKI, "Raigeki", raigeki),
    (id::DARK_HOLE, "Dark Hole", dark_hole),
    (id::CHANGE_OF_HEART, "Change of Heart", take_best_enemy),
    (id::SNATCH_STEAL, "Snatch Steal", take_best_enemy),
    (id::MONSTER_REBORN, "Monster Reborn", monster_reborn),
    (id::PREMATURE_BURIAL, "Premature Burial", premature_burial),
    // Draw and hand disruption.
    (id::POT_OF_GREED, "Pot of Greed", free),
    (id::GRACEFUL_CHARITY, "Graceful Charity", free),
    (id::DELINQUENT_DUO, "Delinquent Duo", delinquent_duo),
    (id::FORCEFUL_SENTRY, "The Forceful Sentry", free),
    (id::CONFISCATION, "Confiscation", confiscation),
    // Monster effects.
    (id::BLACK_LUSTER_SOLDIER, "Black Luster Soldier", bls_effect),
    (id::BREAKER, "Breaker the Magical Warrior", breaker_effect),
    (id::DD_WARRIOR_LADY, "D.D. Warrior Lady", dd_warrior_lady),
    (id::KYCOO, "Kycoo the Ghost Destroyer", kycoo),
    (id::MAGICIAN_OF_FAITH, "Magician of Faith", best_target),
    (id::SINISTER_SERPENT, "Sinister Serpent", free),
    (id::TSUKUYOMI, "Tsukuyomi", tsukuyomi),
];

/// Whether this executor decides `id`'s activations.
pub fn handles(id: CardId) -> bool {
    HANDLERS.iter().any(|(h, ..)| *h == id)
}

// ----------------------------------------------------------- helpers

fn targets(a: &Action) -> &[CardRef] {
    match a {
        Action::Activate { targets, .. } => targets,
        _ => &[],
    }
}

fn yes(acts: &[&Action], why: impl Into<String>) -> Choice {
    acts.first().map(|a| ((*a).clone(), why.into()))
}

/// The activation whose targets score highest (`None`: none scores).
fn best_by(acts: &[&Action], f: impl Fn(&[CardRef]) -> Option<i32>) -> Option<(Action, i32)> {
    acts.iter().filter_map(|a| f(targets(a)).map(|s| ((*a).clone(), s))).max_by_key(|(_, s)| *s)
}

/// The activation targeting exactly `r`.
fn targeting(acts: &[&Action], r: CardRef) -> Option<Action> {
    acts.iter().find(|a| targets(a) == [r]).map(|a| (*a).clone())
}

fn name(cx: &Ctx, r: CardRef) -> String {
    cx.known(r).map_or_else(|| "a face-down card".into(), |c| c.name.clone())
}

fn our_turn(cx: &Ctx) -> bool {
    cx.duel.turn_player == cx.me
}

fn lp(cx: &Ctx) -> i32 {
    cx.duel.players[cx.me].lp
}

/// The best enemy monster (`GetBestEnemyMonster`: highest threat).
fn best_enemy_monster(cx: &Ctx) -> Option<CardRef> {
    cx.monsters(cx.op).into_iter().max_by_key(|&r| cx.threat(r))
}

/// The monsters in the battle being fought: (attacker, defender).
fn battle(cx: &Ctx) -> Option<(CardRef, Option<CardRef>)> {
    match cx.duel.prompt().kind {
        PromptKind::Window { cause: WindowCause::Attack { attacker, target } | WindowCause::DamageCalc { attacker, target } } => {
            let d = match target {
                AttackTarget::Monster(z) => Some(CardRef::monster(1 - attacker.player, z)),
                AttackTarget::Direct => None,
            };
            Some((attacker, d))
        }
        _ => None,
    }
}

/// The best revival target among `acts` (`MonsterValue` of the GY card),
/// limited to our own GY with `own_only`.
fn best_revive(cx: &Ctx, acts: &[&Action], own_only: bool) -> Option<(Action, i32)> {
    best_by(acts, |t| {
        let &[r] = t else { return None };
        if r.loc != Location::Grave || (own_only && r.player != cx.me) {
            return None;
        }
        cx.duel.card_at(r).map(|id| cx.value_of_id(id, false))
    })
}

// ----------------------------------------------------------- handlers

fn free(_: &Ctx, acts: &[&Action]) -> Choice {
    yes(acts, "free card")
}

fn best_target(cx: &Ctx, acts: &[&Action]) -> Choice {
    target_choice(cx, acts).or_else(|| yes(acts, "no choice of targets"))
}

fn solemn_judgment(cx: &Ctx, acts: &[&Action]) -> Choice {
    // DefaultSolemnJudgment: not to save our face-down card from MST.
    if let Some(l) = cx.duel.chain().last()
        && l.player == cx.op
        && l.card == id::MYSTICAL_SPACE_TYPHOON
        && l.targets.iter().any(|(r, _)| r.player == cx.me && !cx.face_up(*r))
    {
        return None;
    }
    let lp = lp(cx);
    if lp > cx.t.n("solemn_lp", 4000) {
        return yes(acts, format!("LP {lp} can pay"));
    }
    let big = cx.t.n("solemn_monster_threat", 3800);
    let summoning = match cx.duel.prompt().kind {
        PromptKind::Window { cause: WindowCause::Summoning(r) } => Some(r),
        _ => cx.duel.answering_summon(),
    };
    if let Some(r) = summoning
        && let Some(id) = cx.duel.card_at(r)
    {
        let effect = cx.duel.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Effect));
        let threat = cx.value_of_id(id, false) + if effect { 350 } else { 0 };
        if threat >= big {
            return yes(acts, format!("summon threat {threat} >= {big}"));
        }
    }
    if let Some(l) = cx.duel.chain().last()
        && l.player == cx.op
        && let Some(c) = cx.duel.card(l.card)
    {
        if c.is_monster() {
            let t = cx.value_of_id(l.card, false) + 350;
            if t >= big {
                return yes(acts, format!("monster effect threat {t} >= {big}"));
            }
        } else {
            let lasting = c.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field));
            let t = cx.t.priority(l.card) + 1400 + if lasting { 1000 } else { 0 };
            let need = cx.t.n("solemn_spell_threat", 3500);
            if t >= need {
                return yes(acts, format!("{} threat {t} >= {need}", c.name));
            }
        }
    }
    let total = cx.attack_total(cx.op);
    (lp > cx.t.n("solemn_low_lp", 2000) && total >= lp).then(|| yes(acts, format!("their {total} ATK is lethal")))?
}

fn mirror_force(cx: &Ctx, acts: &[&Action]) -> Choice {
    if our_turn(cx) {
        return None;
    }
    let attackers: Vec<CardRef> = cx.monsters(cx.op).into_iter().filter(|&r| cx.face_up(r) && cx.is_attack(r)).collect();
    if attackers.is_empty() {
        return None;
    }
    let total: i32 = attackers.iter().map(|&r| cx.atk(r).max(0)).sum();
    let threat: i32 = attackers.iter().map(|&r| cx.threat(r)).sum();
    if total >= lp(cx) {
        return yes(acts, format!("{total} ATK is lethal"));
    }
    if attackers.len() >= 2 {
        return yes(acts, format!("{} attackers", attackers.len()));
    }
    if threat >= cx.t.n("mirror_force_threat", 3400) {
        return yes(acts, format!("threat {threat}"));
    }
    let attacking = battle(cx).map(|(a, _)| a).unwrap_or(attackers[0]);
    let atk = cx.atk(attacking);
    (atk >= cx.t.n("mirror_force_atk", 1900)).then(|| yes(acts, format!("{} attacks with {atk}", name(cx, attacking))))?
}

fn torrential_tribute(cx: &Ctx, acts: &[&Action]) -> Choice {
    // Its summon, or the chain its triggers started.
    let Some(r) = cx.duel.answering_summon() else { return None };
    if r.player != cx.op {
        return None;
    }
    let (ev, ov) = (cx.board_value(cx.op), cx.board_value(cx.me));
    if cx.monsters(cx.op).len() >= 2 && ev >= ov {
        return yes(acts, format!("their board {ev} >= ours {ov}"));
    }
    let big = cx.t.n("torrential_threat", 4100);
    (cx.monsters(cx.op).iter().any(|&m| cx.threat(m) >= big) && ev >= ov - 500)
        .then(|| yes(acts, format!("a threat of {big}+ and boards even")))?
}

fn ring_of_destruction(cx: &Ctx, acts: &[&Action]) -> Choice {
    let (my_lp, op_lp) = (lp(cx), cx.duel.players[cx.op].lp);
    let target = cx
        .monsters(cx.op)
        .into_iter()
        .filter(|&r| cx.face_up(r) && cx.atk(r) > 0 && cx.atk(r) < my_lp && cx.atk(r) <= op_lp)
        .max_by_key(|&r| cx.atk(r))?;
    let wins = cx.atk(target) >= op_lp;
    let emergency = !our_turn(cx) && cx.attack_total(cx.op) >= my_lp;
    let high = cx.threat(target) >= cx.t.n("ring_threat", 3700);
    if wins || emergency || high {
        return targeting(acts, target).map(|a| (a, format!("destroy {}", name(cx, target))));
    }
    None
}

fn book_of_moon(cx: &Ctx, acts: &[&Action]) -> Choice {
    if !our_turn(cx)
        && let Some((attacker, Some(defender))) = battle(cx)
        && attacker.player == cx.op
        && cx.face_up(defender)
        && cx.atk(attacker) >= cx.atk(defender)
    {
        return targeting(acts, attacker).map(|a| (a, "save our monster".into()));
    }
    let t = cx.monsters(cx.op).into_iter().filter(|&r| cx.face_up(r)).max_by_key(|&r| cx.threat(r))?;
    (cx.threat(t) >= cx.t.n("book_of_moon_threat", 3400)).then(|| targeting(acts, t).map(|a| (a, format!("flip {}", name(cx, t)))))?
}

fn call_of_the_haunted(cx: &Ctx, acts: &[&Action]) -> Choice {
    let (a, v) = best_revive(cx, acts, true)?;
    if our_turn(cx) {
        return None;
    }
    let threatened = cx.attack_total(cx.op) >= lp(cx) || cx.all_enemy_better(true);
    let end_value = cx.duel.phase == Phase::End && v >= cx.t.n("call_end_phase_value", 3000);
    (threatened || end_value).then(|| (a, format!("revive value {v}: {}", if threatened { "under attack" } else { "End Phase" })))
}

fn mystical_space_typhoon(cx: &Ctx, acts: &[&Action]) -> Choice {
    if cx.duel.chain().iter().any(|l| l.card == id::MYSTICAL_SPACE_TYPHOON) {
        return None;
    }
    let spells: Vec<CardRef> = cx.spells(cx.op).into_iter().filter(|&r| !cx.duel.leaves_after_resolving(r)).collect();
    let pick = if our_turn(cx) {
        spells.iter().copied().find(|&r| !cx.face_up(r))
    } else {
        spells.iter().copied().find(|&r| {
            cx.known(r).is_some_and(|c| c.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field)))
        })
    }?;
    targeting(acts, pick).map(|a| (a, format!("destroy {}", name(cx, pick))))
}

fn feather_duster(cx: &Ctx, acts: &[&Action]) -> Choice {
    let spells = cx.spells(cx.op);
    if spells.len() >= 2 {
        return yes(acts, format!("{} of their spells/traps", spells.len()));
    }
    let need = cx.t.n("feather_duster_threat", 3200);
    spells.iter().any(|&r| cx.face_up(r) && cx.spell_threat(r) >= need).then(|| yes(acts, "a face-up threat"))?
}

fn heavy_storm(cx: &Ctx, acts: &[&Action]) -> Choice {
    let (theirs, ours) = (cx.spells(cx.op), cx.spells(cx.me).len());
    if theirs.is_empty() {
        return None;
    }
    if theirs.len() >= ours + 2 {
        return yes(acts, format!("{} of theirs vs {ours} of ours", theirs.len()));
    }
    (theirs.len() > ours && theirs.iter().any(|&r| cx.face_up(r))).then(|| yes(acts, "more of theirs, one face-up"))?
}

fn raigeki(cx: &Ctx, acts: &[&Action]) -> Choice {
    let m = cx.monsters(cx.op);
    match m.len() {
        0 => None,
        1 => (cx.threat(m[0]) >= cx.t.n("raigeki_threat", 3200) || cx.one_enemy_better(false))
            .then(|| yes(acts, format!("{} is a threat", name(cx, m[0]))))?,
        n => yes(acts, format!("{n} monsters")),
    }
}

fn dark_hole(cx: &Ctx, acts: &[&Action]) -> Choice {
    if cx.monsters(cx.op).is_empty() {
        return None;
    }
    let (ev, ov) = (cx.board_value(cx.op), cx.board_value(cx.me));
    if ev > ov + cx.t.n("dark_hole_margin", 1800) {
        return yes(acts, format!("behind: {ev} vs {ov}"));
    }
    let big = cx.t.n("dark_hole_threat", 4200);
    (cx.monsters(cx.op).iter().any(|&r| cx.threat(r) >= big) && ev >= ov).then(|| yes(acts, "an overwhelming threat"))?
}

fn take_best_enemy(cx: &Ctx, acts: &[&Action]) -> Choice {
    let t = best_enemy_monster(cx)?;
    targeting(acts, t).map(|a| (a, format!("take {}", name(cx, t))))
}

fn monster_reborn(cx: &Ctx, acts: &[&Action]) -> Choice {
    best_revive(cx, acts, false).map(|(a, v)| (a, format!("revive value {v}")))
}

fn premature_burial(cx: &Ctx, acts: &[&Action]) -> Choice {
    if lp(cx) <= cx.t.n("premature_burial_lp", 800) {
        return None;
    }
    let (a, v) = best_revive(cx, acts, true)?;
    (v >= cx.t.n("premature_burial_value", 2600)).then(|| (a, format!("revive value {v}")))
}

fn delinquent_duo(cx: &Ctx, acts: &[&Action]) -> Choice {
    let hand = cx.duel.players[cx.op].hand.len();
    (lp(cx) > cx.t.n("hand_spell_lp", 1000) && hand >= 2).then(|| yes(acts, format!("they hold {hand}")))?
}

fn confiscation(cx: &Ctx, acts: &[&Action]) -> Choice {
    let hand = cx.duel.players[cx.op].hand.len();
    (lp(cx) > cx.t.n("hand_spell_lp", 1000) && hand > 0).then(|| yes(acts, format!("they hold {hand}")))?
}

fn bls_effect(cx: &Ctx, acts: &[&Action]) -> Choice {
    if cx.duel.phase == Phase::Battle {
        return yes(acts, "second attack");
    }
    let target = best_enemy_monster(cx)?;
    let me = acts.first().and_then(|a| if let Action::Activate { source, .. } = a { Some(*source) } else { None })?;
    let power = cx.atk(target).max(0).max(cx.def(target).max(0));
    let problematic = cx.threat(target) >= cx.t.n("bls_threat", 3600);
    (problematic || power >= cx.atk(me)).then(|| targeting(acts, target).map(|a| (a, format!("banish {}", name(cx, target)))))?
}

fn breaker_effect(cx: &Ctx, acts: &[&Action]) -> Choice {
    let t = cx.spells(cx.op).into_iter().max_by_key(|&r| cx.spell_threat(r))?;
    targeting(acts, t).map(|a| (a, format!("destroy {}", name(cx, t))))
}

fn dd_warrior_lady(cx: &Ctx, acts: &[&Action]) -> Choice {
    let (a, d) = battle(cx)?;
    let enemy = if a.player == cx.op { a } else { d? };
    let power = cx.atk(enemy).max(0).max(cx.def(enemy).max(0));
    (cx.threat(enemy) >= cx.t.n("dd_lady_threat", 3300) || power >= cx.t.n("dd_lady_power", 1800))
        .then(|| best_target(cx, acts))?
}

fn kycoo(cx: &Ctx, acts: &[&Action]) -> Choice {
    let has = cx.duel.players[cx.op].graveyard.iter().any(|&id| cx.duel.card(id).is_some_and(|c| c.is_monster()));
    has.then(|| best_target(cx, acts))?
}

fn tsukuyomi(cx: &Ctx, acts: &[&Action]) -> Choice {
    if let Some(faith) = cx
        .monsters(cx.me)
        .into_iter()
        .find(|&r| cx.face_up(r) && cx.duel.card_at(r) == Some(id::MAGICIAN_OF_FAITH))
        && let Some(a) = targeting(acts, faith)
    {
        return Some((a, "reuse Magician of Faith".into()));
    }
    let t = cx.monsters(cx.op).into_iter().filter(|&r| cx.face_up(r)).max_by_key(|&r| cx.threat(r))?;
    targeting(acts, t).map(|a| (a, format!("flip down {}", name(cx, t))))
}

// ----------------------------------------------------------- selection

/// `OnSelectCard` for an effect's targets: the opponent's most threatening
/// cards; from our own GY/Deck the best card. `None` when the choice is
/// among our own field cards (left to the rules).
fn target_choice(cx: &Ctx, acts: &[&Action]) -> Choice {
    let score = |t: &[CardRef]| -> Option<i32> {
        if t.is_empty() {
            return None;
        }
        let mut s = 0;
        for &r in t {
            let id = cx.duel.card_at(r)?;
            s += match (r.player == cx.op, r.loc) {
                // A card leaving once its activation resolves: no gain.
                (true, Location::SpellTrap) if cx.duel.leaves_after_resolving(r) => 0,
                (true, Location::Monster | Location::SpellTrap | Location::FieldZone) => cx.threat(r),
                (true, Location::Grave | Location::Banished) => cx.grave_threat(id),
                (true, _) => cx.hand_threat(id),
                (false, Location::Monster | Location::SpellTrap | Location::FieldZone) => return None,
                (false, Location::Grave) if cx.duel.card(id).is_some_and(|c| c.is_monster()) => cx.value_of_id(id, false),
                (false, _) => cx.search_score(id),
            };
        }
        Some(s)
    };
    // Mixed choices (some own field cards): leave them to the rules.
    if acts.iter().any(|a| score(targets(a)).is_none() && !targets(a).is_empty()) {
        return None;
    }
    best_by(acts, score).map(|(a, s)| (a, format!("best targets (score {s})")))
}

/// Picks (`PromptKind::Pick`): a good pick takes the most valuable card
/// (from the opponent's hand the most threatening), a bad one the card
/// that costs least. `None` for "any number" and blind picks.
pub fn pick(cx: &Ctx, legal: &[Action]) -> Choice {
    if legal.contains(&Action::Pass) {
        return None;
    }
    let good = cx.duel.pick_prompt().is_some_and(|(_, good)| good);
    let cards: Vec<CardRef> = legal.iter().filter_map(|a| if let Action::Pick { card } = a { Some(*card) } else { None }).collect();
    if cards.iter().any(|r| r.loc == Location::Hand && r.player != cx.me && !cx.duel.hand_revealed(r.player)) {
        return None;
    }
    let value = |r: CardRef| -> i32 {
        let Some(id) = cx.duel.card_at(r) else { return 0 };
        let monster = cx.duel.card(id).is_some_and(|c| c.is_monster());
        match (r.player == cx.op, r.loc) {
            (true, Location::Hand) => cx.hand_threat(id),
            (true, Location::Grave | Location::Banished) => cx.grave_threat(id),
            (true, _) => cx.threat(r),
            (false, Location::Monster) => cx.monster_value(r),
            (false, _) if monster => cx.value_of_id(id, false).max(cx.search_score(id)),
            (false, _) => cx.search_score(id),
        }
    };
    let best = if good {
        cards.iter().copied().max_by_key(|&r| value(r))
    } else {
        cards.iter().copied().min_by_key(|&r| if r.player == cx.me { cx.sacrifice(r) } else { value(r) })
    }?;
    let what = cx.known(best).map_or("a card".to_string(), |c| c.name.clone());
    Some((Action::Pick { card: best }, format!("{} pick: {what}", if good { "good" } else { "cheapest" })))
}

/// Card handlers and target choices (before the rule list).
pub fn first(cx: &Ctx, legal: &[Action], respond_ok: bool) -> Choice {
    let kind = cx.duel.prompt().kind;
    if let PromptKind::ChooseTargets { .. } = kind {
        let acts: Vec<&Action> = legal.iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
        if let Some(id) = acts.first().and_then(|a| source_id(cx, a))
            && let Some((_, n, h)) = HANDLERS.iter().find(|(h, ..)| *h == id)
        {
            return h(cx, &acts).map(|(a, why)| (a, format!("{n}: {why}")));
        }
        return target_choice(cx, &acts);
    }
    if !matches!(kind, PromptKind::Idle) && !(matches!(kind, PromptKind::Window { .. }) && respond_ok) {
        return None;
    }
    for (card, n, h) in HANDLERS {
        let acts: Vec<&Action> = legal
            .iter()
            .filter(|a| matches!(a, Action::Activate { .. }) && source_id(cx, a) == Some(*card))
            .collect();
        if acts.is_empty() {
            continue;
        }
        if let Some((a, why)) = h(cx, &acts) {
            return Some((a, format!("{n}: {why}")));
        }
    }
    None
}

fn source_id(cx: &Ctx, a: &Action) -> Option<CardId> {
    match a {
        Action::Activate { source, .. } => cx.duel.card_at(*source),
        _ => None,
    }
}

/// `SmartSummonOrSet` with `OnSelectMonsterSummonOrSet`.
pub fn summon_or_set(cx: &Ctx, legal: &[Action]) -> Choice {
    let hand = &cx.duel.players[cx.me].hand;
    let card = |id: CardId| cx.duel.card(id);
    let set_it = |id: CardId| {
        card(id).is_some_and(|c| {
            cx.t.always_set.contains(&id)
                || (cx.t.set_when_outclassed.contains(&id) && cx.all_enemy_better_than(c.atk, true))
                || windbot::prefers_set(cx, id)
        })
    };
    // NormalSummonScore counts max(ATK, DEF): right for the 2004 deck's
    // beaters, but a wall summoned face-up only fights with its ATK. So a
    // monster that would attack is scored by ATK; one we'd Set keeps DEF.
    let score = |id: CardId| {
        let s = cx.summon_score(id);
        match card(id) {
            Some(c) if c.level <= 4 && !set_it(id) && c.def > c.atk => s - (c.def - c.atk.max(0)),
            _ => s,
        }
    };
    // The best Level 4 or lower monster we can summon now, by
    // NormalSummonScore (the C# looks at the whole hand: a monster that
    // can't be Normal Summoned there would stop every summon).
    let able = windbot::summonable(legal);
    let top_low = able
        .iter()
        .filter_map(|&i| hand.get(i).copied())
        .filter(|&id| card(id).is_some_and(|c| c.is_monster() && c.level <= 4))
        .max_by_key(|&id| score(id));
    let mut best: Option<(i32, usize, CardId)> = None;
    for i in able {
        let Some(&id) = hand.get(i) else { continue };
        let Some(c) = card(id) else { continue };
        if !c.is_monster() || cx.t.never_summon.contains(&id) {
            continue;
        }
        let ok = if c.level <= 4 {
            top_low == Some(id)
        } else {
            let mine = score(id);
            let beaten = hand.iter().enumerate().any(|(j, &o)| {
                j != i && o != id
                    && card(o).is_some_and(|oc| oc.is_monster() && oc.level > 4)
                    && !cx.t.never_summon.contains(&o)
                    && score(o) > mine
            });
            // Mausoleum of the Emperor: or paying LP.
            !beaten && (windbot::monster_summon_ok(cx, id) || windbot::lp_summon(cx, legal, i, false).is_some())
        };
        if ok && best.is_none_or(|(s, ..)| score(id) > s) {
            best = Some((score(id), i, id));
        }
    }
    let (score, i, id) = best?;
    let c = card(id)?;
    let set = set_it(id);
    let sac = |z: usize| cx.sacrifice(crate::action::tribute_ref(cx.me, z));
    let a = windbot::lp_summon(cx, legal, i, set).or_else(|| windbot::lp_summon(cx, legal, i, !set)).or_else(|| {
        if set {
            windbot::summon_action(legal, i, true, &sac).or_else(|| windbot::summon_action(legal, i, false, &sac))
        } else {
            windbot::summon_action(legal, i, false, &sac).or_else(|| windbot::summon_action(legal, i, true, &sac))
        }
    })?;
    let verb = if windbot::sets(&a) { "set" } else { "summon" };
    Some((a, format!("{verb} {} (summon score {score})", c.name)))
}

pub fn decide(cx: &Ctx, legal: &[Action]) -> Choice {
    windbot::main(cx, legal, &summon_or_set)
}
