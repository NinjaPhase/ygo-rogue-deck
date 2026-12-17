//! Operations handled by the rules of later sets: Dark Crisis, Invasion of Chaos, Ancient Sanctuary.

use super::*;

impl Duel {
    pub(super) fn sets_op(&mut self, op: &Operation, ctx: &mut Ctx, picked: Vec<CardRef>, ev: &mut Vec<Event>) -> OpFlow {
        let done;
        match op {
            Operation::SwapAtkDefFor { .. }
            | Operation::SetStatUntilEnd { .. }
            | Operation::CoinCount { .. }
            | Operation::EquipBoostPerDone { .. }
            | Operation::LevelFromCost { .. }
            | Operation::TieMonster { .. }
            | Operation::SummonLevelBurn { .. } => match self.ast_op(op, ctx, ev) {
                Some(n) => done = n,
                None => return OpFlow::Skip,
            },
            Operation::EquipCard { .. }
            | Operation::Remember { .. }
            | Operation::AddCounters { .. }
            | Operation::RerollDie
            | Operation::DestroyAfterBattle { .. }
            | Operation::ForceAttackTarget { .. }
            | Operation::DirectAttackThisTurn { .. }
            | Operation::WinAfterTurns { .. }
            | Operation::SkipBattlePhase { .. }
            | Operation::LevelDown { .. }
            | Operation::Unequip => done = self.dcr_op(op, &picked, ctx, ev),
            Operation::ActivationLock { .. }
            | Operation::AttackAgain
            | Operation::NoAttackThisTurn { .. }
            | Operation::NoTributeThisTurn { .. }
            | Operation::GainDefAsAtk { .. }
            | Operation::SealName
            | Operation::NoSummonThisTurn
            | Operation::SummonElseGrave { .. }
            | Operation::BothLpZero => {
                done = self.ioc_op(op, ctx, picked, ev);
            }
            _ => unreachable!("not a sets operation"),
        }
        OpFlow::Next(done)
    }
}
