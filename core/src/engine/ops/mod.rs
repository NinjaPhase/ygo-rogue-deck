//! Running an effect's operations.

use super::*;

mod movement;
mod summon;
mod stats;
mod battle;
mod control;
mod flow;
mod sets;
mod duel;

/// What the operations loop does after one operation.
pub(super) enum OpFlow {
    /// Go on, with this many cards affected (`ctx.done`).
    Next(usize),
    /// Go on, leaving `ctx.done` as it was.
    Skip,
    /// Stop running the operations.
    Stop,
}

impl Duel {
    /// Whether an effect of card `card`, used by `me`, can act on the card
    /// at `r`. Resolving drops the cards it can't reach, and activating
    /// needs one it can.
    pub(in crate::engine) fn effect_reaches(&self, r: CardRef, card: CardId, me: PlayerId) -> bool {
        // The Legendary Fisherman with Umi, Normal Barrier: Spell effects
        // don't reach it.
        !(self.card(card).is_some_and(|c| c.kind == CardKind::Spell) && self.unaffected_by_spells(r, Some(me)))
            // Blue-Eyes Radiance: other cards' effects don't reach it.
            && !self.phs_unaffected(r, card)
            // Level Up Chain: monster effects don't reach them.
            && !self.sigf_monster_effect_immune(r, card, me)
            // Blessing of Mars: Spell and Trap Cards don't reach them.
            && !self.arc_spell_trap_immune(r, Some(card), Some(me))
    }

    /// Carry out operations for `ctx.me`.
    /// A `pick` waiting on a player stops them: the rest is kept in
    /// `suspended` (each level adds what follows it).
    pub(in crate::engine) fn run_ops(&mut self, ops: &[Operation], ctx: &mut Ctx, ev: &mut Vec<Event>) {
        let before = self.acting.replace(ctx.me);
        let card_before = self.sod.acting_card.replace(ctx.card);
        let banishing = self.banishing;
        self.run_ops_inner(ops, ctx, ev);
        self.acting = before;
        self.sod.acting_card = card_before;
        self.banishing = banishing;
        self.flipped_out.clear();
    }

