//! The save's side of the sigils with systems of their own (see
//! `rogue/choice.rs` and `rogue/systems.rs`): what needs the card pool or
//! the Deck. Answering a choice, rolling Relic Picker's offer and Bounty
//! List's objective, Pure Chaos's effect, and what happens around a duel.

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::card::{CardDb, CardId};
use crate::rogue::{self, ChoiceKind, Chosen, Fusion, RogueData};

use super::{SaveData, ShopError};

impl SaveData {
    /// The Deck (Main and Extra), one id per copy.
    pub fn deck_cards(&self) -> Vec<CardId> {
        self.deck.iter().chain(&self.extra).copied().collect()
    }

    /// Every card the player owns (trunk and Deck), each once.
    fn pool_ids(&self) -> Vec<CardId> {
        let mut out: Vec<CardId> = self.trunk.keys().copied().chain(self.deck_cards()).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Bring the run's sigil systems up to date, after anything that may
    /// have changed them (a sigil gained, a Deck edit, loading): Relic
    /// Picker's offer is rolled (or topped up, if a sigil on it was gained
    /// meanwhile), Bounty List's objective is rolled, and Pure Chaos keeps
    /// an effect that works with the Deck. Deterministic: the same save
    /// gets the same rolls.
    pub fn prepare_run(&mut self, db: &CardDb, data: &RogueData) {
        let Some(run) = self.rogue.as_ref() else { return };
        if run.is_over() {
            return;
        }
        // Relic Picker's offer.
        if let Some(p) = run.pending_choice().filter(|p| p.kind == ChoiceKind::Sigil).cloned() {
            let obtainable = data.obtainable(&run.all_sigils());
            let mut options: Vec<String> = p.options.iter().filter(|o| obtainable.contains(o)).cloned().collect();
            let want = p.count.max(1) as usize;
            if options.len() < want
                && let Some(aff) = self.affinity(db, data)
            {
                let pool = run.picker_pool(data, aff.offerable(), &options);
                let seed = run.between_seed(0x7069_636b, (run.sigils.len() + options.len()) as u64);
                let more = aff.sample(&pool, want - options.len(), &mut ChaCha8Rng::seed_from_u64(seed), &rogue::Tiers::new(), 1.0);
                options.extend(more);
            }
            let run = self.rogue.as_mut().expect("checked");
            match run.pending.first_mut() {
                // Nothing left to offer: the pick is lost.
                Some(_) if options.is_empty() => {
                    run.pending.remove(0);
                }
                Some(first) => first.options = options,
                None => {}
            }
        }
        let pool = self.pool_ids();
        let deck = self.deck_cards();
        let run = self.rogue.as_mut().expect("checked");
        if run.bounty.is_none() {
            let seed = run.between_seed(0x626f_756e, 0);
            run.roll_bounty(db, data, &pool, seed);
        } else if !run.held(data).any(|s| s.run.iter().any(|e| matches!(e, rogue::RunEffect::Bounty { .. }))) {
            run.bounty = None;
        }
        run.ensure_chaos(db, data, &deck);
    }

    /// Reroll the waiting Relic Picker offer (it has 1 reroll): new
    /// sigils, none of those shown when enough others are left. `Err`: no
    /// such offer, or no reroll left.
    pub fn reroll_choice(&mut self, db: &CardDb, data: &RogueData, seed: u64) -> Result<(), ShopError> {
        let aff = self.affinity(db, data).ok_or(ShopError::NotInShop)?;
        let run = self.rogue.as_ref().ok_or(ShopError::NotInShop)?;
        let p = run.pending_choice().filter(|p| p.kind == ChoiceKind::Sigil && p.rerolls > 0).ok_or(ShopError::SoldOut)?;
        let want = p.count.max(1) as usize;
        let fresh = run.picker_pool(data, aff.offerable(), &p.options);
        let pool = if fresh.len() >= want { fresh } else { run.picker_pool(data, aff.offerable(), &[]) };
        let options = aff.sample(&pool, want, &mut ChaCha8Rng::seed_from_u64(seed), &rogue::Tiers::new(), 1.0);
        let run = self.rogue.as_mut().expect("checked");
        let first = run.pending.first_mut().expect("checked");
        first.rerolls -= 1;
        first.options = options;
        Ok(())
    }

    /// Take sigil `id` from the waiting Relic Picker offer. Returns the
    /// fusion it completed. `Err`: not on offer.
    #[allow(clippy::result_unit_err)]
    pub fn take_offered_sigil(&mut self, db: &CardDb, data: &RogueData, id: &str) -> Result<Option<Fusion>, ()> {
        let run = self.rogue.as_mut().ok_or(())?;
        let fusion = run.take_offered_sigil(data, id)?;
        self.sigil_acquired(data, id, fusion.as_ref());
        self.prepare_run(db, data);
        Ok(fusion)
    }

    /// Answer the waiting Card Picker choice: card `id` goes to the card
    /// pool. `Err`: no such choice waits, or not a card that can be picked
    /// (unknown, or a Token).
    #[allow(clippy::result_unit_err)]
    pub fn pick_any_card(&mut self, db: &CardDb, data: &RogueData, id: CardId) -> Result<(), ()> {
        let run = self.rogue.as_mut().ok_or(())?;
        if run.pending_choice().is_none_or(|p| p.kind != ChoiceKind::Card) || db.get(id).is_none_or(|c| c.is_token()) {
            return Err(());
        }
        run.pending.remove(0);
        self.receive(id, None);
        self.prepare_run(db, data);
        Ok(())
    }

    /// Answer the waiting choice with `value`: an archetype Name Changer
    /// offers ([`rogue::archetypes`]), a Type, a coin face or a die number.
    /// `Err`: it doesn't answer the choice.
    #[allow(clippy::result_unit_err)]
    pub fn answer_choice(&mut self, db: &CardDb, data: &RogueData, value: Chosen) -> Result<(), ()> {
        if let Chosen::Archetype(a) = &value
            && !rogue::archetypes(db, data).iter().any(|x| x.eq_ignore_ascii_case(a))
        {
            return Err(());
        }
        self.rogue.as_mut().ok_or(())?.answer_choice(value)?;
        self.prepare_run(db, data);
        Ok(())
    }

    /// Mark card `id` of the Deck for Golden Card Sleeve (for good: it
    /// can't be changed). `Err`: no unmarked sleeve, or not in the Deck.
    #[allow(clippy::result_unit_err)]
    pub fn mark_golden_card(&mut self, data: &RogueData, id: CardId) -> Result<(), ()> {
        if !self.deck_cards().contains(&id) {
            return Err(());
        }
        self.rogue.as_mut().ok_or(())?.mark_card(data, id)
    }

    /// A Rogue duel is about to start: the run's sigil systems are brought
    /// up to date and Magic Mirror picks its copy. Call before building the
    /// duel from the run.
    pub fn begin_rogue_duel(&mut self, db: &CardDb, data: &RogueData, seed: u64) {
        self.prepare_run(db, data);
        let coins = self.coins;
        if let Some(run) = self.rogue.as_mut() {
            // Leaving a shop: its coins count towards the next deck offer.
            if run.shop.is_some() {
                run.coins_left_shop = coins;
            }
            run.begin_duel(data, seed);
        }
    }

    /// After a Rogue duel was recorded (`stats`: its): Bounty List's
    /// objective is settled and a new one rolled, Blank Relic becomes an
    /// Orb, and Pure Chaos rolls a new effect. Returns the fusion Blank
    /// Relic's Orb completed, if any.
    pub(super) fn after_rogue_duel(&mut self, stats: &rogue::DuelStats, db: &CardDb, data: &RogueData, seed: u64) -> Option<Fusion> {
        let deck = self.deck_cards();
        let run = self.rogue.as_mut()?;
        // Only this duel's bounty is the last one.
        run.last_bounty = run.bounty.take().map(|b| {
            let met = rogue::bounty_met(&b, stats);
            (b, met)
        });
        if run.is_over() {
            return None;
        }
        run.blank_became = None;
        let fusion = run.become_orb(data, db, &deck);
        run.fused_after_duel = fusion.clone();
        run.roll_chaos(db, data, &deck, seed ^ 0x6166_7465_72);
        self.prepare_run(db, data);
        fusion
    }
}
