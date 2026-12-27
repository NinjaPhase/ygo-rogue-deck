//! Coins tossed and dice rolled: every one goes through [`Duel::toss`],
//! which weighs them (Weighted Coins, Weighted Dice), lets their player
//! choose the results (Divine Gambler), and asks who may have them tossed or
//! rolled again (Let's Go Gambling; the cards Second Coin Toss and Dice
//! Re-Roll). Rules `coin-and-die-sigils`, `dice-re-roll`
//! (CARD_INTERPRETATIONS.md).

use super::*;
use crate::script::op::{event, players_rule};

/// Coins or dice of one toss or roll, waiting on a player.
#[derive(Debug, Clone, Default)]
pub(super) struct Rolling {
    die: bool,
    /// Whose each of them is, and how it landed (a coin: 1 heads, 0 tails).
    by: Vec<PlayerId>,
    results: Vec<Option<u8>>,
    /// What each player said theirs show (Divine Gambler).
    pub(super) chosen: [Option<u8>; 2],
    /// Who is being asked to have them tossed again and what lets them, and
    /// what they said.
    asked: Option<(PlayerId, Again)>,
    pub(super) answer: Option<bool>,
    declined: Vec<(PlayerId, Again)>,
}

/// What lets a player have them tossed or rolled again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Again {
    /// Let's Go Gambling: those the player's own effect tossed.
    Sigil,
    /// Second Coin Toss, Dice Re-Roll: anyone's.
    Card,
}

impl Duel {
    /// The first of `p`'s sigils with the rule `kind` (`op::players_rule`),
    /// and its number.
    fn luck_rule(&self, p: PlayerId, kind: i32) -> Option<(CardRef, i32)> {
        self.sigil_effects(p).find_map(|(at, c)| match *c {
            Continuous::PlayersRule { kind: k, n } if k == kind => Some((at, n)),
            _ => None,
        })
    }

    /// One coin of `p`'s: the face they chose for Weighted Coins counts as
    /// that many faces.
    fn toss_coin(&mut self, p: PlayerId) -> u8 {
        let favoured = self.luck_rule(p, players_rule::WEIGHTED_COINS).and_then(|(at, w)| Some((self.sigil_choice(at)?, w)));
        let heads = match favoured {
            None => rand::Rng::gen_bool(&mut self.rng, 0.5),
            Some((face, w)) => (rand::Rng::gen_range(&mut self.rng, 0..w + 1) < w) == face.eq_ignore_ascii_case("heads"),
        };
        heads as u8
    }

    /// One die of `p`'s: the number they chose for Weighted Dice counts as
    /// that many sides.
    fn roll_die(&mut self, p: PlayerId) -> u8 {
        let favoured = self.luck_rule(p, players_rule::WEIGHTED_DICE).and_then(|(at, w)| Some((self.sigil_choice(at)?.parse::<u8>().ok().filter(|n| (1..=6).contains(n))?, w)));
        let Some((n, w)) = favoured else { return rand::Rng::gen_range(&mut self.rng, 1..=6u8) };
        match rand::Rng::gen_range(&mut self.rng, 0..w + 5) - w {
            // The other five, in order.
            k @ 0.. => (k as u8 + 1) + u8::from(k as u8 + 1 >= n),
            _ => n,
        }
    }

    /// `n` dice rolled together by `me`, final; `None` while a player is
    /// asked about them (as [`Self::toss`]).
    pub(super) fn rolls_kept(&mut self, me: PlayerId, n: usize, ev: &mut Vec<Event>) -> Option<Vec<u8>> {
        self.toss(true, &vec![me; n], ev)
    }

    /// `n` coins tossed together by `me` (Heads: true), final; `None` as
    /// [`Self::toss`].
    pub(super) fn coins_kept(&mut self, me: PlayerId, n: usize, ev: &mut Vec<Event>) -> Option<Vec<bool>> {
        Some(self.toss(false, &vec![me; n], ev)?.into_iter().map(|c| c == 1).collect())
    }

