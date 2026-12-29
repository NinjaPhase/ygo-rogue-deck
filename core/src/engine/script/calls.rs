//! The functions `Op::Query` and `Op::Act` name (`op::calls`), the tests
//! that came with them, and what an activated link would do when it
//! resolves (`would_discard`, `would_damage`, Necrovalley).

use super::*;
use crate::script::op::{SELECT_OPTIONAL, calls, card_test};

/// What a link's resolution does, run without doing it.
#[derive(Debug, Clone, Copy, Default)]
struct Trace {
    /// Who discards.
    discards: [bool; 2],
    /// Who takes effect damage.
    damages: [bool; 2],
    /// It moves a card in a GY `graveyard_locked` holds for.
    grave: bool,
    /// Who draws (Protector of the Sanctuary).
    draws: [bool; 2],
    /// It adds a card to a hand that can't be added to it (Mulligan's
    /// Offer, Ashen Droll).
    barred_add: bool,
    /// It does something other than draw (Muko).
    other: bool,
}

/// The ways a link's resolution is traced: every answer, coin and die
/// result shows up in some of them.
const TRACES: i32 = 8;

fn as_cards(v: Option<Value>) -> Vec<CardRef> {
    match v {
        Some(Value::Cards(c)) => c,
        _ => Vec::new(),
    }
}

/// `FieldCard::used_turn`'s mark for the effect a sigil gives a monster (Jin
/// Trio), whose own effects are numbered from 0.
const GIFT: u16 = u16::MAX;

fn as_int(v: Option<Value>) -> i32 {
    match v {
        Some(Value::Int(n)) => n,
        _ => 0,
    }
}

fn as_players(v: Option<Value>) -> Vec<PlayerId> {
    match v {
        Some(Value::Players(p)) => p,
        _ => Vec::new(),
    }
}

impl Duel {
    /// Run the resolution of `link` without doing anything: way `k` of
    /// [`TRACES`] answers each question, coin and die its own way.
    fn trace_link(&self, link: &Link, k: i32) -> Trace {
        let Some(eff) = self.link_effect(link) else { return Trace::default() };
        let Some((s, i)) = self.script_of(eff, link.card) else { return Trace::default() };
        let picks: Vec<CardRef> = link.targets.iter().map(|(r, _, _)| *r).collect();
        self.trace_run(&s, i, &Env::of_link(link), link.source, &picks, Some(link), k)
    }

    /// [`Duel::trace_link`] of effect `i` of `s`, used from `source` with
    /// `picks` as its targets; `link`: its link on the chain, if it has
    /// one (its targets are found again from it).
    #[allow(clippy::too_many_arguments)]
    fn trace_run(&self, s: &CardScript, i: usize, env: &Env, source: CardRef, picks: &[CardRef], link: Option<&Link>, k: i32) -> Trace {
        let mut out = Trace::default();
        let env = *env;
        let mut st = match self.script_plan(s, &s.effects[i], &env, source, picks, true) {
            Plan::Done(st) => st,
            _ => VmState::default(),
        };
        if let Some(link) = link {
            self.follow_targets(link, &mut st);
        }
        st.stack.clear();
        st.pc = s.effects[i].resolution as usize;
        // What was chosen as it was activated (Don Zaloog).
        st.declared = env.declared.map(i32::from);
        let mut drew = [false; 2];
        // A bound on the steps (the code has no loops; this is a guard).
        for _ in 0..10_000 {
            let i = match self.vm_step(&s.bytes, &mut st, &env) {
                Ok(Step::Next) => continue,
                Ok(Step::Action(i)) => i,
                _ => break,
            };
            let mut pos = i.at;
            let _ = decode(&s.bytes, &mut pos);
            st.pc = pos;
            let locked = |c: &[CardRef]| c.iter().any(|r| r.loc == Location::Grave && self.grave_locked(r.player));
            match i.op {
                Op::Damage => {
                    out.other = true;
                    let n = as_int(st.stack.pop());
                    for p in as_players(st.stack.pop()) {
                        out.damages[p] |= n > 0;
                    }
                }
                Op::Discard => {
                    out.other = true;
                    let c = as_cards(st.stack.pop());
                    for r in c.iter().filter(|r| r.loc == Location::Hand) {
                        out.discards[r.player] = true;
                    }
                    // From cards it draws first (Graceful Charity with an
                    // empty hand).
                    if c.is_empty() {
                        for p in 0..2 {
                            out.discards[p] |= drew[p];
                        }
                    }
                    st.stack.push(Value::Cards(c));
                }
                Op::Draw => {
                    let n = as_int(st.stack.pop());
                    for p in as_players(st.stack.pop()) {
                        drew[p] |= n > 0;
                        out.draws[p] |= n > 0;
                    }
                    st.stack.push(Value::Cards(Vec::new()));
                }
                // As many as it takes, not from a locked GY while there are
                // others.
                Op::Select | Op::Random => {
                    if i.op == Op::Select && i.args[0].int() as u16 & SELECT_OPTIONAL != 0 {
                        st.stack.pop();
                    }
                    let n = as_int(st.stack.pop()).max(0) as usize;
                    let mut c = as_cards(st.stack.pop());
                    c.sort_by_key(|&r| (locked(&[r]), !is_field(r.loc) && self.cannot_add(r)));
                    c.truncate(n);
                    st.stack.push(Value::Cards(c));
                }
                Op::Destroy | Op::SendToGraveyard | Op::Tribute | Op::ReturnToHand => {
                    out.other = true;
                    let c = as_cards(st.stack.pop());
                    st.stack.push(Value::Cards(c));
                }
                Op::SpecialSummon | Op::AddToHand | Op::ToDeck | Op::ToDeckTop | Op::ToOppDeck | Op::Borrow | Op::PlaceFaceUp | Op::Banish | Op::SetCard | Op::SummonAsMonsters => {
                    out.other = true;
                    let c = as_cards(st.stack.pop());
                    out.grave |= locked(&c);
                    out.barred_add |= i.op == Op::AddToHand && c.iter().any(|&r| !is_field(r.loc) && self.cannot_add(r));
                    st.stack.push(Value::Cards(c));
                }
                Op::ToDeckBottom | Op::SummonAtStandby => {
                    out.other = true;
                    out.grave |= locked(&as_cards(st.stack.pop()));
                }
                // Exchange of the Spirit: every card in both GYs.
                Op::SwapDeckGrave => {
                    out.other = true;
                    out.grave |= self.grave_locked(0) || self.grave_locked(1);
                }
                Op::BanishUntil => {
                    out.other = true;
                    st.stack.pop();
                    st.stack.pop();
                    let c = as_cards(st.stack.pop());
                    out.grave |= locked(&c);
                    st.stack.push(Value::Cards(c));
                }
                Op::EquipMonster => {
                    out.other = true;
                    for _ in 0..3 {
                        st.stack.pop();
                    }
                    let c = as_cards(st.stack.pop());
                    out.grave |= locked(&c);
                    st.stack.push(Value::Cards(c));
                }
                Op::Ask | Op::AskOpp => st.stack.push(Value::Int(k & 1)),
                Op::CallCoin => st.stack.push(Value::Int(k >> 1 & 1)),
                Op::TossCoins => {
                    let n = as_int(st.stack.pop());
                    st.stack.push(Value::Int(if k >> 1 & 1 == 1 { n } else { 0 }));
                }
                Op::RollDie | Op::RollDieByOpp => {
                    st.rolled = k % 6 + 1;
                    st.stack.push(Value::Int(st.rolled));
                }
                Op::ChoosePlayer => st.stack.push(Value::Players(vec![if k & 1 == 1 { env.me } else { opponent(env.me) }])),
                Op::Declare if i.args[0].int() as u16 == crate::script::op::declare::OPTION => {
                    let n = match &i.args[1] {
                        crate::script::load::Arg::Str(q) => q.split('|').count() as i32,
                        _ => 1,
                    };
                    st.stack.push(Value::Int(k % n.max(1)));
                }
                // Picks and choices do nothing themselves.
                Op::Declare | Op::Target => {
                    self.plan_skip(&i, &mut st, &env);
                }
                _ => {
                    out.other = true;
                    self.plan_skip(&i, &mut st, &env);
                }
            }
        }
        out
    }

    /// The link the card at `event` has on the chain.
    fn link_answered(&self, event: Option<CardRef>) -> Option<&Link> {
        let at = event?;
        self.chain.iter().rev().find(|l| l.source == at && self.link_in_place(l))
    }

    /// Whether effect `eff` of the card at `source`, activated by `me`
    /// with `picks` as its targets, surely makes a player draw who can't
    /// draw now (Protector of the Sanctuary), or adds a card to a hand that
    /// can't be: then it can't be activated.
    pub(in crate::engine) fn activation_draw_barred(&self, eff: &EffectDecl, me: PlayerId, source: CardRef, trigger_card: Option<CardRef>, picks: &[CardRef]) -> bool {
        let barred = [self.draw_barred(0), self.draw_barred(1)];
        let adding = (0..2).any(|p| self.only_draws(p) || self.only_normal_draws(p));
        if !barred.contains(&true) && !adding {
            return false;
        }
        let Some(id) = self.card_at(source) else { return false };
        let Some((s, i)) = self.script_of(eff, id) else { return false };
        let env = Env::of(me, Some(source), trigger_card);
        (0..TRACES).all(|k| {
            let t = self.trace_run(&s, i, &env, source, picks, None, k);
            t.barred_add || (0..2).any(|p| barred[p] && t.draws[p])
        })
    }

    /// Whether the resolution of `link` is negated by `graveyard_locked`
    /// (Necrovalley): it would move a card in a GY it holds for.
    pub(in crate::engine) fn grave_lock_negates(&self, link: &Link, eff: &EffectDecl) -> bool {
        !eff.ignores_graveyard_lock && (self.grave_locked(0) || self.grave_locked(1)) && (0..TRACES).any(|k| self.trace_link(link, k).grave)
    }

    /// Whether the card at `this`'s `this_turn(...)` filter at `addr` (of
    /// the script of `card`, used by `me`) holds for the card at `it`.
    pub(in crate::engine) fn turn_pred(&self, me: PlayerId, card: CardId, addr: u16, it: CardRef) -> bool {
        let Some(s) = self.db.script(card) else { return false };
        let env = Env { it: Some(it), ..Env::of(me, None, None) };
        self.vm_pred(&s.bytes, addr as usize, &env).unwrap_or(false)
    }

    /// The monster at `r` can't be placed on `env.me`'s field now (Kaiser
    /// Colosseum, Gravekeeper's Chief, Rivalry of Warlords), and the card
    /// asking has no cost that could make room for it.
    pub(super) fn placing_banned(&self, env: &Env, r: CardRef) -> bool {
        self.caged(r)
            || r.loc != Location::Monster && self.card_at(r).is_some_and(|id| self.only_rides(env.me, id))
            || !env.costing
            && r.loc != Location::Monster
            && self.card_at(r).is_some_and(|id| self.cannot_place(env.me, id, true, &[]))
            && !env.this.and_then(|t| self.card_at(t)).and_then(|id| self.db.script(id)).is_some_and(|s| {
                s.effects.iter().filter_map(|e| e.activation).any(|a| self.cost_frees_zone(&s.bytes, a as usize, env))
            })
    }

