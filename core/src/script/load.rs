//! Reading a card's bytecode: decoding instructions, and running the
//! header once at load into what the engine keeps of each effect.

use super::op::{Op, Operand, ROGUE_BASE};
use super::smart::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    Int(i64),
    Code(u32),
    Str(String),
    Addr(u16),
}

impl Arg {
    pub fn int(&self) -> i64 {
        match self {
            Arg::Int(n) => *n,
            Arg::Code(c) => *c as i64,
            Arg::Addr(a) => *a as i64,
            Arg::Str(_) => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    pub at: usize,
    pub op: Op,
    pub args: Vec<Arg>,
}

/// The instruction at `*pos`, moving past it. Rogue opcodes are for sigils
/// and curses: [`read_card`] refuses them (rule `rogue-opcodes`).
pub fn decode(code: &[u8], pos: &mut usize) -> Result<Instr, String> {
    let at = *pos;
    let raw = get_smart(code, pos)?;
    let op = Op::from_u16(raw).ok_or_else(|| format!("unknown opcode {raw:#04x} at {at}"))?;
    let mut args = Vec::new();
    for o in op.operands() {
        args.push(match o {
            Operand::Smart => Arg::Int(get_smart(code, pos)? as i64),
            Operand::Code => Arg::Code(get_u32(code, pos)?),
            Operand::Int32 => Arg::Int(get_u32(code, pos)? as i32 as i64),
            Operand::Str => Arg::Str(get_str(code, pos)?),
            Operand::Addr => Arg::Addr(get_u16(code, pos)?),
        });
    }
    Ok(Instr { at, op, args })
}

/// One effect, as its header describes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectScript {
    pub label: Option<String>,
    pub optional: bool,
    /// `smart: opponent;`.
    pub smart_opponent: bool,
    pub unnegatable: bool,
    pub either_player: bool,
    pub both_players: bool,
    pub maintenance: bool,
    /// It Special Summons, and only in Defense Position, or in a way that
    /// lets it be face-down (Scapegoat, Spear Cretin, Cyber Jar).
    pub defense_summon: bool,
    /// `damage_step: true;`.
    pub damage_step: bool,
    /// `to_opponent: true;`.
    pub to_opponent: bool,
    /// `ignores_graveyard_lock: true;`.
    pub ignores_graveyard_lock: bool,
    /// `needs_zone: false;`.
    pub no_zone_needed: bool,
    /// `damage_calculation_boost(...)`: ATK, DEF, the filter's address.
    pub calc_boosts: Vec<(i32, i32, u16)>,
    pub prompt: Option<String>,
    /// 0: not given.
    pub speed: u16,
    /// `when(...)`: event, whose, kinds.
    pub trigger: Option<[u16; 3]>,
    pub conditions: Vec<u16>,
    pub requires: Vec<u16>,
    pub category: u16,
    pub activation: Option<u16>,
    pub resolution: u16,
    /// How many coins it tosses (`Op::Coins`): Lucky Chance, Proton Blast.
    pub coins: u16,
    /// Its resolution reads what its cost did (`Op::CostFeeds`).
    pub cost_feeds: bool,
    /// What it would Special Summon from a GY (`op::raises`).
    pub raises: u16,
    /// Its resolution changes a player's LP (a player is its target).
    pub player_target: bool,
    /// It affects 1 player (rule `affects-one-player`): its resolution
    /// gives LP, deals damage, draws or discards, names only `$user` or
    /// only `$opp`, and it targets no card (Mystical Refpanel).
    pub one_player: bool,
    /// Its resolution has its player Normal Summon or Set a monster.
    pub summons: bool,
    /// `lasts:`: End Phases, whose (`who` mask).
    pub lasts: Option<[u16; 2]>,
    /// `continuous:`: kind (`continuous::*`), whose (`who` mask), races
    /// (bits), and its two numbers.
    pub continuous: Vec<(u16, u16, i32, i32, i32)>,
    /// `boost(this, <atk>, <def>, per = <n>)`: ATK, DEF, and where the
    /// code counting `n` is.
    pub gains: Vec<(i32, i32, u16)>,
    /// `boost(equipped, <atk>, <def>, per = <n>)` (an equip card): the
    /// same, for the monster it equips.
    pub equip_gains: Vec<(i32, i32, u16)>,
    /// `cannot_attack(<filter>[, <who>])`: whose (a `who` mask, 0 both)
    /// and the predicate's address.
    pub attack_bans: Vec<(u16, u16)>,
    /// `boost(<filter>, atk, def)` with any filter: ATK, DEF, and the
    /// predicate's address.
    pub boost_ifs: Vec<(i32, i32, u16)>,
    /// `boost(<filter>, atk, def, per = <n>)`: ATK, DEF, the predicate's
    /// address and the count's.
    pub boost_if_pers: Vec<(i32, i32, u16, u16)>,
    /// `negate(<filter>)`, `cannot_activate(<filter>)`: the rule
    /// (`op::rule::*`) and the predicate's address.
    pub rules: Vec<(u16, u16)>,
    /// `from:`: the zone it is activated from (`op::ZONES`), if not the
    /// field.
    pub from: Option<u16>,
    /// `during(phase(<whose>, <step>))`: step (`op::step::*`), whose
    /// (`who` mask).
    pub during: Option<[u16; 2]>,
    /// `limit:` (`op::limit::*`; 0: none).
    pub limit: u16,
    /// A `summon { ... }` block: the card's summon procedure.
    pub procedure: bool,
    /// `continuous: [ win(<condition>) ]`: where the condition's code is
    /// (Exodia, checked in the hand).
    pub win: Option<u16>,
    /// `ritual_summon(<card>)`: the Ritual Monster it summons.
    pub ritual: Option<u32>,
    /// `summon_tokens(<card>, ...)`: the Token it summons.
    pub tokens: Option<u32>,
}

/// A card's script: its bytecode and what its header says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardScript {
    pub code: u32,
    pub bytes: Vec<u8>,
    pub lists: Vec<(u32, u16)>,
    /// A Fusion Monster's materials (`materials:`), one card each.
    pub materials: Vec<u32>,
    /// `substitute: fusion_material;`: it stands in for any 1 Fusion
    /// Material of a Fusion Summon.
    pub substitute: bool,
    /// `summon_condition: special_only(by = ...)`: the cards whose effects
    /// properly summon it; it can't be Normal Summoned or Set.
    pub special_only: Vec<u32>,
    /// Its other `summon_condition:`s: (`op::summon_rule` kind, number).
    pub summon_rules: Vec<(u16, u32)>,
    pub effects: Vec<EffectScript>,
}

