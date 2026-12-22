//! Negating what they do.

use crate::action::Action;
use crate::card::Subtype;
use crate::engine::{PromptKind, WindowCause};
use crate::state::CardRef;

use super::super::behaviour::{Behaviour, Set, Verdict};
use super::super::view::View;
use super::ids;

pub const ALL: &[Behaviour] = &[
    Behaviour { name: "Solemn Judgment", cards: &[ids::SOLEMN_JUDGMENT], set: Set::Classic2004, activate: solemn_judgment },
    Behaviour { name: "Magic Jammer", cards: &[ids::MAGIC_JAMMER], set: Set::RogueDuelist, activate: magic_jammer },
    Behaviour { name: "Seven Tools of the Bandit", cards: &[ids::SEVEN_TOOLS_OF_THE_BANDIT], set: Set::RogueDuelist, activate: seven_tools },
];

fn solemn_judgment(v: &View, acts: &[&Action]) -> Verdict {
    const SCORE: i32 = 200;
    let link = v.their_last_link();
    // DefaultSolemnJudgment: not to save our face-down card from MST.
    if let Some(l) = &link
        && l.card == ids::MYSTICAL_SPACE_TYPHOON
        && l.targets.iter().any(|r| r.player == v.me && !v.face_up(*r))
    {
        return Verdict::hold("only a Set card of ours to save");
    }
    let lp = v.my_lp();
    if lp > v.t.n("solemn_lp", 4000) {
        return Verdict::first(acts, SCORE, format!("LP {lp} can pay"));
    }
    let big = v.t.n("solemn_monster_threat", 3800);
    let summoning = match v.prompt() {
        PromptKind::Window { cause: WindowCause::Summon(r) | WindowCause::WouldSummon(r) } => Some(r),
        _ => v.answering_summon(),
    };
    if let Some(id) = summoning.and_then(|r| v.id_at(r)) {
        let effect = v.card(id).is_some_and(|c| c.subtypes.contains(&Subtype::Effect));
        let threat = v.value_of_id(id, false) + if effect { 350 } else { 0 };
        if threat >= big {
            return Verdict::first(acts, SCORE, format!("summon threat {threat} >= {big}"));
        }
    }
    if let Some(l) = link
        && let Some(c) = v.card(l.card)
    {
        if c.is_monster() {
            let t = v.value_of_id(l.card, false) + 350;
            if t >= big {
                return Verdict::first(acts, SCORE, format!("monster effect threat {t} >= {big}"));
            }
        } else {
            let lasting = c.subtypes.iter().any(|s| matches!(s, Subtype::Continuous | Subtype::Equip | Subtype::Field));
            let t = v.t.priority(l.card) + 1400 + if lasting { 1000 } else { 0 };
            let need = v.t.n("solemn_spell_threat", 3500);
            if t >= need {
                return Verdict::first(acts, SCORE, format!("{} threat {t} >= {need}", c.name));
            }
        }
    }
    let total = v.attack_total(v.op);
    let lethal = lp > v.t.n("solemn_low_lp", 2000) && total >= lp;
    Verdict::when(lethal, acts, SCORE, format!("their {total} ATK is lethal"), "not worth half our LP")
}

/// Their Spell only takes the very card we'd negate it with.
fn only_hits_us(v: &View, acts: &[&Action]) -> bool {
    let Some(Action::Activate { source, .. }) = acts.first() else { return false };
    let Some(l) = v.their_last_link() else { return false };
    let others = |r: &&CardRef| r.player == v.me && *r != source;
    match l.card {
        ids::MYSTICAL_SPACE_TYPHOON => l.targets.contains(source) && !l.targets.iter().any(|r| others(&r)),
        ids::HEAVY_STORM | ids::HARPIES_FEATHER_DUSTER | ids::GIANT_TRUNADE => v.spells(v.me).len() <= 1,
        _ => false,
    }
}

fn magic_jammer(v: &View, acts: &[&Action]) -> Verdict {
    if v.their_last_link().is_none() {
        return Verdict::hold("not their Spell");
    }
    if only_hits_us(v, acts) {
        return Verdict::hold("it only hits this card");
    }
    Verdict::when(v.my_lp() > 1500, acts, 100, "negate their Spell", "the card we'd discard matters more")
}

fn seven_tools(v: &View, acts: &[&Action]) -> Verdict {
    let Some(l) = v.their_last_link() else { return Verdict::hold("not their Trap") };
    if v.already_answered(l.source) {
        return Verdict::hold("the Trap is dealt with");
    }
    Verdict::when(v.my_lp() > 1500, acts, 100, "negate their Trap", "too little LP")
}