    /// The tests of `op::TESTS` from `union` on.
    pub(super) fn vm_is_more(&self, r: CardRef, test: u16, env: &Env) -> bool {
        let data = self.card_seen(r).and_then(|id| self.card(id));
        match test {
            card_test::UNION => data.is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Union)),
            card_test::UNION_EQUIPPED => self.field_card(r).is_some_and(|f| r.loc == Location::SpellTrap && f.union == crate::state::UNION_OWN && f.equipped_to.is_some()),
            card_test::DIED_IN_BATTLE => r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.lasting.died_in_battle.iter().any(|&(d, _)| d == t)),
            card_test::NORMAL_SUMMONABLE => data.is_some_and(|c| c.is_monster() && c.can_normal_summon()) && self.card_at(r).is_some_and(|id| !self.special_only(id)),
            card_test::EXTRA_SUMMONABLE => {
                use crate::script::op::summon_rule::{FUSION_ONLY, MATERIALS_ONLY};
                r.loc == Location::Extra
                    && data.is_some_and(|c| c.is_monster() && c.subtypes.contains(&Subtype::Fusion))
                    && self.card_at(r).is_some_and(|id| {
                        !self.special_only(id) && self.summon_rule(id, FUSION_ONLY).is_none() && self.summon_rule(id, MATERIALS_ONLY).is_none() && !self.only_rides(env.me, id) && !self.cannot_place(env.me, id, true, &[])
                    })
            }
            card_test::UNION_FREE => r.loc == Location::Monster && self.unions_on(r).is_empty(),
            card_test::CARRIES_UNION => {
                r.loc == Location::Monster
                    && self.has_room(r.player, 0)
                    && self.unions_on(r).into_iter().any(|u| {
                        self.vm_is_more(u, card_test::UNION_EQUIPPED, env) && self.card_at(u).is_some_and(|id| !self.special_locked(self.owner_of(u), id) && !self.cannot_place(self.owner_of(u), id, true, &[]))
                    })
            }
            card_test::DIED_FACE_UP => r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.lasting.died_face_up.contains(&t)),
            card_test::SUMMONED_WITHOUT_TRIBUTES => r.loc == Location::Monster && self.tracked(r).is_some_and(|t| self.lasting.untributed_summons.contains(&t)),
            card_test::DIED_FLIPPED => r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.lasting.died_flipped.contains(&t)),
            card_test::DIED_IN_ATTACK_POSITION => r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.lasting.died_in_battle.contains(&(t, true))),
            card_test::CAN_EQUIP_AS_UNION => {
                data.is_some_and(|c| c.subtypes.contains(&Subtype::Union))
                    && self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_face_up())
                    && !self.union_hosts(r).is_empty()
            }
            card_test::EFFECTIVE => self.field_card(r).is_some_and(|f| f.position.is_face_up()) && !self.negated_at(r),
            card_test::BANISHED_THIS_TURN => r.loc == Location::Banished && self.tracked(r).is_some_and(|t| self.lasting.banished_turn.contains(&(t, self.turn))),
            card_test::RITUAL_READY => self.ritual_ready(env.me, r),
            card_test::CAME_FROM_GRAVEYARD => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.revived),
            card_test::NORMAL_OR_SPECIAL_SUMMONED_THIS_TURN => {
                self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_face_up() && f.summoned_turn == Some(self.turn) && (f.special || f.summoned_normally == Some(self.turn)))
            }
            card_test::SENT_TO_GRAVEYARD_THIS_TURN => r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.grave_log.iter().any(|l| l.card == t)),
            card_test::SENT_FROM_OWNERS_FIELD => {
                r.loc == Location::Grave && self.tracked(r).is_some_and(|t| self.grave_log.iter().rev().find(|l| l.card == t).is_some_and(|l| l.from_monsters_of == Some(l.owner)))
            }
            card_test::QUICK_PLAY => data.is_some_and(|c| c.kind == CardKind::Spell && c.subtypes.contains(&Subtype::QuickPlay)),
            card_test::ATTACKING_DIRECTLY => self.attacking() == Some((r, AttackTarget::Direct)),
            card_test::HIT_DIRECTLY => self.tracked(r).is_some_and(|t| self.lasting.direct_hit == Some(t)),
            card_test::HELD_WITH_EMPTY_HAND => {
                self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_face_up() && f.empty_hand_end == Some((self.turn.saturating_sub(1), r.player)))
            }
            card_test::CONTROL_CAN_CHANGE => !self.control_locked(r),
            card_test::SENT_BY_CONTINUOUS_SPELL => {
                r.loc == Location::Grave
                    && self.phase == Phase::Standby
                    && self.tracked(r).is_some_and(|t| self.spell_sent.iter().any(|a| a.is == t && a.owner == self.turn_player && a.in_standby != Some(self.turn)))
            }
            card_test::CHAIN_ATTACKABLE => {
                self.phase == Phase::Battle && self.field_card(r).is_some_and(|f| r.loc == Location::Monster && f.position.is_face_up() && f.attacks_this_turn < 2)
            }
            // Level Up!: no Summoning condition, no proper summon needed.
            card_test::EFFECT_DESTROYED_THIS_STANDBY => {
                r.loc == Location::Grave
                    && self.phase == Phase::Standby
                    && self.tracked(r).is_some_and(|t| self.effect_destroyed.iter().any(|a| a.is == t && a.owner == self.turn_player && a.in_standby != Some(self.turn)))
            }
            card_test::DEALT_DIRECT_DAMAGE => self.field_card(r).and_then(|f| f.dealt_direct_damage).is_some_and(|t| t < self.turn),
            card_test::FREE_SUMMONABLE => data.is_some_and(|c| c.is_monster() && !c.is_token()) && !self.placing_banned(env, r),
            card_test::TWO_NAMED_MATERIALS => self.two_named_materials(r),
            card_test::MATERIAL_OF_YOUR_FUSION => (0..self.players[env.me].extra.len()).any(|i| {
                let fusion = CardRef::extra(env.me, i);
                self.lists_as_material(fusion, r) && self.card_at(fusion).is_some_and(|id| !self.cannot_place(env.me, id, true, &[r]) && !self.summon_banned(env.me, id) && !(self.prohibitions() && self.prohibited_name(id)))
            }),
            card_test::ITS_CARD_IS_FACE_UP => self.card_at(r).is_some_and(|id| self.summon_rule(id, crate::script::op::summon_rule::CONTROL_FACE_UP).is_some() && !self.needs_face_up_card(env.me, id)),
            card_test::HELD_STRONGEST => env.this.and_then(|t| self.field_card(t)).is_some_and(|f| self.tracked(r).is_some_and(|t| f.strongest.contains(&t))),
            card_test::YOUR_WEAKEST => self.weakest_of(env.me, false) == Some(r),
            card_test::TRAP_MONSTER => r.loc == Location::Monster && self.field_card(r).is_some_and(|f| f.position.is_face_up() && f.trap_monster.is_some()) && data.is_some_and(|c| c.kind == CardKind::Trap),
            card_test::NORMAL_SUMMONED_THIS_TURN => r.loc == Location::Monster && self.field_card(r).is_some_and(|f| f.normal_turn == Some(self.turn)),
            card_test::YOUR_STRONGEST => self.weakest_of(env.me, true) == Some(r),
            card_test::GIFT_UNUSED => self.field_card(r).is_some_and(|f| r.loc == Location::Monster && !f.used_turn.contains(&(GIFT, self.turn))),
            card_test::COUNTER_TRAP => data.is_some_and(|c| c.kind == CardKind::Trap && c.subtypes.contains(&Subtype::Counter)),
            card_test::ADDABLE => {
                data.is_some_and(|c| !c.is_token() && !c.is_extra_deck()) && matches!(r.loc, Location::Deck | Location::Grave | Location::Banished) && !self.cannot_add(r)
            }
            card_test::CHOSEN_CARD => {
                let chosen = env.this.and_then(|t| self.sigil_choice(t)).and_then(|c| c.parse::<CardId>().ok());
                chosen.is_some_and(|c| self.card_at(r).is_some_and(|id| self.name_key(id) == self.name_key(c)))
            }
            card_test::NEGATABLE => !self.unnegatable_at(r),
            card_test::FUSION_SUMMONED => self.fusion_summoned(r),
            card_test::FOCUS => self.is_focus(r, env.me),
            card_test::SPIRIT_MONSTER => self.has_spirits_name(r, env.me),
            card_test::WON_FROM_ROULETTE => self.won_from_roulette(r, env.me),
            card_test::CAN_CHANGE_MOUNT => self.can_change_mount(r, env.me),
            card_test::HOLDS_A_SPELL => self.swallowed_by(r).is_some(),
            card_test::CAN_SWALLOW => self.can_swallow(r, env.me),
            card_test::NORMAL_SPELL => self.card_at(r).is_some_and(|id| self.is_normal_spell(id)),
            card_test::RESTED => r.loc == Location::Monster && self.field_card(r).and_then(|m| m.last_turn).is_some_and(|l| l.player == r.player && !l.attacked),
            card_test::SUMMONED_BY_SPIRIT_COUNTERS => r.loc == Location::Monster && self.tracked(r).is_some_and(|t| self.lasting.sigils.summoned_by_counters == Some(t)),
            card_test::EQUIPPED_WITH_WARRIOR => self.equipped_with_warrior(r),
            card_test::NOTHING_BEHIND => r.loc == Location::Monster && self.players[r.player].spell_traps[r.idx].is_none(),
            card_test::BEHIND_ATTACKED => r.loc == Location::SpellTrap && self.attack.is_some_and(|(a, t, _)| a.player != r.player && t == AttackTarget::Monster(r.idx)),
            _ => false,
        }
    }

    /// The Union Monsters equipped to the monster at `r` as Unions.
    pub(in crate::engine) fn unions_on(&self, r: CardRef) -> Vec<CardRef> {
        self.equips_of(r).into_iter().map(|(_, at)| at).filter(|&at| self.field_card(at).is_some_and(|f| f.union != 0)).collect()
    }

    /// The monsters the Union Monster at `r` (in a Monster Zone) could be
    /// equipped to: what its own effect could target.
    fn union_hosts(&self, r: CardRef) -> Vec<CardRef> {
        let Some(card) = self.card_at(r).and_then(|id| self.card(id)).filter(|_| r.loc == Location::Monster) else { return Vec::new() };
        let Some(eff) = card.effects.iter().find(|e| e.once_as_union && !e.from_union) else { return Vec::new() };
        if !self.script_conditions_hold(eff, r.player, Some(r), None) {
            return Vec::new();
        }
        let mut out: Vec<CardRef> = self.script_target_options(eff, r.player, r, None).into_iter().filter_map(|t| t.first().copied()).collect();
        out.dedup();
        out
    }

    /// The card of `env` as it was destroyed this turn, wherever it is now.
    fn fell(&self, env: &Env) -> Option<crate::engine::lasting::Fell> {
        let of = |uid: Uid| self.lasting.fell.iter().rev().find(|f| f.uid == uid).copied();
        env.this.and_then(|t| self.tracked(t)).and_then(|t| of(t.uid)).or_else(|| self.lasting.resolving.and_then(of))
    }

    /// `Op::Query`: the value `calls::QUERIES[k]` names.
    pub(super) fn vm_query(&self, k: usize, st: &mut VmState, env: &Env) -> Result<(), String> {
        let (name, _, _) = calls::QUERIES.get(k).ok_or("no such query")?;
        let this = env.this.and_then(|t| self.field_card(t));
        // The card as it was before its cost took it away (Wave-Motion
        // Cannon).
        let left = env.this.filter(|_| this.is_none()).and_then(|t| self.left_atk.iter().rev().find(|l| l.at == t));
        let v = match *name {
            "would_discard" | "would_damage" => {
                let ps = as_players(st.stack.pop());
                let surely = self.link_answered(env.event).is_some_and(|l| {
                    (0..TRACES).all(|k| {
                        let t = self.trace_link(l, k);
                        let hit = if *name == "would_discard" { t.discards } else { t.damages };
                        ps.iter().any(|&p| hit[p])
                    })
                });
                Value::Int(surely as i32)
            }
            "only_draws" => {
                let only = self.link_answered(env.event).is_some_and(|l| {
                    (0..TRACES).all(|k| {
                        let t = self.trace_link(l, k);
                        t.draws.contains(&true) && !t.other
                    })
                });
                Value::Int(only as i32)
            }
            "effect_draws_counted" => {
                let uid = this.map(|f| f.uid);
                Value::Int(self.lasting.effect_draws.iter().filter(|d| Some(d.0) == uid && d.2 == self.turn).map(|d| d.3 as i32).sum())
            }
            "can_fusion_summon" => {
                let pool = as_cards(st.stack.pop());
                Value::Int(self.can_fusion_summon(env.me, &pool) as i32)
            }
            "ritual_sources" => Value::Cards(self.ritual_sources(env.me)),
            "can_fusion_summon_without_materials" => Value::Int(!self.bare_fusions(env.me).is_empty() as i32),
            "can_ritual_summon" => {
                let from = as_cards(st.stack.pop());
                Value::Int(self.can_ritual_summon(env.me, &from) as i32)
            }
            "can_summon_spirit" => Value::Int(self.can_summon_spirit(env.me) as i32),
            "lists_as_material" => {
                let of = as_cards(st.stack.pop());
                let fusion = as_cards(st.stack.pop());
                Value::Int(fusion.first().is_some_and(|&f| of.iter().any(|&r| self.lists_as_material(f, r))) as i32)
            }
            "materials_of_the_one_that_left" => Value::Cards(self.left_materials(env.me, env.news.by)),
            "listed_by" => {
                let by = as_cards(st.stack.pop());
                let it = as_cards(st.stack.pop());
                let name = |id: CardId| self.card(id).map(|c| c.name.clone());
                let listed = it.first().and_then(|&r| self.card_seen(r)).and_then(name).is_some_and(|n| {
                    by.iter().filter_map(|&r| self.card_seen(r)).filter_map(|id| self.db.script(id)).any(|s| s.lists.iter().any(|&(c, _)| name(c as CardId).as_ref() == Some(&n)))
                });
                Value::Int(listed as i32)
            }
            "lists_name_of" => {
                let of = as_cards(st.stack.pop());
                let it = as_cards(st.stack.pop());
                let names: Vec<String> = of.iter().flat_map(|&r| self.names_of(r)).map(|id| self.name_key(id)).collect();
                let listed = it.first().and_then(|&r| self.card_seen(r)).and_then(|id| self.db.script(id)).is_some_and(|s| s.lists.iter().any(|&(c, _)| names.contains(&self.name_key(c as CardId))));
                Value::Int(listed as i32)
            }
            "material_listed_on" => {
                let on = as_cards(st.stack.pop());
                let it = as_cards(st.stack.pop());
                let key = |id: CardId| self.card(id).map(|c| c.name.clone());
                let n = it.first().and_then(|&r| self.card_seen(r)).and_then(key);
                let listed = n.is_some_and(|n| on.iter().filter_map(|&r| self.card_seen(r)).filter_map(|id| self.db.script(id)).any(|s| s.materials.iter().any(|&c| key(c as CardId).as_ref() == Some(&n))));
                Value::Int(listed as i32)
            }
            "declared_second" => Value::Int(env.this.and_then(|t| self.kept_declaration(t, true)).map_or(-1, i32::from)),
            "standby_phases" => Value::Int(this.map(|f| f.own_standbys).or(left.map(|l| l.standbys)).unwrap_or(0) as i32),
            "lost_equips" => Value::Cards(self.lost_equips(env.me, env.news.by)),
            "fallen" => Value::Cards(env.this.map(|t| self.fallen(t)).unwrap_or_default()),
            "battle_damage_this_turn" => Value::Int(as_players(st.stack.pop()).iter().map(|&p| self.lasting.sigils.battle_damage[p]).filter(|d| d.0 == self.turn).map(|d| d.1).sum()),
            "first_standby_phase" => Value::Int((self.phase == Phase::Standby && self.turn_player == env.me && self.lasting.sigils.standbys[env.me] == 1) as i32),
            "carried" => Value::Int(env.this.and_then(|t| self.sigil_card(t)).map_or(0, |s| s.carried as i32)),
            "spirit_counters" => Value::Int(as_players(st.stack.pop()).iter().map(|&p| self.spirit_counters(p) as i32).sum()),
            "spirit_counter_room" => Value::Int(as_players(st.stack.pop()).iter().filter(|&&p| self.spirit(p).is_some()).map(|&p| self.spirit_counter_room(p) as i32).sum()),
            "spirit_counters_instead" => Value::Int(as_players(st.stack.pop()).iter().map(|&p| self.spirit_counters_instead(p) as i32).sum()),
            "coins" => Value::Int(as_players(st.stack.pop()).iter().map(|&p| self.coins(p) as i32).sum()),
            "weak_to" => {
                let to = as_cards(st.stack.pop());
                let it = as_cards(st.stack.pop());
                Value::Int(it.first().is_some_and(|&r| self.weak_to(r, &to)) as i32)
            }
            "rank" => Value::Int(env.this.map_or(0, |t| self.rank_at(t) as i32)),
            "total_ranks" => Value::Int(as_players(st.stack.pop()).iter().flat_map(|&p| self.ranks(p)).map(|(_, n)| n as i32).sum()),
            "passive_removes_fewer_by" => Value::Int(self.passive_removes_fewer(env.me)),
            "passive_can_use_graveyard" => Value::Int(self.has_players_rule(env.me, crate::script::op::players_rule::PASSIVE_REACHES_GRAVEYARD) as i32),
            "sigils_use_opponents_graveyard" => Value::Int(self.sigil_graveyard(env.me) as i32 ^ env.me as i32),
            "equips_one_of" => {
                let hosts = as_cards(st.stack.pop());
                let it = as_cards(st.stack.pop());
                Value::Int(it.first().is_some_and(|&e| hosts.iter().any(|&h| self.equip_fits(e, h, env.me))) as i32)
            }
            "can_be_equipped_with" => {
                let equips = as_cards(st.stack.pop());
                let it = as_cards(st.stack.pop());
                Value::Int(it.first().is_some_and(|&h| equips.iter().any(|&e| self.equip_fits(e, h, env.me))) as i32)
            }
            "ritual_summons" => Value::Int(as_players(st.stack.pop()).iter().map(|&p| self.lasting.sigils.rituals[p] as i32).sum()),
            "turn_count" => Value::Int(self.turn as i32),
            "turn_of" => Value::Int(as_players(st.stack.pop()).contains(&self.turn_player) as i32),
            "can_pay_lp" => {
                let n = as_int(st.stack.pop());
                Value::Int(as_players(st.stack.pop()).iter().all(|&p| self.can_pay_lp(p, n)) as i32)
            }
            "first_lp_payment" => Value::Int(as_players(st.stack.pop()).iter().all(|&p| self.lp_paid[p].len() == 1) as i32),
            "declared_attack" => Value::Int(as_players(st.stack.pop()).iter().any(|p| self.lasting.attacked.iter().any(|(q, _)| q == p)) as i32),
            "doubled" => {
                let times = as_int(st.stack.pop()).clamp(0, 24);
                let n = as_int(st.stack.pop());
                Value::Int(n.saturating_mul(1 << times))
            }
            "left_as_race" => {
                let race = as_int(st.stack.pop()).max(0) as usize;
                let it = as_cards(st.stack.pop());
                let name = crate::effects::ALL_RACES.get(race).copied().unwrap_or("");
                let left = it.first().and_then(|&r| self.card_seen(r)).is_some_and(|id| self.left_races.iter().any(|(c, rs)| *c == id && rs.iter().any(|x| x.eq_ignore_ascii_case(name))));
                Value::Int(left as i32)
            }
            "special_summoned" => Value::Int(as_players(st.stack.pop()).iter().any(|&p| self.lasting.special_summons.contains(&(p, self.turn))) as i32),
            "link_coins" => {
                let cards = as_cards(st.stack.pop());
                let n = cards.iter().filter_map(|&r| self.chain.iter().rev().find(|l| l.source == r)).map(|l| self.link_coins(l)).max().unwrap_or(0);
                Value::Int(n as i32)
            }
            // As this card's effect resolves, the link right below is the
            // last on the chain.
            "one_coin_monster_below" => Value::Cards(
                self.chain
                    .last()
                    .filter(|l| self.card(l.card).is_some_and(|c| c.is_monster()) && !l.card_activation && self.link_coins(l) == 1)
                    .map(|l| l.source)
                    .into_iter()
                    .collect(),
            ),
            "coin_heads" => Value::Int(self.lasting.coin_heads),
            "judged_card" => Value::Cards(self.lasting.judged_card.into_iter().collect()),
            "can_gemini_summon" => Value::Int(as_cards(st.stack.pop()).iter().any(|&r| self.can_gemini_summon(r)) as i32),
            "counter_negated_types" => {
                let ps = as_players(st.stack.pop());
                Value::Int(match self.lasting.counter_negated {
                    Some((p, _, types, false)) if ps.contains(&p) => types as i32,
                    _ => 0,
                })
            }
            "can_summon_untributed" => {
                let n = as_int(st.stack.pop());
                let ps = as_players(st.stack.pop());
                Value::Int(ps.iter().any(|&p| {
                    let mut acts = Vec::new();
                    self.untributed_summon_actions(p, n.max(0) as usize, &mut acts);
                    !acts.is_empty()
                }) as i32)
            }
            "normal_summoned" => Value::Int(as_players(st.stack.pop()).iter().any(|&p| self.lasting.normal_summons.contains(&(p, self.turn))) as i32),
            "declared_name" => Value::Int(self.lasting.declared_name.map_or(-1, |id| self.db.alt_art(id) as i32)),
            "declared_number" => Value::Int(self.lasting.declared_number),
            "excavate_summonable" => {
                let mut out = Vec::new();
                for p in as_players(st.stack.pop()) {
                    for i in (0..self.players[p].deck.len()).rev() {
                        let r = CardRef::new(p, Location::Deck, i);
                        out.push(r);
                        if self.vm_is_more(r, card_test::NORMAL_SUMMONABLE, env) {
                            break;
                        }
                    }
                }
                Value::Cards(out)
            }
            "banished_by_this" => Value::Cards(
                this.and_then(|f| self.lasting.set_aside.iter().find(|(_, by)| *by == f.uid)).and_then(|&(t, _)| self.find(t)).filter(|r| r.loc == Location::Banished).into_iter().collect(),
            ),
            "targets_one_monster" => {
                let one = self.link_answered(env.event).is_some_and(|l| {
                    let costs = self.link_cost_picks(l);
                    let now: Vec<CardRef> = l.targets[costs..].iter().filter_map(|&(_, _, t)| self.find(t)).collect();
                    l.targets.len() - costs == 1 && matches!(now.as_slice(), [r] if r.loc == Location::Monster)
                });
                Value::Int(one as i32)
            }
            "bottom_monster" => {
                let ps = as_players(st.stack.pop());
                let at = |p: PlayerId| {
                    (0..self.players[p].graveyard.len()).map(move |i| CardRef::grave(p, i)).find(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()))
                };
                Value::Cards(ps.into_iter().filter_map(at).collect())
            }
            "unions_on" => Value::Cards(as_cards(st.stack.pop()).into_iter().flat_map(|r| self.unions_on(r)).collect()),
            "linked_to" => Value::Cards(as_cards(st.stack.pop()).into_iter().flat_map(|r| self.links_of(r)).collect()),
            "union_hosts" => Value::Cards(as_cards(st.stack.pop()).into_iter().flat_map(|r| self.union_hosts(r)).collect()),
            "host_before" => {
                let host = this.and_then(|f| f.equipped_to).or(left.and_then(|l| l.host));
                Value::Cards(host.and_then(|t| self.find(t)).filter(|r| r.loc == Location::Monster).into_iter().collect())
            }
            "targets_chosen" => Value::Int(self.effect_link.as_ref().map_or(0, |(_, t)| t.len() as i32)),
            "excavate_spell_trap" => {
                let mut out = Vec::new();
                for p in as_players(st.stack.pop()) {
                    let mut seen = Vec::new();
                    for i in (0..self.players[p].deck.len()).rev() {
                        let r = CardRef::new(p, Location::Deck, i);
                        seen.push(r);
                        if self.card_at(r).and_then(|c| self.card(c)).is_some_and(|c| matches!(c.kind, CardKind::Spell | CardKind::Trap)) {
                            out.extend(seen);
                            break;
                        }
                    }
                }
                Value::Cards(out)
            }
            "highest_level_sent_to_graveyard" => {
                let ps = as_players(st.stack.pop());
                let turn = self.turn;
                let level = self
                    .grave_log
                    .iter()
                    .filter(|l| l.turn == turn && l.from_monsters_of.is_some_and(|p| ps.contains(&p)))
                    .filter_map(|l| self.find(l.card).and_then(|r| self.card_at(r)).and_then(|id| self.card(id)).map(|c| c.level as i32))
                    .max()
                    .unwrap_or(0);
                Value::Int(level)
            }
            "kept_by_this" => Value::Cards(env.this.and_then(|t| self.tracked(t)).map(|t| self.kept_by(t.uid)).unwrap_or_default()),
            "tribute_materials" => {
                let me = env.this.and_then(|t| self.tracked(t));
                let mats = me.and_then(|t| self.lasting.tribute_mats.iter().find(|(m, _)| *m == t)).map(|(_, v)| v.clone()).unwrap_or_default();
                Value::Cards(mats.into_iter().filter_map(|(t, _)| t.and_then(|t| self.find(t))).filter(|r| r.loc == Location::Grave).collect())
            }
            "hit_directly" => Value::Int((env.this.and_then(|t| self.tracked(t)).is_some_and(|t| self.lasting.direct_hit == Some(t))) as i32),
            "equipped_atk" => {
                let own = env.this.and_then(|t| self.tracked(t)).map_or(0, |t| self.lasting.calc_boosted.iter().filter(|(c, _)| *c == t).map(|(_, a)| a).sum());
                Value::Int(env.this.and_then(|t| self.equipped_monster(t)).map_or(0, |m| self.atk(m)) - own)
            }
            "can_special_summon" => {
                let card = env.this.and_then(|t| self.card_at(t)).unwrap_or_default();
                Value::Int(as_players(st.stack.pop()).iter().all(|&p| !self.special_locked(p, card)) as i32)
            }
            "sent_by_effect_of" => {
                let ps = as_players(st.stack.pop());
                let now = env.this.filter(|t| t.loc == Location::Grave).and_then(|t| self.tracked(t));
                let log = now.and_then(|t| self.grave_log.iter().rev().find(|l| l.card == t));
                Value::Int(log.is_some_and(|l| l.by.is_some_and(|p| ps.contains(&p)) && l.from_monsters_of.is_none_or(|p| p == l.owner)) as i32)
            }
            "battle_damage_dealt" => Value::Int(as_players(st.stack.pop()).iter().map(|&p| self.last_battle_damage[p]).sum()),
            "has_activated" => Value::Int(as_players(st.stack.pop()).iter().any(|&p| self.lasting.activated.contains(&(p, self.turn))) as i32),
            "counted_spell_of" => {
                let ps = as_players(st.stack.pop());
                // The card may have been destroyed by now: the latest count.
                let t = env.this.and_then(|t| self.tracked(t));
                let by = self.lasting.counted_for.iter().rev().find(|(c, _)| t.is_some_and(|t| t.uid == c.uid)).map(|&(_, p)| p);
                Value::Int(by.is_some_and(|p| ps.contains(&p)) as i32)
            }
            "cards_banished_count" => {
                let t = self.lasting.resolving_event.or(env.event.and_then(|e| self.tracked(e)));
                Value::Int(t.map_or(0, |t| self.group_of(t).len()) as i32)
            }
            "draw_phase" => Value::Int((self.phase == Phase::Draw && as_players(st.stack.pop()).contains(&self.turn_player)) as i32),
            "counters_when_destroyed" => Value::Int(self.fell(env).map_or(0, |f| f.counters as i32)),
            "destroyed_by_card_of" => {
                let ps = as_players(st.stack.pop());
                Value::Int(self.fell(env).and_then(|f| f.by).is_some_and(|p| ps.contains(&p)) as i32)
            }
            "has_attacked" => {
                let name = self.name_key(as_int(st.stack.pop()) as CardId);
                let ps = as_players(st.stack.pop());
                Value::Int(self.lasting.attacked.iter().any(|(p, n)| ps.contains(p) && *n == name) as i32)
            }
            "discarded_to_graveyard" => Value::Int(self.lasting.discarded_to_grave as i32),
            "low_normals_lost_in_battle" => {
                let ps = as_players(st.stack.pop());
                Value::Int(self.lasting.low_losses.iter().filter(|&&(p, t)| t == self.turn && ps.contains(&p)).count() as i32)
            }
            "destroyed_after_flip" => Value::Int(self.fell(env).is_some_and(|f| f.flipped) as i32),
            "event_destroyed_after_flip" => {
                let uid = env.event.and_then(|e| self.tracked(e)).map(|t| t.uid);
                Value::Int(uid.is_some_and(|u| self.lasting.fell.iter().rev().find(|f| f.uid == u).is_some_and(|f| f.flipped)) as i32)
            }
            "face_up_destroyed" => {
                let ps = as_players(st.stack.pop());
                // Those sent together with the event's card.
                let batch = env.event.and_then(|t| self.tracked(t)).and_then(|t| self.lasting.fell.iter().rev().find(|f| f.uid == t.uid)).map(|f| f.batch);
                let fell = self.lasting.fell.iter().filter(|f| Some(f.batch) == batch && f.face_up && ps.contains(&f.controller));
                Value::Cards(fell.filter_map(|f| (0..2).find_map(|p| self.players[p].graveyard.find_uid(f.uid).map(|i| CardRef::grave(p, i)))).collect())
            }
            "equips_that_fit" => {
                let to = as_cards(st.stack.pop());
                let equips = to.iter().flat_map(|&m| (0..self.players[m.player].graveyard.len()).map(move |i| (CardRef::grave(m.player, i), m)));
                Value::Cards(equips.filter(|&(e, m)| self.equip_fits(e, m, m.player)).map(|(e, _)| e).collect())
            }
            "attacked_in_defense" => {
                let uid = env.this.and_then(|t| self.tracked(t)).map(|t| t.uid);
                Value::Int(self.lasting.fought.is_some_and(|f| Some(f.defender) == uid && f.in_defense) as i32)
            }
            "lower_of" => {
                let b = as_int(st.stack.pop());
                let a = as_int(st.stack.pop());
                Value::Int(a.min(b))
            }
            "pierced" =>Value::Int(self.lasting.fought.is_some_and(|f| f.in_defense && f.atk > f.def) as i32),
            "battle_level" => {
                let ps = as_players(st.stack.pop());
                let levels = self.battle_levels();
                Value::Int(ps.iter().map(|&p| levels[p] as i32).max().unwrap_or(0))
            }
            "tributed_growth" => {
                let uid = env.event.and_then(|e| self.tracked(e)).map(|t| t.uid);
                // By this sigil only (Notched Blade's isn't Beanstalk's).
                let own = env.this.and_then(|t| self.card_at(t));
                let of = self.lasting.tributed_growth.iter().rev().find(|g| Some(g.0) == uid);
                Value::Int(of.map_or(0, |g| g.1.iter().filter(|x| Some(x.0) == own).map(|x| x.1).sum()))
            }
            "event_def" => Value::Int(env.news.def),
            "tally" => Value::Int(env.this.map_or(0, |t| self.tally(t))),
            // The monster just destroyed by battle was the one attacked, in
            // Defense Position.
            "destroyed_in_defense" => {
                let uid = env.event.and_then(|e| self.tracked(e)).map(|t| t.uid);
                Value::Int(self.lasting.fought.is_some_and(|f| Some(f.defender) == uid && f.in_defense) as i32)
            }
            "fusions_by" => {
                let gone = as_cards(st.stack.pop());
                let fusions = as_cards(st.stack.pop());
                Value::Cards(self.fusions_by(env.me, &fusions, &gone))
            }
            "gaia_and_his_mount" => {
                let cards = as_cards(st.stack.pop());
                Value::Cards(self.gaia_and_his_mount(&cards, env.me))
            }
            "can_mount" => Value::Int(self.can_mount(env.me) as i32),
            "spelleater_rank" => Value::Int(self.spelleater_rank(env.me) as i32),
            "answers_a_raise" => Value::Int(env.event.is_some_and(|r| self.answers_a_raise(r, env.me)) as i32),
            "can_apply_swallowed" => Value::Int(self.spit_timing(env.me) as i32),
            "appliable_spells" => {
                let cards = as_cards(st.stack.pop());
                Value::Cards(self.appliable_spells(&cards, env.me))
            }
            "breathers" => {
                let targets = as_cards(st.stack.pop());
                Value::Cards(self.breathers(&targets, env.me, env.this.map_or(0, |t| self.rank_at(t))))
            }
            "behind_burnt" => Value::Cards(self.all_behind(env.news.amount, env.this.map_or(0, |t| self.rank_at(t)))),
            "attacker_atk" => Value::Int(self.lasting.fought.map_or(0, |f| f.atk)),
            "defender_def" => Value::Int(self.lasting.fought.map_or(0, |f| f.def)),
            other => return Err(format!("query `{other}`")),
        };
        st.stack.push(v);
        Ok(())
    }

    /// `Op::Act` while planning: its operands off the stack, its result
    /// (nothing yet) on it.
    pub(super) fn plan_act(k: usize, st: &mut VmState) {
        let Some((_, takes, gives)) = calls::ACTS.get(k) else { return };
        for _ in 0..takes.len() {
            st.stack.pop();
        }
        match gives {
            'c' => st.stack.push(Value::Cards(Vec::new())),
            'i' => st.stack.push(Value::Int(1)),
            _ => {}
        }
    }

    /// `Op::Act` (at `at` in the code): do what `calls::ACTS[k]` names.
    /// `false`: it waits for a player's answer.
    pub(super) fn vm_call(&mut self, k: usize, at: usize, st: &mut VmState, ctx: &mut Ctx, ev: &mut Vec<Event>) -> bool {
        let Some(&(name, _, _)) = calls::ACTS.get(k) else { return true };
        let (me, turn) = (ctx.me, self.turn);
        let face_up = |d: &Self, r: CardRef| r.loc == Location::Monster && d.field_card(r).is_some_and(|m| m.position.is_face_up());
        // What a sigil gives a monster, for its info: how deep in the stack
        // the monsters are, and till when.
        let given = match name {
            "piercing_while_face_up" => Some((0, u32::MAX)),
            "battle_proof_while_face_up" => Some((0, crate::state::BATTLE_PROOF_NOTE)),
            "cannot_attack_this_turn" => Some((0, turn)),
            "effect_proof_until_standby_phase_ends" => Some((0, self.standby_after(me))),
            "unaffected_until_opponents_turn_ends" => Some((0, if self.turn_player == me { turn + 1 } else { turn + 2 })),
            "copy_monster" | "also_treated_as" => Some((1, u32::MAX)),
            "banish_when_it_leaves" => Some((0, u32::MAX)),
            "set_level_this_turn" => Some((1, turn)),
            "grow" => Some((2, u32::MAX)),
            "copy_monster_this_turn" | "become_monster_this_turn" => Some((1, turn)),
            _ => None,
        };
        if let Some((depth, until)) = given
            && ctx.card >= crate::SIGIL_ID_BASE
            && let Some(Value::Cards(c)) = st.stack.iter().rev().nth(depth).cloned()
        {
            for r in c {
                self.note_by_sigil(ctx.card, r, until);
            }
        }
        match name {
            "fusion_summon_with" | "fusion_summon_banishing" | "ritual_summon_from" => {
                let from = as_cards(st.stack.pop());
                let done = match name {
                    "ritual_summon_from" => self.ritual_from(&from, ctx, ev),
                    _ => self.fuse_from(&from, name == "fusion_summon_banishing", ctx, ev),
                };
                match done {
                    Some(done) => st.stack.push(Value::Cards(done)),
                    None => {
                        st.stack.push(Value::Cards(from));
                        st.pc = at;
                        return false;
                    }
                }
            }
            "fusion_summon_without_materials" => {
                if !self.fuse_bare(ctx, ev) {
                    st.pc = at;
                    return false;
                }
            }
            "tribute_summon_spirit" => {
                if !self.spirit_from_hand(ctx, ev) {
                    st.pc = at;
                    return false;
                }
            }
            "unaffected_until_opponents_turn_ends" => {
                let until = if self.turn_player == me { turn + 1 } else { turn + 2 };
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.unaffected_until = Some(until);
                    }
                }
            }
            "treat_as_materials" => {
                let b = as_cards(st.stack.pop()).first().copied();
                let a = as_cards(st.stack.pop()).first().copied();
                if let Some(&fusion) = as_cards(st.stack.pop()).first() {
                    self.treat_as_materials(fusion, [a, b]);
                }
            }
            // `summon_tokens(..., atk = n, def = n, level = n, race = card,
            // attribute = card)`: before it.
            "next_token_stats" => {
                let def = as_int(st.stack.pop()).max(0);
                let atk = as_int(st.stack.pop()).max(0);
                self.token_next.get_or_insert_default().stats = Some([atk, def]);
            }
            "next_token_leave_damage" => {
                let n = as_int(st.stack.pop()).max(0);
                self.token_next.get_or_insert_default().leave_damage = n;
            }
            "next_token_level" => {
                let n = as_int(st.stack.pop()).clamp(1, 12) as u8;
                self.token_next.get_or_insert_default().traits.level = Some(n);
            }
            "next_token_race" => {
                if let Some(&of) = as_cards(st.stack.pop()).first() {
                    let bits = crate::engine::stats::bits_of(&crate::effects::ALL_RACES, &self.races_of(of));
                    self.token_next.get_or_insert_default().traits.races = Some(bits);
                }
            }
            "next_token_attribute" => {
                if let Some(&of) = as_cards(st.stack.pop()).first() {
                    let bits = crate::engine::stats::bits_of(&crate::effects::ALL_ATTRIBUTES, &self.attributes_of(of));
                    self.token_next.get_or_insert_default().traits.attributes = Some(bits as u8);
                }
            }
            "become_monster_this_turn" => {
                let of = as_cards(st.stack.pop());
                let onto = as_cards(st.stack.pop());
                if let Some(&of) = of.first() {
                    self.become_monster_this_turn(&onto, of);
                }
            }
            "copy_monster_this_turn" | "copy_monster" => {
                let of = as_cards(st.stack.pop());
                let onto = as_cards(st.stack.pop());
                if let Some(&of) = of.first() {
                    self.copy_monster(&onto, of, name == "copy_monster_this_turn");
                }
            }
            "give_up_normal_draw" => self.normal_draw_given_up = Some(turn),
            "shuffle_in_from_outside" => {
                let ps = as_players(st.stack.pop());
                let card = as_int(st.stack.pop()) as CardId;
                for p in ps {
                    self.shuffle_in_from_outside(card, p, me, ev);
                }
            }
            "add_guardian_and_its_card" => {
                for p in as_players(st.stack.pop()) {
                    self.add_guardian_and_its_card(p, ev);
                }
            }
            "add_copy_from_outside" => {
                let ids: Vec<CardId> = as_cards(st.stack.pop()).into_iter().filter_map(|r| self.card_at(r)).collect();
                for card in ids {
                    if self.put_in_hand(me, crate::pile::Card::fresh(card), ev) && !self.card(card).is_some_and(|c| c.is_extra_deck()) {
                        ev.push(Event::AddedToHand { player: me, card });
                    }
                }
            }
            "carry_equips" => {
                let mut left = as_cards(st.stack.pop());
                while let Some(&spell) = left.first() {
                    let hosts = self.equip_hosts(me, spell);
                    if spell.loc != Location::Grave || hosts.is_empty() {
                        left.remove(0);
                        continue;
                    }
                    if ctx.picked.is_empty() && !ctx.pick_done {
                        let name = self.card_at(spell).and_then(|id| self.card(id)).map(|c| c.name.clone()).unwrap_or_default();
                        let prompt = format!("Choose a monster to equip with \"{name}\", or Done to leave it in the GY");
                        self.picking = Some(Picking { good: true, ..Picking::new(me, ctx.card, prompt, hosts, 0, 1) });
                        st.stack.push(Value::Cards(left));
                        st.pc = at;
                        return false;
                    }
                    ctx.pick_done = false;
                    left.remove(0);
                    if let Some(host) = std::mem::take(&mut ctx.picked).first().copied() {
                        self.equip_from_pile(spell, host, me, ev);
                        // It left the GY: those after it move up.
                        for r in left.iter_mut().filter(|r| r.player == spell.player && r.idx > spell.idx) {
                            r.idx -= 1;
                        }
                    }
                }
            }
            "remember_fallen" => {
                let what = as_cards(st.stack.pop());
                if let Some(at) = ctx.this {
                    self.remember_fallen(at, &what);
                }
            }
            "lock_names" => {
                let what = as_cards(st.stack.pop());
                for p in as_players(st.stack.pop()) {
                    self.lock_names(p, &what);
                }
            }
            "summon_copy_from_outside" => {
                let of = as_cards(st.stack.pop());
                let copied = of.first().and_then(|&r| self.card_at(r)).filter(|&id| self.card(id).is_some_and(|c| c.is_monster()));
                if let Some(id) = copied
                    && self.players[me].free_monster_zone().is_some()
                    && !self.special_locked(me, ctx.card)
                    && !self.summon_banned(me, id)
                    && !(self.prohibitions() && self.prohibited_name(id))
                    && !self.cannot_place(me, id, true, &[])
                {
                    // Its player chooses the position.
                    if ctx.positions.is_empty() {
                        self.choosing_position = Some((me, ctx.card, id));
                        self.choosing_set = false;
                        st.stack.push(Value::Cards(of));
                        st.pc = at;
                        return false;
                    }
                    let position = if ctx.positions.remove(0) { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    // As a Token is, but it is the card.
                    self.summon_token(me, id, position, ctx.card, ev);
                }
            }
            "effect_proof_until_standby_phase_ends" => {
                let until = self.standby_after(me);
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.effect_proof_until = Some(until);
                    }
                }
            }
            "clock_strikes" => {
                let more = as_int(st.stack.pop());
                let n = as_int(st.stack.pop());
                if let (Some(at), Some(&p)) = (ctx.this, as_players(st.stack.pop()).first()) {
                    self.clock_strikes(at, p, n, more, ev);
                }
            }
            "cost_prevented" => {
                let n = as_int(st.stack.pop());
                if let Some(at) = ctx.this {
                    self.sigils_hear(crate::script::op::event::LP_COST_PREVENTED, me, 0, Some(at), News::amount(n));
                }
            }
            "activate_field_spell" => {
                if let Some(&r) = as_cards(st.stack.pop()).first() {
                    self.activate_field_spell(me, r, ev);
                }
            }
            "use_gift" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.used_turn.push((GIFT, turn));
                    }
                }
            }
            "dora_of_fate" => {
                if let Some(&r) = as_cards(st.stack.pop()).first().filter(|&&r| face_up(self, r)) {
                    let level = self.level_of(r) as i32;
                    if level > 1 {
                        self.lasting.dora.push((me, level, turn + 1, ctx.card));
                    }
                }
            }
            "swap_lp" => {
                let lp = [self.players[0].lp, self.players[1].lp];
                for p in 0..2 {
                    let delta = lp[1 - p] - lp[p];
                    if delta != 0 {
                        self.players[p].lp = lp[1 - p];
                        ev.push(Event::LpChanged { player: p, delta, lp: lp[1 - p], battle: false, burn: false });
                    }
                }
            }
            "reflect_effect_damage" | "no_effect_damage" => {
                let ps = as_players(st.stack.pop());
                if let Some(link) = ctx.trigger_card.and_then(|t| self.chain.iter().rposition(|l| l.source == t)) {
                    for p in ps {
                        self.lasting.diverted.push((link, p, name == "reflect_effect_damage"));
                    }
                }
            }
            "hand_limit" => {
                let n = as_int(st.stack.pop()).max(0) as usize;
                for p in as_players(st.stack.pop()) {
                    self.lasting.hand_limit[p] = Some(n);
                }
            }
            "race_this_turn" => {
                let race = as_int(st.stack.pop()).max(0) as usize;
                let seen = self.race_declarers();
                for p in as_players(st.stack.pop()) {
                    self.lasting.races.retain(|r| r.player != p);
                    self.lasting.races.push(crate::engine::lasting::TurnRace { player: p, race, turn, seen: seen.clone() });
                }
            }
            "no_effect_damage_this_turn" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_effect_damage.push((p, turn));
                }
            }
            // Serial Spell: the Normal Spell the chain link below it is the
            // activation of is copied, its effect used by `me` once this
            // resolution is done, with targets chosen anew and no cost.
            "copy_chained_spell" => {
                let me = as_players(st.stack.pop()).first().copied().unwrap_or(ctx.me);
                if let Some((source, card, effect)) = self.chain.last().map(|l| (l.source, l.card, l.effect)) {
                    let trigger = self.card(card).and_then(|c| c.effects.get(effect)).map(|e| e.trigger);
                    if let (Some(trigger), Some(is)) = (trigger, self.tracked(source)) {
                        self.copied = Some(Pending { player: me, source, card, trigger, trigger_card: None, is: Some(is), trigger_id: None, effect, news: News::default(), order: 0 });
                        self.serial_copy = true;
                    }
                }
            }
            "lock_activation" => {
                let by = ctx.this.and_then(|t| self.tracked(t));
                for r in as_cards(st.stack.pop()) {
                    if let (Some(by), Some(t)) = (by, self.tracked(r)) {
                        self.lasting.locked_activation.push((t, by));
                    }
                }
            }
            "atk_by_name_this_turn" => {
                let n = as_int(st.stack.pop());
                let name = self.name_key(as_int(st.stack.pop()) as CardId);
                for p in as_players(st.stack.pop()) {
                    self.lasting.name_atk.push((p, name.clone(), turn, n));
                }
            }
            "no_attacks_next_turn" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_attacks.push((p, if self.turn_player == p { turn + 2 } else { turn + 1 }));
                }
            }
            "cannot_attack_turns" => {
                let n = as_int(st.stack.pop()).max(0) as u32;
                let tp = self.turn_player;
                for r in as_cards(st.stack.pop()) {
                    // Their controller's turns: this one if it is theirs.
                    let first = if r.player == tp { turn } else { turn + 1 };
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_turns.extend((0..n).map(|k| first + 2 * k));
                    }
                }
            }
            "raise_level" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.level_up = m.level_up.saturating_add(1);
                    }
                }
            }
            "no_special_summons_this_turn" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_special.push((p, turn));
                }
            }
            "no_damage_this_turn" => {
                for p in as_players(st.stack.pop()) {
                    self.no_damage_until.push((p, turn));
                }
            }
            "no_normal_summons" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_normal.push((p, turn));
                }
            }
            "no_summons_next_turn" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_summons.push((p, if self.turn_player == p { turn + 2 } else { turn + 1 }));
                }
            }
            "go_to_end_phase" => self.lasting.to_end_phase = Some(turn),
            "cannot_attack_this_turn" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|_| r.loc == Location::Monster) {
                        m.no_attack_turn = Some(turn);
                    }
                    // Its own oath (Chaos Sorcerer).
                    if ctx.this == Some(r) {
                        self.lasting.attack_oaths.extend(self.tracked(r).map(|t| (t, turn)));
                    }
                }
            }
            "halve_original_atk" => {
                for r in as_cards(st.stack.pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if face_up(self, r)
                        && let Some(m) = self.field_card_mut(r)
                    {
                        m.orig_halved = m.orig_halved.saturating_add(1);
                    }
                }
            }
            "halve_original_atk_this_turn" => {
                for r in as_cards(st.stack.pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if face_up(self, r)
                        && let Some(m) = self.field_card_mut(r)
                    {
                        let n = m.shrunk.filter(|&(_, t)| t == turn).map_or(0, |(n, _)| n);
                        m.shrunk = Some((n.saturating_add(1), turn));
                    }
                }
            }
            "banish_face_down" => {
                let by = ctx.this.and_then(|t| self.field_card(t)).map(|f| f.uid).unwrap_or_default();
                let decks: Vec<CardRef> = as_cards(st.stack.pop());
                for (r, moved, _, owner) in self.take_all(&decks, ev) {
                    self.not_to_grave(moved.id);
                    self.players[owner].banished.push(moved);
                    if let Some(t) = self.players[owner].banished.cards().last().map(|c| c.tracked()) {
                        self.lasting.set_aside.push((t, by));
                    }
                    ev.push(Event::BanishedFaceDown { player: r.player });
                    self.note_banished(CardRef::new(owner, Location::Banished, self.players[owner].banished.len() - 1));
                }
            }
            "equip_from_graveyard" | "equip_from_deck" => {
                let host = as_cards(st.stack.pop()).first().copied();
                let what = as_cards(st.stack.pop()).first().copied();
                let from = if name == "equip_from_deck" { Location::Deck } else { Location::Grave };
                if let (Some(what), Some(host)) = (what.filter(|w| w.loc == from), host) {
                    self.equip_from_pile(what, host, me, ev);
                }
            }
            // Checked as it was activated (`act_payable`).
            "needs" => {
                st.stack.pop();
            }
            "add_spirit_counters" | "remove_spirit_counters" => {
                let n = as_int(st.stack.pop()).max(0) as u32;
                for p in as_players(st.stack.pop()) {
                    if name == "add_spirit_counters" { self.add_spirit_counters(p, n) } else { self.remove_spirit_counters(p, n) }
                }
            }
            "pay_coins" => {
                let n = as_int(st.stack.pop()).max(0) as u32;
                for p in as_players(st.stack.pop()) {
                    self.pay_coins(p, n);
                }
            }
            "coins_if_you_win" => {
                let max = as_int(st.stack.pop()).max(0) as u32;
                let n = as_int(st.stack.pop()).max(0) as u32;
                if let Some(at) = ctx.this {
                    self.promise_coins(at, n, max);
                }
            }
            "copy_spell" => {
                if let Some(r) = as_cards(st.stack.pop()).first().copied() {
                    self.copy_spell(r, me, ev);
                }
            }
            "union_equip" | "equip_captive" => {
                let host = as_cards(st.stack.pop()).first().copied();
                let what = as_cards(st.stack.pop()).first().copied();
                let how = if name == "union_equip" { crate::state::UNION_OWN } else { crate::state::UNION_CAPTIVE };
                if let Some(what) = what {
                    self.union_equip(what, host, how, me, ev);
                }
            }
            "remove_counters" => {
                let n = as_int(st.stack.pop()).max(0) as u32;
                for r in as_cards(st.stack.pop()) {
                    if let Some(f) = self.field_card_mut(r) {
                        f.counters = f.counters.saturating_sub(n);
                    }
                }
            }
            "cannot_be_tributed" => {
                let t: Vec<Tracked> = as_cards(st.stack.pop()).into_iter().filter_map(|r| self.tracked(r)).collect();
                self.lasting.no_tribute.extend(t);
            }
            "cannot_be_tributed_this_turn" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) {
                        self.lasting.no_tribute_turn.push((t, turn));
                    }
                }
            }
            "piercing_while_face_up" | "battle_proof_while_face_up" => {
                let gift = if name == "piercing_while_face_up" { crate::state::GIFT_PIERCING } else { crate::state::GIFT_BATTLE_PROOF };
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.gifts |= gift;
                    }
                }
            }
            "cannot_attack_while_face_up" => {
                let t: Vec<Tracked> = as_cards(st.stack.pop()).into_iter().filter_map(|r| self.tracked(r)).collect();
                self.lasting.no_attack.extend(t);
            }
            // Gemini Summon: the Normal Summon of a monster on the field;
            // it can be answered, as a Flip Summon (Gigaplant).
            "gemini_summon" => {
                for r in as_cards(st.stack.pop()) {
                    if !self.can_gemini_summon(r) {
                        continue;
                    }
                    let p = r.player;
                    let Some(m) = self.field_card_mut(r) else { continue };
                    m.gemini = true;
                    m.summoned_turn = Some(turn);
                    m.summoned_normally = Some(turn);
                    m.normal_turn = Some(turn);
                    let card = m.card;
                    self.use_normal_summon(p);
                    self.players[p].summoned_this_turn = true;
                    self.note_normal_summon(p);
                    self.spawned.push(Todo::WouldSummon { r, card, kind: SummonKind::Normal });
                }
            }
            // Tiki Peace: the next Trap Card this effect Special Summons as
            // a monster (`as_trap_monster(..., trap = false)`) is named so.
            "name_next_trap_monster" => {
                let name = as_int(st.stack.pop()) as CardId;
                if let Some(t) = self.trap_monster_next.as_mut() {
                    t.name = name;
                }
            }
            "fusion_support" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.fusion_support.push((p, turn));
                }
            }
            // Lucky Chance: 0 Heads, 1 Tails.
            "lucky_call" => {
                let call = as_int(st.stack.pop());
                let card = ctx.this.and_then(|s| self.tracked(s)).unwrap_or_default();
                for r in as_cards(st.stack.pop()) {
                    if let Some(k) = self.chain.iter().rposition(|l| l.source == r) {
                        self.lasting.lucky.push((k, me, call == 0, card));
                    }
                }
            }
            "all_heads" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(k) = self.chain.iter().rposition(|l| l.source == r) {
                        self.lasting.all_heads.push(k);
                    }
                }
            }
            // Van'Dalgyon the Dark Dragon Lord: one copy uses it.
            "claim_counter_negation" => {
                let ps = as_players(st.stack.pop());
                if let Some((p, _, _, claimed)) = self.lasting.counter_negated.as_mut()
                    && ps.contains(p)
                {
                    *claimed = true;
                }
            }
            // Mausoleum of the Emperor: once the chain link has resolved.
            "normal_summon_untributed" => {
                let n = as_int(st.stack.pop());
                for p in as_players(st.stack.pop()) {
                    self.spawned.push(Todo::EffectSummon { player: p, card: ctx.card, untributed: n.clamp(1, 2) as u8 });
                }
            }
            // Tour of Doom: this turn; or in each player's next turn.
            "no_normal_or_flip_summons" | "no_normal_or_flip_summons_next_turn" => {
                for p in as_players(st.stack.pop()) {
                    let when = if name == "no_normal_or_flip_summons" { turn } else if self.turn_player == p { turn + 2 } else { turn + 1 };
                    self.lasting.no_normal_flip.push((p, when));
                }
            }
            // Deck Devastation Virus: the opponent's draws, for 3 of their turns.
            "watch_draws" => {
                let turns = as_int(st.stack.pop()).max(1) as u32;
                let atk = as_int(st.stack.pop());
                for p in as_players(st.stack.pop()) {
                    let until = if self.turn_player == p { turn + 2 * (turns - 1) } else { turn + 2 * turns - 1 };
                    self.deck_viruses.push((p, me, atk, until));
                }
            }
            "no_activations" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_activations.push((p, turn, ctx.card));
                }
            }
            "no_monster_effects" | "no_spell_trap_activations" | "no_spell_trap_sets" | "negate_spell_traps_this_turn" | "negate_monsters_this_turn" | "redo_dice_this_turn" | "no_trap_cards"
            | "negate_traps_this_turn" => {
                let ps = as_players(st.stack.pop());
                let list = match name {
                    "no_monster_effects" => &mut self.lasting.no_monster_effects,
                    "no_spell_trap_activations" => &mut self.lasting.no_spell_trap_use,
                    "no_spell_trap_sets" => &mut self.lasting.no_spell_trap_sets,
                    "negate_spell_traps_this_turn" => &mut self.lasting.negated_spell_traps,
                    "no_trap_cards" => &mut self.lasting.no_trap_cards,
                    "negate_traps_this_turn" => &mut self.lasting.negated_traps,
                    "negate_monsters_this_turn" => &mut self.lasting.negated_monsters,
                    _ => {
                        self.lasting.redo_card = ctx.card;
                        &mut self.lasting.dice_redo
                    }
                };
                for p in ps {
                    list.push((p, turn));
                }
            }
            "forbid_names" => {
                let names: Vec<String> = as_cards(st.stack.pop()).into_iter().filter_map(|r| self.card_seen(r)).map(|id| self.name_key(id)).collect();
                for p in as_players(st.stack.pop()) {
                    self.lasting.forbidden_names.extend(names.iter().map(|n| (p, n.clone())));
                }
            }
            "final_countdown" | "final_countdown_after" => {
                let of = if name == "final_countdown" { crate::engine::restrict::COUNTDOWN_TURNS } else { as_int(st.stack.pop()).max(1) as u32 };
                let uid = ctx.this.and_then(|t| self.tracked(t)).map(|t| t.uid).unwrap_or_default();
                for p in as_players(st.stack.pop()) {
                    if !self.lasting.countdowns.iter().any(|c| c.player == p) {
                        self.lasting.countdowns.push(crate::engine::lasting::Countdown { player: p, uid, turns: 1, of });
                    }
                }
            }
            "direct_damage_becomes" => {
                let n = as_int(st.stack.pop());
                for r in as_cards(st.stack.pop()) {
                    self.lasting.direct_damage.extend(self.tracked(r).map(|t| (t, n, turn)));
                }
            }
            "destroyed_along_with" => {
                let with = as_cards(st.stack.pop()).first().and_then(|&r| self.tracked(r));
                let what: Vec<Tracked> = as_cards(st.stack.pop()).into_iter().filter_map(|r| self.tracked(r)).collect();
                if let Some(with) = with {
                    self.lasting.along_with.extend(what.into_iter().map(|t| (t, with)));
                }
            }
            "summon_copy_token" | "summon_original_token" => {
                let original = name == "summon_original_token";
                let of = as_cards(st.stack.pop()).first().copied();
                let token = as_int(st.stack.pop()) as CardId;
                let mut done = Vec::new();
                if let Some(of) = of.filter(|&r| face_up(self, r))
                    && self.players[me].free_monster_zone().is_some()
                    && !self.special_locked(me, ctx.card)
                    && !self.summon_banned(me, token)
                    && !self.cannot_place_as(me, token, &if original { self.printed_race(of) } else { self.races_of(of) }, true, &[])
                {
                    // Its player chooses the position.
                    if ctx.positions.is_empty() {
                        self.choosing_position = Some((me, ctx.card, token));
                        self.choosing_set = false;
                        st.stack.push(Value::Int(token as i32));
                        st.stack.push(Value::Cards(vec![of]));
                        st.pc = at;
                        return false;
                    }
                    let position = if ctx.positions.remove(0) { Position::FaceUpDefense } else { Position::FaceUpAttack };
                    let index = |list: &[&str], v: Vec<String>| v.first().and_then(|x| list.iter().position(|y| y.eq_ignore_ascii_case(x))).unwrap_or(0) as u8;
                    let printed = self.card_at(of).and_then(|id| self.card(id)).filter(|c| original && c.is_monster()).cloned();
                    let as_monster = if let Some(c) = printed {
                        crate::state::TrapMonster {
                            race: index(&RACES, c.race.into_iter().collect()),
                            attribute: index(&ALL_ATTRIBUTES, c.attribute.into_iter().collect()),
                            level: c.level,
                            atk: self.original_atk_of(of),
                            def: c.def.max(0),
                            effect: false,
                            not_trap: false,
                            name: 0,
                        }
                    } else { crate::state::TrapMonster {
                        race: index(&RACES, self.races_of(of)),
                        attribute: index(&ALL_ATTRIBUTES, self.attributes_of(of)),
                        level: self.level_of(of),
                        atk: self.atk(of),
                        def: self.def(of),
                        effect: false,
                        not_trap: false,
                        name: 0,
                    } };
                    if let Some(r) = self.summon_token(me, token, position, ctx.card, ev) {
                        if let Some(m) = self.field_card_mut(r) {
                            m.trap_monster = Some(as_monster);
                        }
                        done.push(r);
                    }
                }
                st.stack.push(Value::Cards(done));
            }
            "roll_and_choose" => {
                let n = as_int(st.stack.pop()).clamp(1, 6) as usize;
                if ctx.declared.is_empty() {
                    let Some(rolls) = self.rolls_kept(me, n, ev) else {
                        st.stack.push(Value::Int(n as i32));
                        st.pc = at;
                        return false;
                    };
                    let mut results: Vec<u16> = rolls.into_iter().map(u16::from).collect();
                    results.dedup();
                    self.declaring = Some((me, ctx.card, DeclareKind::Option, results.iter().map(|r| r.to_string()).collect(), results));
                    st.stack.push(Value::Int(n as i32));
                    st.pc = at;
                    return false;
                }
                st.rolled = i32::from(ctx.declared.remove(0));
                st.stack.push(Value::Int(st.rolled));
            }
            "declare_name" => {
                let monsters = as_int(st.stack.pop());
                let who = as_players(st.stack.pop());
                if ctx.declared.is_empty() {
                    self.lasting.declared_name = None;
                    self.lasting.declaring_name = Some(monsters != 0);
                    self.declaring = Some((who.first().copied().unwrap_or(me), ctx.card, DeclareKind::Name, Vec::new(), Vec::new()));
                    st.stack.push(Value::Players(who));
                    st.stack.push(Value::Int(monsters));
                    st.pc = at;
                    return false;
                }
                ctx.declared.remove(0);
            }
            "declare_number" => {
                let to = as_int(st.stack.pop());
                let from = as_int(st.stack.pop());
                let who = as_players(st.stack.pop());
                if ctx.declared.is_empty() {
                    let values: Vec<u16> = (from..=to).map(|n| n as u16).collect();
                    let labels = values.iter().map(|n| format!("Level {n}")).collect();
                    self.declaring = Some((who.first().copied().unwrap_or(me), ctx.card, DeclareKind::Option, labels, values));
                    st.stack.push(Value::Players(who));
                    st.stack.push(Value::Int(from));
                    st.stack.push(Value::Int(to));
                    st.pc = at;
                    return false;
                }
                self.lasting.declared_number = i32::from(ctx.declared.remove(0));
            }
            "union_attack" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(f) = self.field_card(r).filter(|f| f.position.is_face_up()) {
                        let entry = (f.uid, r.player, self.turn, None);
                        self.union_attacks.push(entry);
                    }
                }
            }
            "double_battle_damage_to" => {
                for p in as_players(st.stack.pop()) {
                    self.double_damage[p] = true;
                }
            }
            "no_draw_next_draw_phase" => {
                for p in as_players(st.stack.pop()) {
                    self.draw_locks[p] = Some(turn);
                }
            }
            "return_control_to_owners" => {
                for r in as_cards(st.stack.pop()) {
                    if r.loc == Location::Monster {
                        self.return_control(r, ev);
                    }
                }
            }
            "add_spell_counters" | "remove_spell_counters" => {
                let mut n = as_int(st.stack.pop()).max(0) as u32;
                let mut removed = 0;
                // A cost paid with some from the Duel Spirit (Ley Line).
                if name == "remove_spell_counters" && ctx.paying {
                    let k = self.lasting.sigils.from_spirit.take().unwrap_or(0).min(n);
                    n -= k;
                    removed = self.take_from_spirit(me, k);
                }
                for r in as_cards(st.stack.pop()) {
                    if name == "add_spell_counters" {
                        self.add_spell_counters(r, n);
                    } else if let Some(f) = self.field_card_mut(r) {
                        removed += n.min(f.spell_counters);
                        f.spell_counters = f.spell_counters.saturating_sub(n);
                    }
                }
                self.counters_removed(me, removed);
            }
            "remove_field_spell_counters" => {
                let n = as_int(st.stack.pop()).max(0) as u32;
                let p = as_players(st.stack.pop()).first().copied().unwrap_or(me);
                self.remove_field_spell_counters(p, n);
            }
            "must_attack_this_turn" | "attack_all_this_turn" | "only_attacker_this_turn" | "negate_destroyed_this_turn" => {
                for r in as_cards(st.stack.pop()) {
                    let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) else { continue };
                    match name {
                        "must_attack_this_turn" => self.lasting.must_attack.push((t, turn)),
                        "attack_all_this_turn" => self.lasting.attack_all_turn.push((t, turn)),
                        "only_attacker_this_turn" => self.lasting.only_attacker.push((r.player, t, turn)),
                        _ => self.lasting.negating_attacker.push((t, turn)),
                    }
                }
            }
            "must_attack_only" => {
                if let Some(t) = as_cards(st.stack.pop()).into_iter().find(|r| r.loc == Location::Monster).and_then(|r| self.tracked(r)) {
                    self.lasting.attack_only = Some((opponent(me), t, turn));
                    // With Absolute End, the last to resolve applies.
                    self.lasting.direct_attacks.retain(|&(p, t)| !(p == opponent(me) && t == turn));
                }
            }
            "attack_only_this_turn" => {
                for r in as_cards(st.stack.pop()) {
                    if r.loc == Location::Monster
                        && let Some(t) = self.tracked(r)
                    {
                        self.lasting.taunts.push((opponent(r.player), t, turn));
                    }
                }
            }
            "attacks_become_direct" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.direct_attacks.push((p, turn));
                    // With Staunch Defender, the last to resolve applies.
                    if self.lasting.attack_only.is_some_and(|(q, _, t)| q == p && t == turn) {
                        self.lasting.attack_only = None;
                    }
                    if self.attacking().is_some_and(|(a, _)| a.player == p) {
                        self.make_attack_direct(ev);
                    }
                }
            }
            "negate_defense_position_this_turn" => self.lasting.defense_negated = Some(turn),
            "no_damage_from_opponent_this_turn" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_opponent_damage.push((p, turn));
                }
            }
            "draws_go_to_graveyard" => {
                if let Some(k) = ctx.trigger_card.and_then(|t| self.chain.iter().rposition(|l| l.source == t)) {
                    self.lasting.draws_milled.push(k);
                }
            }
            "greed_damage" => {
                let n = as_int(st.stack.pop()).max(0);
                let uid = ctx.this.and_then(|t| self.field_card(t)).map(|f| f.uid);
                let mut drew = [0i32; 2];
                for d in self.lasting.effect_draws.iter().filter(|d| Some(d.0) == uid && d.2 == turn) {
                    drew[d.1] += d.3 as i32;
                }
                // Both at the same time.
                for p in 0..2 {
                    self.take_damage(p, n * drew[p], false, ev);
                }
            }
            "attack_again" => {
                if let Some(t) = as_cards(st.stack.pop()).into_iter().find(|&r| face_up(self, r)).and_then(|r| self.tracked(r)) {
                    self.lasting.chain_attack = Some((t, turn, self.battles));
                }
            }
            "boost_original_this_turn" => {
                let def = as_int(st.stack.pop());
                let atk = as_int(st.stack.pop());
                for r in as_cards(st.stack.pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if face_up(self, r)
                        && let Some(t) = self.tracked(r)
                    {
                        let (a, d) = (self.original_atk_now(r), self.original_def_now(r));
                        self.lasting.turn_base_atk.push((t, turn, (a + atk).max(0)));
                        self.lasting.turn_base_def.push((t, turn, (d + def).max(0)));
                    }
                }
            }
            "original_def_this_turn" => {
                let n = as_int(st.stack.pop());
                for r in as_cards(st.stack.pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if face_up(self, r)
                        && let Some(t) = self.tracked(r)
                    {
                        self.lasting.turn_base_def.push((t, turn, n.max(0)));
                    }
                }
            }
            "swap_original_atk" => {
                let b = as_cards(st.stack.pop());
                let a = as_cards(st.stack.pop());
                if let (Some(&a), Some(&b)) = (a.first(), b.first())
                    && let (Some(ta), Some(tb)) = (self.tracked(a).filter(|_| a.loc == Location::Monster), self.tracked(b).filter(|_| b.loc == Location::Monster))
                {
                    let (oa, ob) = (self.original_atk_now(a), self.original_atk_now(b));
                    let kept = [a, b].map(|r| self.stats_kept(r));
                    if !kept[0] {
                        self.lasting.turn_base_atk.push((ta, turn, ob));
                    }
                    if !kept[1] {
                        self.lasting.turn_base_atk.push((tb, turn, oa));
                    }
                }
            }
            "no_spell_cards" => {
                for p in as_players(st.stack.pop()) {
                    self.lasting.no_spells.push((p, turn + 1));
                }
            }
            "lp_become_zero" => {
                for p in 0..2 {
                    let delta = -self.players[p].lp;
                    self.players[p].lp = 0;
                    ev.push(Event::LpChanged { player: p, delta, lp: 0, battle: false, burn: false });
                }
                match [0, 1].map(|p| self.saved_at_zero(p, ev)) {
                    [false, false] => self.finish(DuelResult::Draw, ev),
                    [true, true] => {}
                    [first, _] => self.finish(DuelResult::Win { winner: usize::from(!first), reason: WinReason::LifePoints }, ev),
                }
            }
            "set_def_this_turn" => {
                let n = as_int(st.stack.pop());
                for r in as_cards(st.stack.pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    if face_up(self, r)
                        && let Some(m) = self.field_card_mut(r)
                    {
                        m.turn_def = Some((n, turn));
                    }
                }
            }
            "switch_stats_while_face_up" => {
                let by = ctx.this.and_then(|t| self.tracked(t));
                let until = if self.turn_player == me { turn + 1 } else { turn + 2 };
                for r in as_cards(st.stack.pop()).into_iter().filter(|&r| !self.stats_kept(r)).collect::<Vec<_>>() {
                    let Some(by) = by.filter(|_| face_up(self, r)) else { continue };
                    let (atk, def) = (self.atk(r), self.def(r));
                    // What it was set to for this turn is switched with the
                    // rest.
                    if let Some(m) = self.field_card_mut(r) {
                        m.turn_atk = None;
                        m.turn_def = None;
                    }
                    let (from_atk, from_def) = (self.atk(r), self.def(r));
                    if let Some(m) = self.field_card_mut(r) {
                        m.switched.push(crate::state::Switched { by, until, atk: def - from_atk, def: atk - from_def });
                    }
                }
            }
            "share_lp" => {
                let half = (self.players[0].lp + self.players[1].lp) / 2;
                for p in 0..2 {
                    let delta = half - self.players[p].lp;
                    if delta != 0 {
                        self.players[p].lp = half;
                        ev.push(Event::LpChanged { player: p, delta, lp: half, battle: false, burn: false });
                    }
                }
            }
            // The Wicked Avatar: no Spell or Trap Card activations for those
            // players until the end of their n-th turn from now.
            "no_spell_trap_activations_for" => {
                let n = as_int(st.stack.pop());
                for p in as_players(st.stack.pop()) {
                    let mut left = n;
                    let mut t = turn;
                    while left > 0 {
                        self.lasting.no_spell_trap_use.push((p, t));
                        if (t - turn) % 2 == 0 && p == self.turn_player || (t - turn) % 2 == 1 && p != self.turn_player {
                            left -= 1;
                        }
                        t += 1;
                    }
                }
            }
            // Level Conversion Lab: the Level of those cards is `n` this turn.
            "set_level_this_turn" => {
                let n = as_int(st.stack.pop()).clamp(1, 12) as u8;
                for r in as_cards(st.stack.pop()) {
                    if let Some(t) = self.tracked(r) {
                        self.lasting.level_down.retain(|&(u, turn_of, _)| !(u == t.uid && turn_of == turn));
                        self.lasting.level_set.push((t.uid, turn, n));
                    }
                }
            }
            "grow" => {
                let max = as_int(st.stack.pop());
                let n = as_int(st.stack.pop());
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        let had = m.grown_by.iter().find(|g| g.0 == ctx.card).map_or(0, |g| g.1);
                        let more = n.min(max - had);
                        if more > 0 {
                            m.grown_by.retain(|g| g.0 != ctx.card);
                            m.grown_by.push((ctx.card, had + more));
                            m.boosts.push((more, 0, u32::MAX));
                        }
                    }
                }
            }
            "flip_summonable_again" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && !m.position.is_face_up() && m.flip_summoned == Some(turn)) {
                        m.flip_summoned = None;
                        m.position_changed_this_turn = false;
                    }
                }
            }
            "banish_when_it_leaves" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.banish_leaving = true;
                    }
                }
            }
            "also_treated_as" => {
                let race = as_int(st.stack.pop()).max(0) as u8;
                for r in as_cards(st.stack.pop()) {
                    if let Some(m) = self.field_card_mut(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up()) {
                        m.also_race = Some(race);
                    }
                }
            }
            "lower_hand_levels_this_turn" => {
                let n = as_int(st.stack.pop());
                for p in as_players(st.stack.pop()) {
                    for c in self.players[p].hand.cards().to_vec() {
                        self.lasting.level_down.push((c.uid, turn, n));
                    }
                }
            }
            "no_activation_this_turn" => {
                for r in as_cards(st.stack.pop()) {
                    if let Some(t) = self.tracked(r) {
                        self.lasting.no_activation.push((t, turn));
                    }
                }
            }
            "banish_kept" | "banish_until_end_phase" | "banish_until_end_phase_doubled" => {
                let what = as_cards(st.stack.pop());
                let by = ctx.this.and_then(|t| self.tracked(t)).map(|t| t.uid).filter(|_| name == "banish_kept");
                let done = self.banish_kept(&what, by, name != "banish_kept", name == "banish_until_end_phase_doubled", me, ev);
                st.stack.push(Value::Cards(done));
            }
            "return_to_field" => {
                let what = as_cards(st.stack.pop());
                self.return_kept(&what, ev);
            }
            "to_extra_deck_at_end_phase" | "cannot_attack_directly" => {
                for r in as_cards(st.stack.pop()) {
                    let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) else { continue };
                    if name == "cannot_attack_directly" {
                        self.lasting.no_direct.push(t);
                    } else {
                        self.lasting.to_extra_at_end.push((t, turn));
                    }
                }
            }
            "mount_rider" => {
                if !self.mount_rider(ctx, ev) {
                    st.pc = at;
                    return false;
                }
            }
            "change_mount" => {
                let cards = as_cards(st.stack.pop());
                if let Some(&r) = cards.first()
                    && !self.change_mount(r, ctx, ev)
                {
                    st.stack.push(Value::Cards(cards));
                    st.pc = at;
                    return false;
                }
            }
            "swallow_spell" => {
                let cards = as_cards(st.stack.pop());
                if let Some(&r) = cards.first()
                    && !self.swallow_spell(r, ctx, ev)
                {
                    st.stack.push(Value::Cards(cards));
                    st.pc = at;
                    return false;
                }
            }
            "equip_swallowed" => {
                let host = as_cards(st.stack.pop());
                let what = as_cards(st.stack.pop());
                if let (Some(&r), Some(&host)) = (what.first(), host.first())
                    && self.can_swallow(host, me)
                {
                    self.equip_swallowed(r, host, me, ev);
                }
            }
            "fusion_summon_one_of" => {
                let cards = as_cards(st.stack.pop());
                if !self.fuse_one_of(&cards, ctx, ev) {
                    st.stack.push(Value::Cards(cards));
                    st.pc = at;
                    return false;
                }
            }
            "add_to_tally" => {
                if let Some(t) = ctx.this {
                    self.add_to_tally(t);
                }
            }
            "apply_spell" => {
                if let Some(&r) = as_cards(st.stack.pop()).first() {
                    self.apply_spell(r, me);
                }
            }
            "breathe" => {
                let targets = as_cards(st.stack.pop());
                let rank = ctx.this.map_or(0, |t| self.rank_at(t));
                let Some(burnt) = self.breathe(&targets, rank, ctx, ev) else {
                    st.stack.push(Value::Cards(targets));
                    st.pc = at;
                    return false;
                };
                st.stack.push(Value::Cards(burnt));
            }
            "burnt_column" => {
                let rank = ctx.this.map_or(0, |t| self.rank_at(t));
                let Some(cards) = self.burnt_column(rank, ctx) else {
                    st.pc = at;
                    return false;
                };
                st.stack.push(Value::Cards(cards));
            }
            "close_zones" => {
                let zones: Vec<CardRef> = as_cards(st.stack.pop()).into_iter().filter(|r| r.player != me).collect();
                self.close_zones(&zones, me);
            }
            "close_burnt_zones" => self.close_zones(&Self::zones_of(ctx.news.amount), me),
            "move_to_another_zone" => {
                let cards = as_cards(st.stack.pop());
                if let Some(&r) = cards.first()
                    && !self.move_to_zone(r, ctx)
                {
                    st.stack.push(Value::Cards(cards));
                    st.pc = at;
                    return false;
                }
            }
            "clear_spell_counters" => {
                let cards = as_cards(st.stack.pop());
                if let Some((labels, values)) = self.clear_spell_counters(me, &cards, &ctx.declared) {
                    self.declaring = Some((me, ctx.card, DeclareKind::Option, labels, values));
                    st.stack.push(Value::Cards(cards));
                    st.pc = at;
                    return false;
                }
                ctx.declared.clear();
            }
            _ => debug_assert!(false, "act `{name}`"),
        }
        true
    }

    /// The Type printed on the monster at `r`.
    fn printed_race(&self, r: CardRef) -> Vec<String> {
        self.card_at(r).and_then(|id| self.card(id)).and_then(|c| c.race.clone()).into_iter().collect()
    }

    /// `p` Special Summons one `token` by the effect of the card `by`: where
    /// it is, if there was a zone.
    pub(super) fn summon_token(&mut self, p: PlayerId, token: CardId, position: Position, by: CardId, ev: &mut Vec<Event>) -> Option<CardRef> {
        let zone = self.place_monster(p, crate::pile::Card::fresh(token), position)?;
        let r = CardRef::monster(p, zone);
        if let Some(m) = self.field_card_mut(r) {
            m.special = true;
            m.summoned_by = Some(by);
            m.proper = true;
        }
        self.players[p].summoned_this_turn = true;
        ev.push(Event::SpecialSummon { player: p, card: token, zone });
        self.spawned.push(Todo::SummonDone { r, card: token, kind: SummonKind::Special });
        Some(r)
    }

    /// The Union Monster at `what` goes to a Spell & Trap Zone of `me`'s,
    /// equipped to the monster at `host` (`how`: by its own effect, or as
    /// Union Rider's). A host gone, or no zone for it: it goes to the GY.
    fn union_equip(&mut self, what: CardRef, host: Option<CardRef>, how: u8, me: PlayerId, ev: &mut Vec<Event>) {
        // From the hand or Deck: Union Buster.
        let elsewhere = matches!(what.loc, Location::Hand | Location::Deck) && self.card_at(what).is_some();
        if !elsewhere && (what.loc != Location::Monster || self.field_card(what).is_none()) {
            return;
        }
        let used = self.field_card(what).and_then(|f| f.union_used);
        let host_is = host.filter(|&h| h != what && h.loc == Location::Monster && self.field_card(h).is_some_and(|m| m.position.is_face_up())).and_then(|h| self.tracked(h));
        let (Some(host_is), Some(zone)) = (host_is, self.players[me].free_spell_trap_zone()) else {
            if !elsewhere {
                self.send_to_grave(what, ev);
            }
            return;
        };
        let owner = self.owner_of(what);
        let Some((moved, _)) = self.take(what, ev) else { return };
        let card = moved.id;
        self.not_to_grave(card);
        if let Some(i) = self.leaving_monsters.iter().position(|&(c, _)| c == card) {
            self.leaving_monsters.remove(i);
        }
        let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
        f.owner = (owner != me).then_some(owner);
        f.equipped_to = Some(host_is);
        f.union = how;
        f.union_used = used;
        self.players[me].spell_traps[zone] = Some(f);
        let Some(to) = self.find(host_is) else { return };
        ev.push(Event::Equip { player: me, card, to });
        if let Some(m) = self.card_at(to) {
            self.spawn_trigger(to, m, Trigger::Equipped, Some(CardRef::spell_trap(me, zone)));
            self.happenings.push(Happening::Equipped { at: to, card: m });
            self.equip_news(me, card, false);
        }
    }
}