/// A sigil's or curse's entry in `sigils.dat`: a card's, that may use Rogue
/// opcodes.
pub fn read_sigil(bytes: &[u8]) -> Result<CardScript, String> {
    read_entry(bytes, true)
}

/// A card's entry in `cards.dat`.
pub fn read_card(bytes: &[u8]) -> Result<CardScript, String> {
    read_entry(bytes, false)
}

fn read_entry(bytes: &[u8], rogue: bool) -> Result<CardScript, String> {
    // Every instruction decodes (blocks follow one another).
    let mut instrs = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        let mut at = pos;
        let raw = get_smart(bytes, &mut at)?;
        if raw >= ROGUE_BASE && !rogue {
            return Err(format!("Rogue opcode {raw:#06x} at {pos}: only a sigil or curse uses them"));
        }
        instrs.push(decode(bytes, &mut pos)?);
    }
    let mut it = instrs.iter();
    let mut card = CardScript { bytes: bytes.to_vec(), ..Default::default() };
    match it.next() {
        Some(Instr { op: Op::Card, args, .. }) => card.code = args[0].int() as u32,
        _ => return Err("a card entry starts with `card`".into()),
    }
    let mut eff: Option<EffectScript> = None;
    let mut resolution_seen = false;
    for i in it.by_ref() {
        let a = |k: usize| i.args[k].int() as u16;
        match (i.op, eff.as_mut()) {
            (Op::CardEnd, None) => break,
            (Op::List, None) => card.lists.push((i.args[0].int() as u32, a(1))),
            (Op::Material, None) => card.materials.push(i.args[0].int() as u32),
            (Op::Substitute, None) => card.substitute = true,
            (Op::SpecialOnly, None) => card.special_only.push(i.args[0].int() as u32),
            (Op::SummonRule, None) => card.summon_rules.push((a(0), i.args[1].int() as u32)),
            (Op::EffectBegin, None) => {
                eff = Some(EffectScript::default());
                resolution_seen = false;
            }
            (Op::EffectEnd, Some(_)) => {
                if !resolution_seen {
                    return Err("an effect without `resolution`".into());
                }
                card.effects.push(eff.take().expect("matched"));
            }
            (Op::Label, Some(e)) => e.label = Some(match &i.args[0] {
                Arg::Str(s) => s.clone(),
                _ => unreachable!(),
            }),
            (Op::Optional, Some(e)) => e.optional = true,
            (Op::SmartOpponent, Some(e)) => e.smart_opponent = true,
            (Op::Unnegatable, Some(e)) => e.unnegatable = true,
            (Op::EitherPlayer, Some(e)) => e.either_player = true,
            (Op::BothPlayers, Some(e)) => e.both_players = true,
            (Op::Maintenance, Some(e)) => e.maintenance = true,
            (Op::DamageStepToo, Some(e)) => e.damage_step = true,
            (Op::ToOpponent, Some(e)) => e.to_opponent = true,
            (Op::NoZoneNeeded, Some(e)) => e.no_zone_needed = true,
            (Op::IgnoresGraveyardLock, Some(e)) => e.ignores_graveyard_lock = true,
            (Op::CalcBoost, Some(e)) => e.calc_boosts.push((i.args[0].int() as i32, i.args[1].int() as i32, a(2))),
            (Op::Prompt, Some(e)) => e.prompt = Some(match &i.args[0] {
                Arg::Str(s) => s.clone(),
                _ => unreachable!(),
            }),
            (Op::Speed, Some(e)) => e.speed = a(0),
            (Op::From, Some(e)) => e.from = Some(a(0)),
            (Op::During, Some(e)) => e.during = Some([a(0), a(1)]),
            (Op::Limit, Some(e)) => e.limit = a(0),
            (Op::Procedure, Some(e)) => e.procedure = true,
            (Op::Trigger, Some(e)) => e.trigger = Some([a(0), a(1), a(2)]),
            (Op::Condition, Some(e)) => e.conditions.push(a(0)),
            (Op::Requires, Some(e)) => e.requires.push(a(0)),
            (Op::Category, Some(e)) => e.category |= a(0),
            (Op::Coins, Some(e)) => e.coins = a(0),
            (Op::CostFeeds, Some(e)) => e.cost_feeds = true,
            (Op::Raises, Some(e)) => e.raises = a(0),
            (Op::Lasts, Some(e)) => e.lasts = Some([a(0), a(1)]),
            (Op::Continuous, Some(e)) => {
                let n = |k: usize| match i.args[k] {
                    Arg::Int(n) => n as i32,
                    _ => 0,
                };
                e.continuous.push((a(0), a(1), n(2), n(3), n(4)))
            }
            (Op::Gains, Some(e)) => {
                let n = |k: usize| match i.args[k] {
                    Arg::Int(n) => n as i32,
                    _ => 0,
                };
                e.gains.push((n(0), n(1), a(2)))
            }
            (Op::EquipGains, Some(e)) => {
                let n = |k: usize| match i.args[k] {
                    Arg::Int(n) => n as i32,
                    _ => 0,
                };
                e.equip_gains.push((n(0), n(1), a(2)))
            }
            (Op::WinIf, Some(e)) => e.win = Some(a(0)),
            (Op::AttackBan, Some(e)) => e.attack_bans.push((a(0), a(1))),
            (Op::Rule, Some(e)) => e.rules.push((a(0), a(1))),
            (Op::BoostIf, Some(e)) => {
                let n = |k: usize| match i.args[k] {
                    Arg::Int(n) => n as i32,
                    _ => 0,
                };
                e.boost_ifs.push((n(0), n(1), a(2)))
            }
            (Op::BoostIfPer, Some(e)) => {
                let n = |k: usize| match i.args[k] {
                    Arg::Int(n) => n as i32,
                    _ => 0,
                };
                e.boost_if_pers.push((n(0), n(1), a(2), a(3)))
            }
            (Op::Ritual, Some(e)) => e.ritual = Some(i.args[0].int() as u32),
            (Op::Tokens, Some(e)) => e.tokens = Some(i.args[0].int() as u32),
            (Op::Activation, Some(e)) => e.activation = Some(a(0)),
            (Op::Resolution, Some(e)) => {
                e.resolution = a(0);
                resolution_seen = true;
            }
            (op, _) => return Err(format!("`{}` out of place in the header at {}", op.name(), i.at)),
        }
    }
    if eff.is_some() {
        return Err("the header ends inside an effect".into());
    }
    // Every address lands on an instruction.
    let starts: Vec<usize> = instrs.iter().map(|i| i.at).collect();
    for i in &instrs {
        for arg in &i.args {
            if let Arg::Addr(t) = arg
                && !starts.contains(&(*t as usize))
            {
                return Err(format!("`{}` at {} points into the middle of an instruction", i.op.name(), i.at));
            }
        }
    }
    for e in &mut card.effects {
        let mut pos = e.resolution as usize;
        let mut players = 0u16;
        let mut acts_on_player = false;
        let mut attack_too = false;
        use super::op::position as place;
        while let Ok(i) = decode(bytes, &mut pos) {
            match i.op {
                Op::Ret => break,
                Op::GainLp | Op::Damage | Op::Draw => {
                    e.player_target = true;
                    acts_on_player = true;
                }
                Op::Discard => acts_on_player = true,
                Op::Player => players |= i.args[0].int() as u16,
                Op::NormalSummonOrSet => e.summons = true,
                Op::SpecialSummon | Op::SummonTokens => {
                    let at = i.args[usize::from(i.op == Op::SummonTokens)].int() as u16 & 0xFF;
                    if matches!(at, place::DEFENSE | place::SET | place::ATTACK_OR_SET) { e.defense_summon = true } else { attack_too = true }
                }
                Op::SummonAsMonsters => e.defense_summon = true,
                Op::SummonAtStandby if i.args[0].int() & 1 == 1 => e.defense_summon = true,
                _ => {}
            }
        }
        e.defense_summon &= !attack_too;
        let mut targets = false;
        if let Some(a) = e.activation {
            let mut pos = a as usize;
            while let Ok(i) = decode(bytes, &mut pos) {
                match i.op {
                    Op::Ret => break,
                    Op::Target => targets = true,
                    _ => {}
                }
            }
        }
        e.one_player = acts_on_player && !targets && (players == super::op::who::USER || players == super::op::who::OPP);
    }
    Ok(card)
}

