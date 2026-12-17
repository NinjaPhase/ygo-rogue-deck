//! Rogue luck: weighted coins and dice (sigils Weighted Coins and Weighted
//! Dice, `DuelConfig::luck`) and tossing again (Let's Go Gambling,
//! `Static::RetryToss`). Every coin a player tosses and every die they
//! roll goes through here.

use super::*;

/// A toss Let's Go Gambling may redo, kept in the resolving effect's
/// `Ctx` while its player decides (`PromptKind::Retry`).
#[derive(Debug, Clone, Default)]
pub(super) struct Gamble {
    pub(super) coins: Vec<bool>,
    pub(super) dice: Vec<u8>,
    /// Whether the result wins the effect, where that is known (a coin
    /// toss that is won or lost): what the AI goes by.
    pub(super) good: Option<bool>,
    /// The decision: toss again (true) or keep (false).
    pub(super) again: Option<bool>,
}

impl Duel {
    /// One coin tossed by `p`: heads is true. Without luck, exactly the
    /// draw it always was; with a favoured face of weight `w`, that face
    /// counts as `w` faces against the other's 1 (upstream's
    /// `Duel.SetRogueWeight`).
    pub(super) fn toss_coin(&mut self, p: PlayerId) -> bool {
        match self.cfg.luck[p].coin {
            None => self.rng.gen_bool(0.5),
            Some((face, w)) => {
                let w = w.max(1);
                if self.rng.gen_range(0..w + 1) < w { face } else { !face }
            }
        }
    }

    /// One die rolled by `p` (1 to 6): the favoured number counts as `w`
    /// numbers against each other's 1.
    pub(super) fn roll_d6(&mut self, p: PlayerId) -> u8 {
        match self.cfg.luck[p].die {
            Some((n, w)) if (1..=6).contains(&n) => {
                let w = w.max(1);
                let x = self.rng.gen_range(0..w + 5);
                if x < w {
                    return n;
                }
                // The other five numbers, in order.
                let k = (x - w) as u8 + 1;
                if k >= n { k + 1 } else { k }
            }
            _ => self.rng.gen_range(1..=6),
        }
    }

    /// The toss the prompted player may redo (`PromptKind::Retry`): the
    /// coins tossed (heads true), the dice rolled, and whether that wins
    /// the effect where that is known.
    pub fn retry_toss(&self) -> Option<(&[bool], &[u8], Option<bool>)> {
        self.gambling?;
        let g = self.suspended.as_ref()?.1.gamble.as_ref()?;
        Some((&g.coins, &g.dice, g.good))
    }

    /// Whether `p` holds an unused Let's Go Gambling this turn.
    pub(super) fn can_retry(&self, p: PlayerId) -> bool {
        self.retried[p] != Some(self.turn) && self.statics().iter().any(|(o, _, s)| *o == p && *s == Static::RetryToss)
    }

    /// Spend `p`'s Let's Go Gambling for this turn.
    pub(super) fn spend_retry(&mut self, p: PlayerId) {
        self.retried[p] = Some(self.turn);
    }

    /// After a toss: whether `me` is asked to toss again (the effect then
    /// stops until they answer). Only inside a resolving chain link, which
    /// can wait; elsewhere the toss stands.
    /// Upstream: EVENT_TOSS_COIN_NEGATE / EVENT_TOSS_DICE_NEGATE ask with
    /// Duel.SelectYesNo after any toss by player 0. Here: tosses of a
    /// resolving effect, for either player holding the sigil; dice rolled
    /// until they differ or until not a 6 (Dice Jar, `DieDestroyZone`)
    /// aren't retried, and Archfiend protection dice retry by themselves
    /// (see `protected_from`).
    fn offer_retry(&mut self, me: PlayerId, ctx: &Ctx) -> bool {
        if ctx.link.is_none() || !self.can_retry(me) {
            return false;
        }
        self.gambling = Some((me, ctx.card));
        true
    }

    /// `me` tosses `n` coins for the resolving effect (one `CoinToss`
    /// event). `None`: they may toss again and are asked first; the
    /// operation stops and runs again once they answer.
    /// `wins` tells whether a result wins the effect, if that is known.
    pub(super) fn toss_coins(&mut self, me: PlayerId, n: u32, wins: Option<&dyn Fn(&[bool]) -> bool>, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<bool>> {
        // Divine Gambler: every coin shows the face chosen.
        if ctx.gamble.is_none() {
            let heads_win = wins.map(|w| w(&vec![true; n as usize]));
            let default = if heads_win == Some(false) { 0 } else { 1 };
            match self.sigf_choose_face(me, false, default, ctx) {
                None => return None,
                Some(Some(face)) => {
                    let results = vec![face == 1; n as usize];
                    self.tlm_chosen_toss(&results, ctx.link);
                    ev.push(Event::CoinToss { player: me, results: results.clone() });
                    return Some(results);
                }
                Some(None) => {}
            }
        }
        if let Some(g) = ctx.gamble.take() {
            if g.again != Some(true) {
                return Some(g.coins);
            }
            self.spend_retry(me);
            let results = self.tlm_toss(me, n, ctx.link, true, ev);
            ev.push(Event::CoinToss { player: me, results: results.clone() });
            return Some(results);
        }
        let results = self.tlm_toss(me, n, ctx.link, false, ev);
        ev.push(Event::CoinToss { player: me, results: results.clone() });
        if self.offer_retry(me, ctx) {
            let good = wins.map(|w| w(&results));
            ctx.gamble = Some(Gamble { coins: results, good, ..Default::default() });
            return None;
        }
        Some(results)
    }

    /// `me` rolls `count` dice for the resolving effect (one `DiceRolled`
    /// event each; with `rerollable`, Dice Re-Roll may roll each again, see
    /// `roll_die`). `None` as for [`Duel::toss_coins`].
    pub(super) fn roll_dice_for(&mut self, me: PlayerId, count: usize, rerollable: bool, ctx: &mut Ctx, ev: &mut Vec<Event>) -> Option<Vec<u8>> {
        let roll = |d: &mut Self, ev: &mut Vec<Event>| -> Vec<u8> {
            (0..count)
                .map(|_| {
                    if rerollable {
                        d.roll_die(me, ev)
                    } else {
                        let r = d.roll_d6(me);
                        ev.push(Event::DiceRolled { player: me, result: r });
                        r
                    }
                })
                .collect()
        };
        if let Some(g) = ctx.gamble.take() {
            if g.again != Some(true) {
                return Some(g.dice);
            }
            self.spend_retry(me);
            return Some(roll(self, ev));
        }
        // Divine Gambler: every die shows the number chosen.
        match self.sigf_choose_face(me, true, 6, ctx) {
            None => return None,
            Some(Some(n)) => {
                let dice = vec![n; count];
                for &d in &dice {
                    ev.push(Event::DiceRolled { player: me, result: d });
                }
                return Some(dice);
            }
            Some(None) => {}
        }
        let dice = roll(self, ev);
        if self.offer_retry(me, ctx) {
            ctx.gamble = Some(Gamble { dice, ..Default::default() });
            return None;
        }
        Some(dice)
    }
}