impl Duel {
    /// Guardian Elma: the Equip Spell at `what` (in a GY) goes face-up to
    /// `me`'s field and equips the monster at `host`, as its own resolution
    /// would, without being activated. Nothing if it no longer fits or
    /// there is no zone.
    pub(super) fn equip_from_pile(&mut self, what: CardRef, host: CardRef, me: PlayerId, ev: &mut Vec<Event>) {
        if !matches!(what.loc, Location::Grave | Location::Deck) || !self.equip_fits(what, host, me) {
            return;
        }
        let Some(zone) = self.players[me].free_spell_trap_zone() else { return };
        let host_is = self.tracked(host);
        let owner = what.player;
        let Some((moved, _)) = self.take(what, ev) else { return };
        let card = moved.id;
        let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
        f.owner = (owner != me).then_some(owner);
        self.players[me].spell_traps[zone] = Some(f);
        ev.push(Event::Placed { player: me, card });
        let at = CardRef::spell_trap(me, zone);
        let host = host_is.and_then(|t| self.find(t));
        if host.is_none_or(|h| self.equip_by_resolution(at, h, false, ev).is_err()) && self.holds(at, card) {
            self.send_to_grave(at, ev);
        }
    }

    /// Double Spell: the Spell at `r` (in the opponent's GY) is used by
    /// `me`. One that stays on the field (Equip, Continuous, Field) goes
    /// face-up to `me`'s field first; nothing if it has no zone. Its
    /// effect waits for this link to finish (`copied`).
    pub(super) fn copy_spell(&mut self, r: CardRef, me: PlayerId, ev: &mut Vec<Event>) {
        use crate::card::Subtype;
        let Some(id) = self.card_at(r).filter(|_| r.loc == Location::Grave) else { return };
        let Some(effect) = self.activation_effect(id) else { return };
        let Some(data) = self.card(id) else { return };
        let stays = data.subtypes.iter().any(|s| matches!(s, Subtype::Equip | Subtype::Continuous));
        let field = data.subtypes.contains(&Subtype::Field);
        let trigger = data.effects[effect].trigger;
        let owner = r.player;
        let source = if stays {
            let Some(zone) = self.players[me].free_spell_trap_zone() else { return };
            let Some((moved, _)) = self.take(r, ev) else { return };
            let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
            f.owner = (owner != me).then_some(owner);
            self.players[me].spell_traps[zone] = Some(f);
            ev.push(Event::Placed { player: me, card: id });
            CardRef::spell_trap(me, zone)
        } else if field {
            let Some((moved, _)) = self.take(r, ev) else { return };
            if self.players[me].field_zone.is_some() {
                self.send_to_grave(CardRef::field_zone(me), ev);
            }
            let mut f = FieldCard::placed(moved, Position::FaceUpAttack, self.turn);
            f.owner = (owner != me).then_some(owner);
            self.players[me].field_zone = Some(f);
            ev.push(Event::FieldActivated { player: me, card: id });
            CardRef::field_zone(me)
        } else {
            r
        };
        let is = self.tracked(source);
        self.copied = Some(Pending { player: me, source, card: id, trigger, trigger_card: None, is, trigger_id: None, effect, news: News::default(), order: 0 });
    }
}