/// What the engine keeps of each scripted effect: its trigger, its label,
/// prompt and options, its lasting effects, and where its code is
/// (`EffectDecl::script`). The code itself stays in the `CardScript`.
pub fn shells(card: &crate::card::CardData, script: &CardScript) -> Result<Vec<crate::effects::EffectDecl>, String> {
    use super::op::{continuous, event, limit, position, step, summon, who};
    use crate::card::CardKind;
    use crate::effects::{Continuous, Controller, During, EffectDecl, Lasts, ScriptRef, Trigger};
    // A `who` mask as a controller, from the card's controller's side.
    let controller = |w: u16| match w {
        who::USER => Controller::You,
        who::OPP => Controller::Opponent,
        _ => Controller::Any,
    };
    let mut out = Vec::new();
    for (i, e) in script.effects.iter().enumerate() {
        let mut d = EffectDecl::default();
        d.trigger = match e.trigger {
            // A sigil or curse, which is nowhere on the field.
            Some([ev, w, k]) if card.kind == CardKind::Sigil && ev != event::NORMAL_DRAW => {
                if w == 0 || !super::op::SIGIL_EVENTS.contains(&ev) {
                    return Err(format!("{}: a sigil can't answer event {ev} by {w}", card.name));
                }
                d.event = ev;
                d.event_kinds = k;
                d.whose = controller(w);
                Trigger::Event
            }
            // Its own summon (Senju of the Thousand Hands), of those kinds.
            Some([ev, 0, kinds]) if ev == event::SUMMONED => {
                d.summon_kinds = kinds;
                Trigger::Summoned
            }
            Some([ev, w, kinds]) if ev == event::SUMMONED => {
                d.whose = controller(w);
                // Only some kinds of summon (Trap Hole: Normal and Flip).
                d.special_summon = if kinds & summon::SPECIAL == 0 {
                    Some(false)
                } else if kinds == summon::SPECIAL {
                    Some(true)
                } else {
                    None
                };
                Trigger::MonsterSummoned
            }
            Some([ev, _, _]) if ev == event::FLIPPED => Trigger::Flip,
            Some([ev, _, _]) if ev == event::ATTACKED => Trigger::Attacked,
            Some([ev, _, _]) if ev == event::ATTACKED_FACE_DOWN => Trigger::AttackedFaceDown,
            Some([ev, _, _]) if ev == event::BATTLE_DESTROYING => Trigger::BattleDestroying,
            Some([ev, _, _]) if ev == event::DAMAGE_STEP_END => Trigger::DamageStepEnd,
            Some([ev, _, _]) if ev == event::NORMAL_DRAW => Trigger::NormalDraw,
            Some([ev, _, _]) if ev == event::DAMAGE_CALCULATION => Trigger::DamageCalcStart,
            Some([ev, _, _]) if ev == event::TRIBUTED_FOR_SUMMON => Trigger::TributedForSummon,
            Some([ev, _, 1]) if ev == event::BATTLED => Trigger::EquippedBattled,
            Some([ev, _, _]) if ev == event::BATTLED => Trigger::AfterDamageCalc,
            Some([ev, _, _]) if ev == event::ATTACKED_MONSTER => Trigger::AfterAttacking,
            Some([ev, 0, _]) if ev == event::DESTROYED_BY_BATTLE => Trigger::DestroyedByBattle,
            // This card destroyed by anything (`destroyed(this)`).
            Some([ev, 0, _]) if ev == event::DESTROYED => Trigger::Destroyed,
            Some([ev, w, _]) if ev == event::SUMMONED_FROM_GRAVE => {
                d.whose = controller(w);
                Trigger::SummonedFromGrave
            }
            // Any monster its controller controls (Robbin' Goblin).
            Some([ev, w, 1]) if ev == event::BATTLE_DAMAGE && w == who::OPP => Trigger::AnyBattleDamage,
            Some([ev, w, _]) if ev == event::BATTLE_DAMAGE && w == who::OPP => Trigger::BattleDamage,
            // A face-up Spell/Trap's (`from: field;`): a trigger.
            Some([ev, w, _]) if ev == event::ATTACK_DECLARED && w == who::OPP && e.from == Some(super::op::FROM_FIELD) && card.kind != CardKind::Monster => {
                Trigger::OpponentAttackFaceUp
            }
            Some([ev, w, _]) if ev == event::ATTACK_DECLARED && w == who::OPP => Trigger::OpponentAttack,
            Some([ev, w, _]) if ev == event::ATTACK_DECLARED && w == who::USER | who::OPP => {
                d.any_attacker = true;
                Trigger::OpponentAttack
            }
            Some([ev, 0, _]) if ev == event::ATTACK_DECLARED => Trigger::Declares,
            Some([ev, _, to]) if ev == event::POSITION_CHANGED && to == super::op::position::ATTACK => Trigger::ChangedToAttack,
            Some([ev, _, _]) if ev == event::POSITION_CHANGED => Trigger::ChangedToDefense,
            Some([ev, w, _]) if ev == event::ACTIVATED => {
                d.whose = controller(w);
                Trigger::OpponentActivates
            }
            Some([ev, _, _]) if ev == event::EQUIPPED_DESTROYS => Trigger::EquippedDestroys,
            Some([ev, _, _]) if ev == event::EQUIPPED_DAMAGE => Trigger::EquippedDamage,
            Some([ev, w, _]) if ev == event::EFFECT_DAMAGE => {
                d.whose = controller(w);
                Trigger::EffectDamage
            }
            Some([ev, w, _]) if ev == event::MONSTERS_TO_GRAVEYARD => {
                d.whose = controller(w);
                Trigger::MonstersToGrave
            }
            Some([ev, w, _]) if ev == event::MONSTERS_LEFT_FIELD => {
                d.whose = controller(w);
                Trigger::MonstersLeftField
            }
            Some([ev, w, _]) if ev == event::TRAP_MONSTER_BATTLED => {
                d.whose = controller(w);
                Trigger::TrapMonsterBattled
            }
            Some([ev, _, _]) if ev == event::CARDS_BANISHED => Trigger::CardsBanished,
            Some([ev, _, _]) if ev == event::DAMAGE_STEP_END_ATTACKED => Trigger::DamageStepEndAttacked,
            Some([ev, _, _]) if ev == event::SPELL_RESOLVED => Trigger::SpellResolved,
            Some([ev, _, _]) if ev == event::SPELL_COUNTED => Trigger::SpellCounted,
            Some([ev, 0, 1]) if ev == event::DESTROYED_TO_GRAVEYARD => Trigger::DestroyedToGraveByEffect,
            Some([ev, 0, _]) if ev == event::DESTROYED_TO_GRAVEYARD => Trigger::DestroyedToGrave,
            Some([ev, w, by_effect]) if ev == event::DESTROYED_TO_GRAVEYARD => {
                d.whose = controller(w);
                d.not_by_battle = by_effect == 1;
                // A Quick Effect from the hand answers it in the window it
                // opens (Desrook Archfiend), as a Set Trap does (Soul Rope);
                // a face-up card triggers.
                if e.speed >= 2 || card.kind == CardKind::Trap && e.from.is_none() {
                    d.event = ev;
                    Trigger::Happened
                } else {
                    Trigger::MonsterDestroyed
                }
            }
            Some([ev, w, _]) if ev == event::WOULD_BE_SUMMONED => {
                d.whose = controller(w);
                Trigger::WouldSummon
            }
            Some([ev, w, _]) if ev == event::CARD_ACTIVATED => {
                d.whose = controller(w);
                Trigger::CardActivated
            }
            // From anywhere (Sword of Deep-Seated), or from the field only
            // (Sangan).
            Some([ev, _, 1]) if ev == event::SENT_TO_GRAVEYARD => Trigger::SentToGrave,
            Some([ev, _, 2]) if ev == event::SENT_TO_GRAVEYARD => Trigger::MilledByOpp,
            Some([ev, _, 4]) if ev == event::SENT_TO_GRAVEYARD => Trigger::HandOrDeckByOpp,
            Some([ev, _, 5]) if ev == event::SENT_TO_GRAVEYARD => Trigger::HandByOpp,
            Some([ev, _, 6]) if ev == event::SENT_TO_GRAVEYARD => Trigger::HandToGrave,
            Some([ev, _, 3]) if ev == event::SENT_TO_GRAVEYARD => Trigger::MonsterZoneToGrave,
            Some([ev, _, _]) if ev == event::TURNED_FACE_UP => Trigger::TurnedFaceUp,
            Some([ev, _, _]) if ev == event::DEFEATS => Trigger::Defeats,
            Some([ev, _, _]) if ev == event::ATTACKS_FACE_DOWN => Trigger::AttacksFaceDown,
            Some([ev, _, _]) if ev == event::DESTROYED_WHILE_SET => Trigger::DestroyedWhileSet,
            Some([ev, _, _]) if ev == event::DAMAGE_STEP_END_FLIPPED => Trigger::DamageStepEndFlipped,
            Some([ev, _, _]) if ev == event::DAMAGE_STEP_END_BATTLED => Trigger::DamageStepEndBattled,
            Some([ev, _, _]) if ev == event::ATTACKS_DEFENSE => Trigger::AttacksDefense,
            Some([ev, _, _]) if ev == event::ATTACKS_FACE_UP_DEFENSE => Trigger::AttacksFaceUpDefense,
            Some([ev, _, _]) if ev == event::BECOMES_FACE_UP => Trigger::BecomesFaceUp,
            Some([ev, _, _]) if ev == event::ANY_PLAYER_BATTLE_DAMAGE => Trigger::AnyPlayerBattleDamage,
            Some([ev, _, _]) if ev == event::DRAWN => Trigger::Drawn,
            Some([ev, _, _]) if ev == event::ADDED_FROM_DECK => Trigger::AddedFromDeck,
            Some([ev, 0, _]) if ev == event::RETURNED_TO_DECK => Trigger::ReturnedToDeck,
            Some([ev, 0, _]) if ev == event::LEFT_FIELD => Trigger::LeftField,
            Some([ev, 0, _]) if ev == event::DESTROYED_WHILE_EQUIPPED => Trigger::DestroyedWhileEquipped,
            Some([ev, 0, _]) if ev == event::EQUIPPED_RETURNED => Trigger::EquippedReturned,
            Some([ev, 0, _]) if ev == event::BANISHED_SELF => Trigger::BanishedSelf,
            Some([ev, 0, _]) if ev == event::EQUIPPED_DIED_BY_BATTLE => Trigger::EquippedDiedByBattle,
            Some([ev, 0, _]) if ev == event::EQUIPPED_DIED => Trigger::EquippedDied,
            Some([ev, w, _]) if ev == event::MONSTER_RETURNED => {
                d.whose = controller(w);
                Trigger::MonsterReturned
            }
            Some([ev, w, _]) if ev == event::EQUIP_CARD_EQUIPPED => {
                d.whose = controller(w);
                Trigger::EquipCardEquipped
            }
            Some([ev, w, _]) if ev == event::EQUIP_CARD_LEFT => {
                d.whose = controller(w);
                Trigger::EquipCardLeft
            }
            // A Trap's activation answers it (a happening); afterwards,
            // face-up, each discard.
            Some([ev, w, k]) if ev == event::HAND_DISCARD && i > 0 => {
                d.whose = controller(w);
                d.event_by = controller(k);
                Trigger::Discards
            }
            // What a Set Trap answers once the duel is open again (Numinous
            // Healer, Michizure, Gust, Shadow of Eyes).
            // A Set Trap's activation on a draw (Appropriate).
            Some([ev, w, k]) if [event::TOOK_DAMAGE, event::DIRECT_DAMAGE, event::TO_GRAVEYARD, event::DESTROYED, event::SET, event::RETURNED, event::HAND_DISCARD, event::DESTROYED_BY_BATTLE, event::MONSTER_TO_DEFENSE, event::COUNTER_NEGATED].contains(&ev)
                || ev == event::EQUIPPED && w != 0
                || ev == event::DREW && card.kind == CardKind::Trap && i == 0 =>
            {
                // A Spell activated in answer is a Quick-Play (Sebek's
                // Blessing): a Normal Spell can't answer anything.
                if card.kind == CardKind::Spell && i == 0 && e.speed < 2 {
                    return Err(format!("{}: a Spell answering a `when(...)` needs `speed: quick;`", card.name));
                }
                d.event = ev;
                d.whose = controller(w);
                // `from = field`; for a draw, `outside = draw_phase`.
                d.from_field = (ev == event::TO_GRAVEYARD || ev == event::DREW) && k == 1;
                d.normal_draw_only = ev == event::DREW && k == 2;
                d.event_by = if ev == event::DESTROYED || ev == event::RETURNED { controller(k) } else { Controller::Any };
                Trigger::Happened
            }
            Some([ev, _, by]) if ev == event::DISCARDED => {
                d.event_by = controller(by);
                Trigger::Discarded
            }
            Some([ev, _, _]) if ev == event::CONTROL_CHANGED => Trigger::ControlChanged,
            Some([ev, w, k]) if ev == event::DREW => {
                d.whose = controller(w);
                d.from_field = k == 1;
                Trigger::Drew
            }
            Some([ev, _, _]) if ev == event::EQUIPPED => Trigger::Equipped,
            Some([ev, _, _]) if ev == event::SENT_TO_GRAVEYARD => Trigger::LeftFieldToGrave,
            Some([ev, w, _]) => return Err(format!("{}: the engine has no trigger for event {ev} by {w} yet", card.name)),
            None if e.procedure => Trigger::Procedure,
            None if e.from == Some(super::op::FROM_GRANTED) => Trigger::Granted,
            None if e.from == Some(super::op::FROM_LATER) => Trigger::Later,
            None if e.from == Some(super::op::FROM_REGISTERED) => Trigger::Registered,
            // ... a Quick Effect of it (`speed: quick;`: Ultimate Offering).
            None if e.from == Some(super::op::FROM_FIELD) && card.kind != CardKind::Monster && e.speed >= 2 => Trigger::Quick,
            // A face-up Spell/Trap's effect there (`from: field;`).
            None if e.from == Some(super::op::FROM_FIELD) && card.kind != CardKind::Monster => Trigger::Ignition,
            // A Spell activated only in that Standby Phase (Curse of Fiend).
            None if card.kind == CardKind::Spell && i == 0 && e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::STANDBY_PHASE) => {
                Trigger::Activate
            }
            // `during(phase(<whose>, standby_phase))` without `speed: quick`:
            // a trigger as that Standby Phase starts (Blast Juggler).
            None if e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::STANDBY_PHASE) => Trigger::Standby,
            // ... or as that End Phase starts (Mushroom Man #2).
            None if e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::END_PHASE) => Trigger::EndPhase,
            None if e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::BATTLE_PHASE_END) => Trigger::BattleEnd,
            None if e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::BATTLE_PHASE_START) => Trigger::BattleStart,
            None if e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::MAIN_PHASE_1_START) => Trigger::MainStart,
            None if e.speed < 2 && e.during.is_some_and(|[s, _]| s == step::DRAW_PHASE) => Trigger::DrawPhase,
            // A monster's lasting effect, with nothing to activate (Mystic
            // Lamp's direct attacks), or a sigil's.
            None if matches!(card.kind, CardKind::Monster | CardKind::Sigil)
                && (!e.continuous.is_empty()
                    || !e.gains.is_empty()
                    || e.win.is_some()
                    || !e.attack_bans.is_empty()
                    || !e.boost_ifs.is_empty()
                    || !e.boost_if_pers.is_empty()
                    || !e.calc_boosts.is_empty()
                    || !e.rules.is_empty())
                && e.activation.is_none()
                && script_is_empty(script, e.resolution) =>
            {
                Trigger::Continuous
            }
            // No condition: the card's activation, or an ignition effect (rule `no-condition-is-ignition`).
            None => match card.kind {
                CardKind::Spell if e.speed >= 2 => Trigger::Quick,
                CardKind::Spell => Trigger::Activate,
                CardKind::Trap => Trigger::Quick,
                _ if e.speed >= 2 => Trigger::Quick,
                _ => Trigger::Ignition,
            },
        };
        // Without it, a Quick-Play Spell would play as a Normal Spell.
        if d.trigger == Trigger::Activate && card.subtypes.contains(&crate::card::Subtype::QuickPlay) {
            return Err(format!("{}: a Quick-Play Spell's activation needs `speed: quick;`", card.name));
        }
        if let Some([n, w]) = e.lasts {
            d.lasts = Some(Lasts { end_phases: n as u32, of: controller(w) });
        }
        for &(kind, w, r, x, y) in &e.continuous {
            let races = r;
            let races: Vec<String> =
                crate::effects::RACES.iter().enumerate().filter(|(i, _)| races >> i & 1 == 1).map(|(_, r)| r.to_string()).collect();
            d.continuous.push(match kind {
                continuous::CANNOT_ATTACK => Continuous::CannotAttack { who: controller(w) },
                continuous::REDO_COIN_TOSS => Continuous::RedoCoinToss,
                continuous::DECK_TOP_REVEALED => Continuous::DeckTopRevealed,
                continuous::GAINS_BECOME_DAMAGE => Continuous::GainsBecomeDamage { who: controller(w) },
                continuous::BOOST => Continuous::Boost { races, atk: x, def: y },
                continuous::BOOST_ATTRIBUTE => Continuous::BoostAttribute {
                    // The same bits, read as Attributes.
                    attributes: crate::effects::ATTRIBUTES.iter().enumerate().filter(|(k, _)| r >> k & 1 == 1).map(|(_, a)| a.to_string()).collect(),
                    atk: x,
                    def: y,
                },
                continuous::LOCK_POSITION => Continuous::LockPosition {
                    race: races.into_iter().next().unwrap_or_default(),
                    defense: x as u16 != position::ATTACK,
                },
                continuous::DIRECT_ATTACK => Continuous::DirectAttack,
                continuous::ATTACK_IN_DEFENSE => Continuous::AttackInDefense,
                continuous::ATTACK_HALF_TARGET => Continuous::EquippedAttackHalfTarget,
                continuous::CANNOT_ATTACK_EQUIPPED => Continuous::EquippedCannotAttack,
                continuous::ONLY_ATTACKED_EQUIPPED => Continuous::OnlyAttackedEquipped,
                continuous::ATTACK_TRIBUTE => Continuous::AttackTribute,
                continuous::ATTACK_COST => Continuous::AttackCost { lp: x },
                continuous::PIERCING => Continuous::Piercing,
                continuous::ATTACK_COST_ALL => Continuous::AttackCostAll { who: controller(w), lp: x },
                continuous::ATTACK_MILL => Continuous::AttackMill { who: controller(w), n: x },
                continuous::PIERCING_EQUIPPED => Continuous::EquippedPiercing,
                continuous::LOCK_POSITION_EQUIPPED => Continuous::EquippedLockPosition,
                continuous::ATTACKS => Continuous::Attacks { n: x },
                continuous::ATTACKS_PER_EQUIP => Continuous::AttacksPerEquip,
                continuous::NO_SETS => Continuous::NoSets,
                continuous::BANISH_INSTEAD => Continuous::BanishInstead,
                continuous::REVEAL_HAND => Continuous::RevealHand { whose: controller(w) },
                continuous::REVEAL_HAND_TURN => Continuous::RevealTurnHand,
                continuous::BATTLE_SUBSTITUTE => Continuous::BattleSubstitute,
                continuous::REFLECT_BATTLE_DAMAGE => Continuous::ReflectBattleDamage,
                continuous::RACE_DECLARED => Continuous::RaceDeclared,
                continuous::LP_SCALED_ATK => Continuous::EquippedLpScaledAtk,
                continuous::GRAVE_DAMAGE => Continuous::GraveDamage { n: x, monsters: false },
                continuous::MONSTER_GRAVE_DAMAGE => Continuous::GraveDamage { n: x, monsters: true },
                continuous::SPELL_ACTIVATION_DAMAGE => Continuous::SpellActivationDamage { n: x },
                continuous::TRAP_ACTIVATION_DAMAGE => Continuous::TrapActivationDamage { n: x },
                continuous::ALL_ATTRIBUTES_DECLARED => Continuous::AllAttributesDeclared,
                continuous::OPPONENT_HAND_LIMIT => Continuous::OpponentHandLimit { n: x },
                continuous::FEWER_TRIBUTES => Continuous::FewerTributes { n: x as u8, atk: y },
                continuous::HALVE_ATTACKERS => Continuous::HalveAttackers,
                continuous::HAND_COST => Continuous::HandCost { n: x },
                continuous::UNIQUE_NAMES => Continuous::UniqueNames,
                continuous::TOON => Continuous::Toon { world: x as u32 },
                continuous::PARASITE => Continuous::Parasite,
                continuous::EVERYWHERE => Continuous::Everywhere { whose: controller(w), kind: r, what: x, main_only: y != 0 },
                continuous::RACE_SIDE => Continuous::RaceSide { race: x as u16 },
                continuous::SPELLS_SET_FIRST => Continuous::SpellsSetFirst,
                continuous::NO_TRIBUTES => Continuous::NoTributes,
                continuous::NO_SPECIAL_SUMMONS => Continuous::NoSpecialSummons,
                continuous::NO_SUMMONS => Continuous::NoSummons,
                continuous::NO_DIRECT_ATTACK => Continuous::NoDirectAttack,
                continuous::ONE_ATTACKER => Continuous::OneAttacker,
                continuous::NO_TRIBUTE_ALONE => Continuous::NoTributeAlone,
                continuous::NO_TRIBUTE_SUMMON => Continuous::NoTributeSummon,
                continuous::NO_EXTRA_DECK_SUMMONS => Continuous::NoExtraDeckSummons,
                continuous::GEMINI => Continuous::Gemini,
                continuous::JUDGES_OPPONENT_EFFECTS => Continuous::JudgesOpponentEffects,
                continuous::AFTER_COIN_EFFECTS => Continuous::AfterCoinEffects,
                continuous::CALLS_ONE_COIN_MONSTER_EFFECTS => Continuous::CallsOneCoinMonsterEffects,
                continuous::SETS_DESTROYED_TRAP_MONSTERS => Continuous::SetsDestroyedTrapMonsters,
                continuous::BORROWS_GRAVEYARD_TRAP => Continuous::BorrowsGraveyardTrap,
                continuous::INDESTRUCTIBLE_ONCE_PER_TURN => Continuous::IndestructibleOncePerTurn,
                continuous::NO_GRAVE_BANISH => Continuous::NoGraveBanish { who: controller(w) },
                continuous::NO_HAND_LIMIT => Continuous::NoHandLimit,
                continuous::PLAYERS_RULE => Continuous::PlayersRule { kind: r, n: x },
                continuous::TIMES => Continuous::Times { who: controller(w), kind: r, num: x, den: y.max(1) },
                continuous::LP_RULE => Continuous::LpRule { who: controller(w), kind: r, n: x, more: y },
                continuous::GAIN_DAMAGE => Continuous::GainDamage { n: x },
                continuous::ATTRIBUTE_DECLARED => Continuous::AttributeDeclared,
                continuous::SUMMONS_ONLY => Continuous::SummonsOnly { card: x as u32 },
                continuous::HALVE_DEF_AGAINST => Continuous::HalveDefAgainst {
                    // The same bits, read as Attributes.
                    attributes: crate::effects::ATTRIBUTES.iter().enumerate().filter(|(k, _)| r >> k & 1 == 1).map(|(_, a)| a.to_string()).collect(),
                },
                continuous::GAINS_PER_SPELL => Continuous::GainsPerSpell { atk: x },
                continuous::FIELD_TREATED_AS => Continuous::FieldTreatedAs { card: x as u32 },
                continuous::NAME_BECOMES => Continuous::NameBecomes { card: x as u32 },
                continuous::TRAP_SAME_TURN => Continuous::TrapSameTurn,
                continuous::DESTROYED_WITH => Continuous::DestroyedWith { card: x as u32 },
                continuous::ORIGINAL_STATS => Continuous::OriginalStats { atk: x, def: y },
                continuous::ATTACKS_EQUIPPED => Continuous::EquippedAttacks { n: x },
                continuous::BATTLE_DAMAGE_BECOMES => Continuous::EquippedBattleDamage { n: x },
                continuous::SPELL_COUNTERS => Continuous::SpellCounters { max: x.max(0) as u32, per_spell: y != 0 },
                k => return Err(format!("{}: unknown lasting effect {k}", card.name)),
            });
        }
        d.from_hand = e.from == Some(0);
        d.from_deck = e.from == Some(1);
        d.from_extra = e.from == Some(super::op::FROM_EXTRA);
        d.from_union = e.from == Some(super::op::FROM_UNION);
        d.from_banished = e.from == Some(super::op::FROM_BANISHED);
        d.damage_step_too = e.damage_step;
        d.to_opponent = e.to_opponent;
        d.ignores_graveyard_lock = e.ignores_graveyard_lock;
        d.once_as_union = e.limit == limit::ONCE_PER_TURN_AS_UNION;
        for &(atk, def, pred) in &e.calc_boosts {
            d.continuous.push(Continuous::CalcBoost { atk, def, pred });
        }
        if let Some([s, w]) = e.during {
            d.during = Some(During { damage_calculation: s == step::DAMAGE_CALCULATION, whose: controller(w) });
        }
        for &(atk, def, per) in &e.gains {
            d.continuous.push(if atk == i32::MIN { Continuous::AtkBecomes { per } } else { Continuous::Gains { atk, def, per } });
        }
        for &(atk, def, per) in &e.equip_gains {
            d.continuous.push(Continuous::EquippedGains { atk, def, per });
        }
        for &(w, pred) in &e.attack_bans {
            d.continuous.push(Continuous::CannotAttackIf { who: if w == 0 { Controller::Any } else { controller(w) }, pred });
        }
        for &(atk, def, pred) in &e.boost_ifs {
            d.continuous.push(Continuous::BoostIf { atk, def, pred });
        }
        for &(atk, def, pred, per) in &e.boost_if_pers {
            d.continuous.push(Continuous::BoostIfPer { atk, def, pred, per });
        }
        for &(kind, pred) in &e.rules {
            d.continuous.push(Continuous::Rule { kind, pred });
        }
        d.once_while_face_up = e.limit == limit::ONCE_WHILE_FACE_UP;
        d.once_per_turn_by_name = e.limit == limit::ONCE_PER_TURN_BY_NAME;
        d.once_per_turn = e.limit == limit::ONCE_PER_TURN;
        d.once_per_duel = e.limit == limit::ONCE_PER_DUEL;
        d.twice_per_turn = e.limit == limit::TWICE_PER_TURN;
        d.optional = e.optional;
        d.smart_opponent = e.smart_opponent;
        d.unnegatable = e.unnegatable;
        d.either_player = e.either_player;
        d.both_players = e.both_players;
        d.maintenance = e.maintenance;
        d.once_per_chain = e.limit == limit::ONCE_PER_CHAIN;
        d.once_per_duel_by_name = e.limit == limit::ONCE_PER_DUEL_BY_NAME;
        d.once_per_battle = e.limit == limit::ONCE_PER_BATTLE;
        d.ask = e.prompt.clone();
        d.player_target = e.player_target;
        d.one_player = e.one_player;
        d.summons = e.summons;
        // A monster's `procedure: true; from: field;` is its Gemini Summon.
        d.field_effect = e.from == Some(super::op::FROM_FIELD) && (card.kind != CardKind::Monster || e.procedure);
        d.face_down_too = e.from == Some(super::op::FROM_FACE_DOWN) && card.kind == CardKind::Monster;
        d.from_grave = e.from == Some(super::op::FROM_GRAVE);
        d.script = ScriptRef { effect: i as u16, category: e.category };
        out.push(d);
    }
    Ok(out)
}

/// Whether the code at `at` does nothing (it returns at once).
fn script_is_empty(script: &CardScript, at: u16) -> bool {
    let mut pos = at as usize;
    matches!(decode(&script.bytes, &mut pos), Ok(Instr { op: Op::Ret, .. }))
}