    pub(in crate::engine) fn run_ops_inner(&mut self, ops: &[Operation], ctx: &mut Ctx, ev: &mut Vec<Event>) {
        for (i, op) in ops.iter().enumerate() {
            if self.is_over() {
                break;
            }
            if self.link_waiting() {
                if let Some((rest, _)) = self.suspended.as_mut() {
                    rest.extend_from_slice(&ops[i..]);
                }
                return;
            }
            let me = ctx.me;
            // Banisher of the Light applies to everything one operation
            // moves, even if it leaves with them (ygopro fixes the redirect
            // before the cards move).
            self.banishing = Some(self.banisher_active());
            self.flipped_out.clear();
            let mut picked = op_what(op).map(|w| self.select(w, ctx)).unwrap_or_default();
            if let Some(Selector::Random { count, .. }) = op_what(op) {
                picked.shuffle(&mut self.rng);
                picked.truncate(*count);
            }
            if !ctx.paying {
                let card = ctx.card;
                picked.retain(|&r| self.effect_reaches(r, card, me));
            }
            // Necrovalley: cards in a GY stay there.
            if picked.iter().any(|r| r.loc == Location::Grave) {
                let ignore = self.ignores_grave_lock(ctx.card);
                picked.retain(|&r| !self.grave_locked(r, ignore));
            }
            if op_what(op).is_some() {
                ctx.last_ids = picked.iter().filter_map(|&r| Some((r.player, self.card_at(r)?))).collect();
            }
            let done = picked.len();
            let flow = match op {
                Operation::Destroy { .. }
                | Operation::SendToGrave { .. }
                | Operation::Banish { .. }
                | Operation::ReturnToHand { .. }
                | Operation::AddToHand { .. }
                | Operation::Discard { .. }
                | Operation::DiscardRandom { .. }
                | Operation::Tribute { .. }
                | Operation::ExcavateTop { .. }
                | Operation::Draw { .. }
                | Operation::ToDeck { .. }
                | Operation::OrderTop { .. }
                | Operation::ShuffleDeck { .. }
                | Operation::ShuffleHand { .. }
                | Operation::BanishRandom { .. }
                | Operation::PlaceInOrder { .. }
                | Operation::BanishFor { .. }
                | Operation::ShuffleDeckOf { .. }
                | Operation::ExcavateUntil { .. }
                | Operation::Mill { .. }
                | Operation::MillTurnPlayer { .. }
                | Operation::ReverseDecks => self.movement_op(op, ctx, me, picked, done, ev),
                Operation::SetFaceDown { .. }
                | Operation::SpecialSummon { .. }
                | Operation::FusionSummon { .. }
                | Operation::RitualSummon
                | Operation::RitualSummonExact
                | Operation::TributeAsOwn { .. }
                | Operation::ExtraSummon
                | Operation::Token { .. }
                | Operation::DeFuse { .. }
                | Operation::SetCard { .. }
                | Operation::Namesakes { .. }
                | Operation::SummonEquip { .. }
                | Operation::UseNormalSummon => self.summon_op(op, ops, i, ctx, me, picked, done, ev),
                Operation::DoubleBaseAtk { .. }
                | Operation::FieldBoost { .. }
                | Operation::BoostUntilEnd { .. }
                | Operation::SwapAtkDef { .. }
                | Operation::ReverseBoosts
                | Operation::Halve { .. }
                | Operation::RemoveCounters { .. }
                | Operation::HalveBaseAtk { .. }
                | Operation::SwapBaseAtk
                | Operation::CompareLevels { .. }
                | Operation::SetRaceUntilEnd { .. } => self.stats_op(op, ctx, me, picked, done, ev),
                Operation::ExtraBattlePhase
                | Operation::EndBattlePhase
                | Operation::NoAttackNextTurn { .. }
                | Operation::ZeroAtkThisBattle { .. }
                | Operation::NoBattleDamage { .. }
                | Operation::NoBattleDestruction { .. }
                | Operation::NoBattlePhase { .. }
                | Operation::ChangeAttacker { .. }
                | Operation::NegateAttack
                | Operation::DestroyAttackerAfterBattle
                | Operation::NoAttackWhile { .. }
                | Operation::Retarget
                | Operation::RedirectAttack
                | Operation::AttackDirectly
                | Operation::MustAttack { .. }
                | Operation::PiercingThisTurn { .. }
                | Operation::PiercingUntilEnd { .. }
                | Operation::ShieldUntilEnd { .. }
                | Operation::FusionBanishThisTurn { .. }
                | Operation::NoDirectAttack { .. }
                | Operation::AttackAll { .. }
                | Operation::SkipToEndPhase
                | Operation::ChangeDamage { .. }
                | Operation::ExtraAttackThisTurn { .. }
                | Operation::ProtectFromAttacks { .. }
                | Operation::OnBattleDamage { .. }
                | Operation::Battle { .. } => self.battle_op(op, ctx, me, picked, done, ev),
                Operation::ChangePosition { .. }
                | Operation::SwapPosition { .. }
                | Operation::LockAllPositions
                | Operation::SwapControl { .. }
                | Operation::MoveEquip
                | Operation::Flip { .. }
                | Operation::TogglePosition { .. }
                | Operation::Equip { .. }
                | Operation::TakeControl { .. }
                | Operation::GiveControl { .. }
                | Operation::SwitchPosition { .. }
                | Operation::MoveEquips { .. }
                | Operation::BecomeEquip { .. }
                | Operation::LockPosition { .. }
                | Operation::ReshuffleMonsters
                | Operation::MagicalHats
                | Operation::ShuffleSetMonsters
                | Operation::ExchangeControl { .. } => self.control_op(op, ctx, me, picked, done, ev),
                Operation::Coin { .. }
                | Operation::IfDone { .. }
                | Operation::If { .. }
                | Operation::Negate
                | Operation::Watch { .. }
                | Operation::FollowUp { .. }
                | Operation::Chance { .. }
                | Operation::Later { .. }
                | Operation::RaiseEvent { .. }
                | Operation::Bind
                | Operation::DieDestroyLevel
                | Operation::ForceActivate { .. }
                | Operation::NegateUntilEnd { .. }
                | Operation::Pick { .. }
                | Operation::RollDie { .. }
                | Operation::RollDice { .. }
                | Operation::ReturnAtEnd { .. }
                | Operation::UseSpell { .. }
                | Operation::DiceDuel
                | Operation::Call { .. }
                | Operation::DieDestroyZone => self.flow_op(op, ops, i, ctx, me, picked, done, ev),
                Operation::SwapAtkDefFor { .. }
                | Operation::SetStatUntilEnd { .. }
                | Operation::CoinCount { .. }
                | Operation::EquipBoostPerDone { .. }
                | Operation::LevelFromCost { .. }
                | Operation::TieMonster { .. }
                | Operation::SummonLevelBurn { .. }
                | Operation::EquipCard { .. }
                | Operation::Remember { .. }
                | Operation::AddCounters { .. }
                | Operation::RerollDie
                | Operation::DestroyAfterBattle { .. }
                | Operation::ForceAttackTarget { .. }
                | Operation::DirectAttackThisTurn { .. }
                | Operation::WinAfterTurns { .. }
                | Operation::SkipBattlePhase { .. }
                | Operation::LevelDown { .. }
                | Operation::Unequip
                | Operation::ActivationLock { .. }
                | Operation::AttackAgain
                | Operation::NoAttackThisTurn { .. }
                | Operation::NoTributeThisTurn { .. }
                | Operation::GainDefAsAtk { .. }
                | Operation::SealName
                | Operation::NoSummonThisTurn
                | Operation::SummonElseGrave { .. }
                | Operation::BothLpZero => self.sets_op(op, ctx, picked, ev),
                Operation::PayLp { .. }
                | Operation::RevealHand { .. }
                | Operation::Reveal { .. }
                | Operation::RevealTop { .. }
                | Operation::Damage { .. }
                | Operation::Recover { .. }
                | Operation::Win
                | Operation::ProtectTraps
                | Operation::Doom { .. }
                | Operation::DamageController { .. }
                | Operation::WinIfControls { .. }
                | Operation::ShieldGrave
                | Operation::HandTrap
                | Operation::SkipPhase { .. }
                | Operation::SkipTurn { .. }
                | Operation::SpellTrapLock
                | Operation::RevealRandom { .. }
                | Operation::ProtectSetCards
                | Operation::SpareMonsters
                | Operation::SwapLp
                | Operation::AdvanceTurnCount
                | Operation::HandLimit { .. }
                | Operation::NoSummonNextTurn { .. }
                | Operation::NoNormalOrFlipSummon { .. }
                | Operation::CountUp
                | Operation::BattleSafeUntilEnd { .. }
                | Operation::SkipDraw
                | Operation::DestroyShield { .. }
                | Operation::Lose { .. }
                | Operation::LoseLp { .. }
                | Operation::Jester { .. }
                | Operation::DrawDuel => self.duel_op(op, ctx, me, picked, done, ev),
                Operation::NoDamageThisTurn { .. }
                | Operation::AttacksDirectThisTurn { .. }
                | Operation::DrawsToGrave
                | Operation::NegateDefenseUntilEnd
                | Operation::NoAttackThisTurnNamed { .. } => self.sod_op(op, ctx, me, ev),
                Operation::DirectAttackNow
                | Operation::NoEffectDamageThisTurn { .. }
                | Operation::NoAttackTurns { .. }
                | Operation::ChangeAttribute { .. }
                | Operation::CopyAnswered
                | Operation::BoostByAtk { .. }
                | Operation::LockTargets
                | Operation::NegateTrapsUntilEnd { .. } => self.rds_op(op, ctx, me, picked, ev),
                Operation::NegateEffects { .. }
                | Operation::DoubleBattleDamageNow
                | Operation::NoAttacksThisTurn { .. }
                | Operation::NoDrawNextDrawPhase { .. }
                | Operation::DestroyDraws { .. } => self.fet_op(op, me, picked),
                Operation::SetBaseStats { .. }
                | Operation::ResetBoosts { .. }
                | Operation::TrapMonster { .. }
                | Operation::AverageLp
                | Operation::SwapDeckAndGrave { .. }
                | Operation::NoMonstersThisTurn { .. }
                | Operation::NoAttackForGood { .. }
                | Operation::LevelUp { .. }
                | Operation::ReturnToOwners
                | Operation::IfHeads { .. }
                | Operation::TrapAsNormal { .. }
                | Operation::EquipTaking { .. }
                | Operation::PerNegatedKind { .. }
                | Operation::UseGraveTrap { .. }
                | Operation::BoostBySumAtk { .. }
                | Operation::NoBattleDamageFrom { .. }
                | Operation::ReflectPlayer
                | Operation::NoSpecialSummonThisTurn
                | Operation::HandLevelBecomes { .. } => self.tlm_op(op, ctx, picked, ev),
                Operation::EffectProofUntilStandby { .. } | Operation::Mark { .. } | Operation::UseSigilEffect { .. } => {
                    self.sigb_op(op, me, ctx.card, picked)
                }
                Operation::HandLevelDown { .. }
                | Operation::AddCopyToHand { .. }
                | Operation::UnaffectedFor { .. } => self.phs_op(op, me, picked, ev),
                Operation::Grant { .. } => self.sigc_op(op, picked),
                Operation::ClockStrike { .. } | Operation::SummonCopy { .. } => self.sigf_op(op, ctx, me, ev),
                Operation::BanishTributeSummon
                | Operation::TreatAsMaterials { .. }
                | Operation::CopyNameAndStats { .. } => self.ss_op(op, ctx, me, picked, ev),
            };
            // A toss Let's Go Gambling may redo: the rest (this operation
            // first, to run again with the answer) waits.
            if self.gambling.is_some() && self.suspended.is_none() {
                self.suspended = Some((ops[i..].to_vec(), ctx.clone()));
                return;
            }
            match flow {
                OpFlow::Next(done) => ctx.done = done,
                OpFlow::Skip => {}
                OpFlow::Stop => return,
            }
        }
    }
}