    /// Coins or dice (`die`) tossed together by an effect of the first player
    /// of `by`, one for each of them (Dice Jar: the other's too). Only that
    /// player's sigils choose them, toss them again or answer them. It gives
    /// how they landed, once no player wants them tossed again. `None` while
    /// one must answer (`lasting.rolling`): the same call goes on from there.
    pub(super) fn toss(&mut self, die: bool, by: &[PlayerId], ev: &mut Vec<Event>) -> Option<Vec<u8>> {
        let turn = self.turn;
        let order = [self.turn_player, opponent(self.turn_player)];
        let mut t = self.lasting.rolling.take().unwrap_or_else(|| Rolling { die, by: by.to_vec(), results: vec![None; by.len()], ..Default::default() });
        if let Some((q, again)) = t.asked.take() {
            if t.answer.take() == Some(true) {
                match again {
                    Again::Sigil => self.lasting.sigils.gambled[q] = Some(turn),
                    Again::Card if !die => self.coin_redos.push((q, turn)),
                    Again::Card => {
                        if let Some(k) = self.lasting.dice_redo.iter().position(|&(p, at)| (p, at) == (q, turn)) {
                            self.lasting.dice_redo.remove(k);
                        }
                    }
                }
                t.results.fill(None);
            } else {
                t.declined.push((q, again));
            }
        }
        // Divine Gambler: what theirs show, the same on all of them.
        for q in order {
            let waits = t.by.first() == Some(&q) && t.chosen[q].is_none() && t.results.contains(&None);
            if let Some((at, _)) = self.luck_rule(q, players_rule::CHOOSES_RESULTS).filter(|_| waits) {
                let (labels, values) = if die { ((1..=6).map(|n: u16| n.to_string()).collect(), (1..=6).collect()) } else { (vec!["Heads".to_string(), "Tails".to_string()], vec![1, 0]) };
                self.declaring = Some((q, self.card_at(at).unwrap_or_default(), DeclareKind::Option, labels, values));
                self.lasting.rolling = Some(t);
                return None;
            }
        }
        let mut coins: Vec<(PlayerId, Vec<bool>)> = Vec::new();
        for i in 0..t.by.len() {
            if t.results[i].is_some() {
                continue;
            }
            let p = t.by[i];
            let result = match t.chosen[p] {
                Some(n) => n,
                // The other player's in a Dice Jar whose user chooses: just
                // random.
                None if die && t.chosen.iter().any(|c| c.is_some()) => rand::Rng::gen_range(&mut self.rng, 1..=6u8),
                None if die => self.roll_die(p),
                None => self.toss_coin(p),
            };
            t.results[i] = Some(result);
            if die {
                ev.push(Event::DiceRolled { player: p, result });
            } else if let Some((_, all)) = coins.iter_mut().find(|(q, _)| *q == p) {
                all.push(result == 1);
            } else {
                coins.push((p, vec![result == 1]));
            }
        }
        ev.extend(coins.into_iter().map(|(player, results)| Event::CoinToss { player, results }));
        t.chosen = [None; 2];
        let results: Vec<u8> = t.results.iter().map(|r| r.unwrap_or_default()).collect();
        for q in order {
            for again in [Again::Sigil, Again::Card] {
                let Some(card) = self.tosses_again(q, again, &t).filter(|_| !t.declined.contains(&(q, again))) else { continue };
                let shown: Vec<String> = results.iter().map(|&r| if die { r.to_string() } else { if r == 1 { "Heads" } else { "Tails" }.to_string() }).collect();
                let shown = shown.join(" and ");
                let question = match (again, die) {
                    (Again::Sigil, true) => format!("The die roll is {shown}. Roll again?"),
                    (Again::Sigil, false) => format!("The coin toss is {shown}. Toss again?"),
                    (Again::Card, true) => format!("The die roll is {shown}. Negate it and roll again?"),
                    (Again::Card, false) => "Redo the coin toss?".to_string(),
                };
                t.asked = Some((q, again));
                self.asking = Some((q, card, question));
                self.lasting.rolling = Some(t);
                return None;
            }
        }
        // It stands: Graceful & Skull Dice hears of it, once for those
        // rolled together, by the first.
        if die && let (Some(&q), Some(&n)) = (t.by.first(), results.first()) {
            self.sigils_hear(event::ROLLED_DIE, q, 0, None, News::amount(i32::from(n)));
        }
        Some(results)
    }

    /// The card or sigil that lets `q` have `t` tossed or rolled again now.
    fn tosses_again(&self, q: PlayerId, again: Again, t: &Rolling) -> Option<CardId> {
        let turn = self.turn;
        match again {
            Again::Sigil if t.by.first() == Some(&q) && self.lasting.sigils.gambled[q] != Some(turn) => self.luck_rule(q, players_rule::TOSSES_AGAIN).and_then(|(at, _)| self.card_at(at)),
            Again::Card if t.die => self.lasting.dice_redo.contains(&(q, turn)).then_some(self.lasting.redo_card),
            Again::Card if !self.coin_redos.contains(&(q, turn)) => {
                self.continuous().into_iter().find(|(p, _, c)| *p == q && matches!(c, Continuous::RedoCoinToss)).and_then(|(_, r, _)| self.card_at(r))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 6000;

    /// Player 0's `N` coins or dice, holding the sigil `id` chosen so (and
    /// player 1 holding `theirs`).
    fn tossed(die: bool, id: &str, choice: &str, theirs: bool) -> Vec<u8> {
        let db = CardDb::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db")).unwrap();
        let s = vec![SigilCard { id: id.into(), name: id.into(), choice: Some(choice.into()), carried: 0, place: 0, script: None }];
        let sigils = if theirs { [Vec::new(), s] } else { [s, Vec::new()] };
        let deck = vec![90357090; 40];
        let (mut d, _) = Duel::new(db, [deck.clone(), deck], DuelConfig { sigils, ..Default::default() }).unwrap();
        d.toss(die, &[0; N], &mut Vec::new()).expect("nobody is asked")
    }

    /// `n` of `N` is `num` in `den`, within 4 standard deviations.
    fn near(n: usize, num: f64, den: f64) -> bool {
        let (p, all) = (num / den, N as f64);
        (n as f64 - all * p).abs() < 4.0 * (all * p * (1.0 - p)).sqrt()
    }

    #[test]
    fn weighted_dice_are_three_times_as_likely_to_show_the_chosen_number() {
        for chosen in 1..=6u8 {
            let rolls = tossed(true, "weighted_dice", &chosen.to_string(), false);
            for n in 1..=6u8 {
                let count = rolls.iter().filter(|&&r| r == n).count();
                assert!(near(count, if n == chosen { 3.0 } else { 1.0 }, 8.0), "{n} with {chosen} chosen: {count}");
            }
        }
        let rolls = tossed(true, "weighted_dice", "4", true);
        assert!((1..=6u8).all(|n| near(rolls.iter().filter(|&&r| r == n).count(), 1.0, 6.0)), "the opponent's are theirs");
    }

    #[test]
    fn weighted_coins_are_twice_as_likely_to_show_the_chosen_face() {
        let heads = |choice: &str, theirs: bool| tossed(false, "weighted_coins", choice, theirs).iter().filter(|&&c| c == 1).count();
        assert!(near(heads("Heads", false), 2.0, 3.0));
        assert!(near(heads("Tails", false), 1.0, 3.0));
        assert!(near(heads("Heads", true), 1.0, 2.0));
    }
}
