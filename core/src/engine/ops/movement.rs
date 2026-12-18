//! Operations that move cards between zones: destroy, banish, send to the GY, return, add, discard, draw, mill.

use super::*;

impl Duel {
    pub(super) fn movement_op(&mut self, op: &Operation, ctx: &mut Ctx, me: PlayerId, mut picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::Destroy { only, damage_half_atk, banish, damage_to, to_deck_top, .. } => {
                self.banish_destroyed = *banish;
                self.rds.destroy_to_deck = *to_deck_top;
                self.replace_destroy(ctx.link, &mut picked, ev);
                // Rogue sigil Harpie Lady Sisters' Nest.
                self.sigf_survive_effect(&mut picked);
                let mut total = 0;
                done = 0;
                let all = picked.clone();
                // Face-up monsters before: who was destroyed together.
                let before: Vec<(CardRef, CardId)> = picked
                    .iter()
                    .filter(|r| r.loc == Location::Monster)
                    .filter_map(|&r| self.field_card(r).filter(|m| m.position.is_face_up()).map(|m| (r, m.card)))
                    .collect();
                for v in picked {
                    // A Union equipped to it is destroyed instead.
                    if let Some(sub) = self.union_substitute(v, true).filter(|u| !all.contains(u)) {
                        self.destroy(sub, ev);
                        continue;
                    }
                    if let Some(f) = only
                        && !self.matches(f, me, v, None)
                    {
                        // Not the right kind: show it and leave it.
                        if let Some(card) = self.field_card(v).filter(|m| !m.position.is_face_up()).map(|m| m.card) {
                            ev.push(Event::Revealed { player: v.player, card });
                        }
                        continue;
                    }
                    // Fusion Sword Murasame Blade, Heart of the Clear Water,
                    // a Magic Reflector counter.
                    let targeted = match op_what(op) {
                        Some(Selector::Targets) => true,
                        Some(Selector::Chosen { name }) => name != "cost",
                        _ => false,
                    };
                    if self.own_statics(v).contains(&Static::NoEffectDestruction)
                        || (targeted && v.loc == Location::Monster && self.equip_protected(v, false))
                    {
                        continue;
                    }
                    if let Some(m) = self.field_card_mut(v).filter(|m| m.shield > 0) {
                        m.shield -= 1;
                        continue;
                    }
                    if *damage_half_atk && v.loc == Location::Monster && self.field_card(v).is_some_and(|m| m.position.is_face_up()) {
                        total += self.atk(v);
                    }
                    if self.card_at(v).is_some() && !self.effect_proof(v, ctx) {
                        self.destroy(v, ev);
                        done += 1;
                    }
                }
                self.banish_destroyed = false;
                self.rds.destroy_to_deck = false;
                self.spawn_destroyed_with(&before);
                if total > 0 {
                    for p in damage_to.map_or(vec![me], |c| players_for(c, me)) {
                        self.change_lp(p, -(total / 2), ev);
                    }
                }
            }
            Operation::SendToGrave { .. } => {
                for (r, card, proper, owner) in self.take_all(&picked, ev) {
                    self.put_in_grave(owner, card, proper, r, ev);
                    ev.push(Event::SentToGrave { player: r.player, card });
                }
            }
            Operation::Banish { .. } => {
                // Kycoo: no banishing from a GY.
                if !self.can_banish_from_grave(me) {
                    picked.retain(|r| r.loc != Location::Grave);
                }
                done = 0;
                for (r, card, _, owner) in self.take_all(&picked, ev) {
                    if self.card(card).is_some_and(|c| c.is_token()) {
                        continue;
                    }
                    self.players[owner].banished.push(card);
                    ev.push(Event::Banished { player: r.player, card, by: me });
                    self.ioc_banished(owner, card);
                    done += 1;
                }
            }
            Operation::ReturnToHand { .. } => {
                let monsters: Vec<CardRef> = picked.into_iter().filter(|r| is_field(r.loc)).collect();
                done = monsters.len();
                ctx.last_ids.clear();
                let before = std::mem::replace(&mut self.rds.to_hand, true);
                let taken = self.take_all(&monsters, ev);
                self.rds.to_hand = before;
                for (r, card, _, owner) in taken {
                    if self.card(card).is_some_and(|c| !c.is_extra_deck()) {
                        ctx.last_ids.push((owner, card));
                    }
                    self.put_in_hand(owner, card, false, ev);
                    if r.loc == Location::Monster {
                        self.monster_to_hand(owner, card);
                    }
                    if self.effect_player == Some(opponent(owner)) {
                        self.happen(EventKind::ReturnedToHand, owner, None);
                    }
                }
            }
            Operation::AddToHand { lock_name, to, borrow, rest_to_grave, .. } => {
                // Mulligan's Offer: not from a Deck under it.
                let cards: Vec<CardRef> = picked
                    .into_iter()
                    .filter(|r| !is_field(r.loc))
                    .filter(|r| r.loc != Location::Deck || !self.deck_to_hand_blocked(r.player))
                    // Ashen Droll, amplified: nothing to that hand at all.
                    .filter(|r| !self.hand_add_blocked(to.map_or(r.player, |c| players_for(c, me)[0])))
                    .collect();
                done = cards.len();
                // Rogue sigil Gadget Call: one is Special Summoned instead,
                // after the others are added.
                let instead = self.ss_summon_instead(ctx.card, &cards);
                // Painful Choice: the other picks go to the GY at the
                // same time (Deck indices stay valid).
                let rest: Vec<CardRef> = ctx
                    .chosen
                    .iter()
                    .filter(|(n, _)| rest_to_grave.contains(n))
                    .flat_map(|(_, v)| v.iter().copied())
                    .filter(|r| !cards.contains(r))
                    .collect();
                let all: Vec<CardRef> = cards.iter().copied().chain(rest).collect();
                let mut taken = self.take_all(&all, ev);
                let (added, to_grave): (Vec<_>, Vec<_>) = taken.drain(..).partition(|(r, ..)| cards.contains(r));
                let (summoned, added): (Vec<_>, Vec<_>) = added.into_iter().partition(|(r, ..)| Some(*r) == instead);
                for (r, card, proper, owner) in to_grave {
                    self.put_in_grave(owner, card, proper, r, ev);
                    ev.push(Event::SentToGrave { player: owner, card });
                }
                for (r, card, _, owner) in added {
                    let holder = to.map_or(owner, |c| players_for(c, me)[0]);
                    if *lock_name {
                        self.players[holder].locked_names.push(card);
                    }
                    if *borrow && holder != owner {
                        self.players[holder].borrowed.push(card);
                    }
                    self.put_in_hand(holder, card, true, ev);
                    // Watapon.
                    if r.loc == Location::Deck && holder == owner {
                        let at = CardRef::hand(holder, self.players[holder].hand.len() - 1);
                        self.spawn_trigger(at, card, Trigger::AddedFromDeck, None);
                    }
                }
                for taken in summoned {
                    self.ss_summon_instead_of_add(taken, ctx, ev);
                }
            }
            Operation::Discard { .. } => {
                let cards: Vec<CardRef> = picked.into_iter().filter(|r| r.loc == Location::Hand).collect();
                done = cards.len();
                // Armed Dragon LV7: what it destroys depends on the ATK
                // of the monster sent.
                ctx.cost_atk += cards
                    .iter()
                    .filter_map(|&r| self.card_at(r).and_then(|id| self.card(id)))
                    .filter(|c| c.is_monster())
                    .map(|c| c.atk.max(0))
                    .sum::<i32>();
                self.discarding = true;
                for (r, card, _, owner) in self.take_all(&cards, ev) {
                    self.put_in_grave(owner, card, false, r, ev);
                    ev.push(Event::Discard { player: owner, card });
                    self.happen(EventKind::Discard, owner, None);
                }
                self.discarding = false;
            }
            Operation::DiscardRandom { to, count } => {
                done = 0;
                let count = self.amount(count, ctx).max(0);
                for p in players_for(*to, me) {
                    for _ in 0..count {
                        let n = self.players[p].hand.len();
                        if n == 0 {
                            break;
                        }
                        let i = self.rng.gen_range(0..n);
                        let card = self.players[p].hand.remove(i);
                        self.discarding = true;
                        self.put_in_grave(p, card, false, CardRef::hand(p, i), ev);
                        self.discarding = false;
                        ev.push(Event::Discard { player: p, card });
                        self.happen(EventKind::Discard, p, None);
                        done += 1;
                    }
                }
            }
            Operation::Tribute { .. } => {
                let monsters: Vec<CardRef> =
                    picked.into_iter().filter(|&r| r.loc == Location::Monster && self.can_tribute() && self.may_be_tributed(r)).collect();
                done = monsters.len();
                ctx.cost_atk += monsters.iter().map(|&r| self.atk(r)).sum::<i32>();
                self.ast_note_cost(ctx, &monsters);
                self.tributing = true;
                for (r, card, proper, owner) in self.take_all(&monsters, ev) {
                    self.put_in_grave(owner, card, proper, r, ev);
                    ev.push(Event::Tribute { player: r.player, card });
                }
                self.tributing = false;
            }
            Operation::ExcavateTop { count, summon, keep, face_down } => {
                // Like ygopro's Cyber Jar: the monsters are summoned at
                // the same time, then the rest go to the hand (or, not
                // picked to be summoned, to the GY). The Deck isn't
                // shuffled.
                let named = |names: &[String]| -> Vec<CardRef> {
                    ctx.chosen.iter().filter(|(n, _)| names.contains(n)).flat_map(|(_, v)| v.iter().copied()).collect()
                };
                let down = named(face_down);
                let kept = named(keep);
                let tp = self.turn_player;
                let mut summoned = Vec::new();
                let mut to_hand = Vec::new();
                let mut to_grave = Vec::new();
                for p in [tp, opponent(tp)] {
                    let n = (*count).min(self.players[p].deck.len());
                    for _ in 0..n {
                        let idx = self.players[p].deck.len() - 1;
                        let at = CardRef::new(p, Location::Deck, idx);
                        let fits = self.matches(summon, p, at, None) && self.may_summon(p, self.players[p].deck[idx], true);
                        let card = self.players[p].deck.pop().expect("counted");
                        if !fits {
                            to_hand.push((p, card));
                            continue;
                        }
                        let zone = self.players[p].free_monster_zone().filter(|_| keep.is_empty() || kept.contains(&at));
                        let Some(zone) = zone else {
                            to_grave.push((p, card, idx));
                            continue;
                        };
                        let pos = if !down.contains(&at) {
                            Position::FaceUpAttack
                        } else if self.no_set() {
                            Position::FaceUpDefense
                        } else {
                            Position::FaceDownDefense
                        };
                        summoned.push((self.place_special(p, zone, card, false, p, pos, ev), card));
                    }
                }
                done = summoned.len();
                for &(r, card) in &summoned {
                    self.spawn_summon_window(r);
                    self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                    ctx.summoned.push(r);
                }
                for (p, card) in to_hand {
                    self.put_in_hand(p, card, true, ev);
                }
                for (p, card, idx) in to_grave {
                    self.put_in_grave(p, card, false, CardRef::new(p, Location::Deck, idx), ev);
                    ev.push(Event::SentToGrave { player: p, card });
                }
            }
            Operation::Draw { count, to, until, done: by_done, reveal, per_last, amount } => {
                let mut drawn = Vec::new();
                for p in players_for(*to, me) {
                    let n = if let Some(a) = amount {
                        self.amount(a, ctx).max(0) as usize
                    } else if *until {
                        count.saturating_sub(self.players[p].hand.len())
                    } else if *per_last {
                        ctx.last_ids.iter().filter(|&&(owner, _)| owner == p).count()
                    } else if *by_done {
                        ctx.done
                    } else {
                        *count
                    };
                    for _ in 0..n {
                        if self.is_over() {
                            break;
                        }
                        let before = self.players[p].hand.len();
                        self.draw(p, ev);
                        if self.players[p].hand.len() > before
                            && let Some(&card) = self.players[p].hand.last()
                        {
                            drawn.push((p, card));
                        }
                    }
                }
                // Muko: shown and sent to the GY.
                if self.sod_drawn(ctx, &drawn, ev) {
                    drawn.clear();
                }
                if *reveal {
                    for &(player, card) in &drawn {
                        ev.push(Event::Revealed { player, card });
                    }
                }
                // `if_done` after a draw: it drew something (Mirage of
                // Nightmare).
                done = drawn.len();
                ctx.last_ids = drawn;
            }
            Operation::ToDeck { bottom, into, shuffle, shuffle_before, plant, .. } => {
                // Serpentine Princess: face-up monsters into the Deck.
                let face_up: Vec<CardRef> = picked
                    .iter()
                    .copied()
                    .filter(|&r| r.loc == Location::Monster && self.field_card(r).is_some_and(|m| m.position.is_face_up()))
                    .collect();
                let taken: Vec<_> = self
                    .take_all(&picked, ev)
                    .into_iter()
                    .filter(|&(_, card, _, _)| !self.card(card).is_some_and(|c| c.is_token()))
                    .collect();
                let decks: Vec<PlayerId> = taken.iter().map(|&(_, _, _, owner)| into.map_or(owner, |c| players_for(c, me)[0])).collect();
                if *shuffle_before {
                    for &p in &decks {
                        self.shuffle_deck(p);
                    }
                }
                let mut into_deck = Vec::new();
                for ((from, card, _, owner), &p) in taken.iter().zip(&decks) {
                    // A Fusion Monster goes back to its owner's Extra Deck.
                    if self.card(*card).is_some_and(|c| c.is_extra_deck()) {
                        self.players[*owner].extra.push(*card);
                        ev.push(Event::ReturnedToExtra { player: *owner, card: *card });
                        continue;
                    }
                    let deck = &mut self.players[p].deck;
                    if *bottom { deck.insert(0, *card) } else { deck.push(*card) }
                    if *plant {
                        self.players[p].planted.push(*card);
                    }
                    // Its owner stays its owner in another's Deck.
                    if *owner != p {
                        self.players[p].foreign.push(*card);
                    }
                    ev.push(Event::ReturnedToDeck { player: p, card: *card, bottom: *bottom });
                    if face_up.contains(from) {
                        into_deck.push((p, *card));
                    }
                }
                if *shuffle {
                    let mut seen = decks.clone();
                    seen.dedup();
                    for p in seen {
                        self.shuffle_deck(p);
                        ev.push(Event::DeckShuffled { player: p });
                    }
                }
                for (p, card) in into_deck {
                    if let Some(i) = self.players[p].deck.iter().rposition(|&c| c == card) {
                        self.spawn_trigger(CardRef::new(p, Location::Deck, i), card, Trigger::ReturnedToDeck, None);
                    }
                }
            }
            Operation::OrderTop { .. } => {
                // The chosen cards in pick order, first on top.
                let cards: Vec<CardRef> = picked.into_iter().filter(|r| r.loc == Location::Deck).collect();
                let ids: Vec<(PlayerId, CardId)> =
                    cards.iter().filter_map(|&r| Some((r.player, self.card_at(r)?))).collect();
                self.take_all(&cards, ev);
                for &(p, card) in ids.iter().rev() {
                    self.players[p].deck.push(card);
                }
            }
            Operation::ShuffleDeck { if_from } => {
                let from_deck = |name: &String| {
                    ctx.chosen.iter().filter(|(n, _)| n == name).flat_map(|(_, v)| v).any(|r| r.loc == Location::Deck)
                };
                if if_from.as_ref().is_some_and(|n| !from_deck(n)) {
                    return OpFlow::Skip;
                }
                self.shuffle_deck(me);
                ev.push(Event::DeckShuffled { player: me });
            }
            Operation::ShuffleHand { of } => {
                for p in players_for(*of, me) {
                    let mut hand = std::mem::take(&mut self.players[p].hand);
                    hand.shuffle(&mut self.rng);
                    self.players[p].hand = hand;
                }
            }
            Operation::BanishRandom { count } => {
                done = 0;
                for _ in 0..*count {
                    let n = self.players[me].hand.len();
                    if n == 0 {
                        break;
                    }
                    let i = self.rng.gen_range(0..n);
                    let card = self.players[me].hand.remove(i);
                    self.players[me].banished.push(card);
                    ev.push(Event::Banished { player: me, card, by: me });
                    self.ioc_banished(me, card);
                    done += 1;
                }
            }
            Operation::PlaceInOrder { ids } => {
                let Some(board) = ctx.zone_ref.or_else(|| self.locate_this(ctx)).filter(|r| is_field(r.loc)) else {
                    return OpFlow::Skip;
                };
                let board_id = self.card_at(board).unwrap_or_default();
                let have = |d: &Self, id: CardId| {
                    d.players[me].spell_traps.iter().flatten().any(|st| st.card == id && st.position.is_face_up())
                };
                let Some(&next) = ids.iter().find(|&&id| !have(self, id)) else { return OpFlow::Skip };
                let Some(zone) = self.players[me].free_spell_trap_zone() else { return OpFlow::Skip };
                let from = {
                    let pl = &self.players[me];
                    pl.hand
                        .iter()
                        .position(|&c| c == next)
                        .map(|i| CardRef::hand(me, i))
                        .or_else(|| pl.deck.iter().rposition(|&c| c == next).map(|i| CardRef::new(me, Location::Deck, i)))
                };
                let Some(from) = from else { return OpFlow::Skip };
                let Some((card, ..)) = self.take(from, ev) else { return OpFlow::Skip };
                let mut fc = FieldCard::new(card, Position::FaceUpAttack, self.turn);
                fc.target = Some((board, board_id));
                self.players[me].spell_traps[zone] = Some(fc);
                ev.push(Event::Activate { player: me, card, targets: Vec::new(), link: 0 });
                if from.loc == Location::Deck {
                    self.shuffle_deck(me);
                    ev.push(Event::DeckShuffled { player: me });
                }
                if let Some(b) = self.field_card_mut(board) {
                    b.counter += 1;
                }
                done = 1;
            }
            Operation::BanishFor { standbys, of, face_down, .. } => {
                let positions: Vec<Option<Position>> = picked.iter().map(|&r| self.field_card(r).map(|f| f.position)).collect();
                let of = players_for(*of, me)[0];
                let mut order: Vec<(CardRef, Option<Position>)> = picked.iter().copied().zip(positions).collect();
                order.sort_by_key(|(r, _)| (is_field(r.loc), std::cmp::Reverse(r.idx)));
                for (r, position) in order {
                    let Some((card, _, owner)) = self.take(r, ev) else { continue };
                    self.players[owner].banished.push(card);
                    ev.push(Event::Banished { player: r.player, card, by: me });
                    self.ioc_banished(owner, card);
                    let _ = face_down;
                    let zone = match (r.loc, position) {
                        (Location::Monster, Some(pos)) => Some((r.player, r.idx, pos)),
                        _ => None,
                    };
                    self.returns.push(TimedReturn { owner, card, zone, of, left: *standbys });
                }
                self.refresh_locks();
            }
            Operation::ShuffleDeckOf { of } => {
                for p in players_for(*of, me) {
                    self.shuffle_deck(p);
                    ev.push(Event::DeckShuffled { player: p });
                }
            }
            Operation::ExcavateUntil { filter, summon, unless_declared } => {
                let mut dug: Vec<CardId> = Vec::new();
                let mut found = None;
                while let Some(&card) = self.players[me].deck.last() {
                    let at = CardRef::new(me, Location::Deck, self.players[me].deck.len() - 1);
                    let hit = self.matches(filter, me, at, None);
                    self.players[me].deck.pop();
                    ev.push(Event::Revealed { player: me, card });
                    if hit {
                        found = Some(card);
                        break;
                    }
                    dug.push(card);
                }
                let level = found.and_then(|c| self.card(c)).map(|c| c.level as u32);
                let declared = unless_declared.and_then(|i| ctx.declared.get(i).copied());
                done = 0;
                // Magical Merchant: to the hand.
                if let Some(card) = found.filter(|_| !*summon) {
                    self.put_in_hand(me, card, true, ev);
                    done = 1;
                } else if let Some(card) = found {
                    let zone = self.players[me].free_monster_zone();
                    match zone.filter(|_| declared.is_none() || declared != level) {
                        Some(zone) if self.may_summon(me, card, true) => {
                            let r = self.place_special(me, zone, card, false, me, Position::FaceUpAttack, ev);
                            self.spawn_summon_window(r);
                            self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                            ctx.summoned.push(r);
                            done = 1;
                        }
                        _ => dug.push(card),
                    }
                }
                for card in dug {
                    let from = CardRef::new(me, Location::Deck, self.players[me].deck.len());
                    self.put_in_grave(me, card, false, from, ev);
                    ev.push(Event::SentToGrave { player: me, card });
                }
            }
            Operation::Mill { count, of } => {
                let n = self.amount(count, ctx).max(0) as usize;
                done = 0;
                for p in players_for(*of, me) {
                    for _ in 0..n {
                        let Some(card) = self.players[p].deck.pop() else { break };
                        let i = self.players[p].deck.len();
                        self.put_in_grave(p, card, false, CardRef::new(p, Location::Deck, i), ev);
                        ev.push(Event::SentToGrave { player: p, card });
                        done += 1;
                    }
                }
            }
            Operation::MillTurnPlayer { count } => {
                let n = self.amount(count, ctx).max(0) as usize;
                done = self.mill(self.turn_player, n, ev);
            }
            Operation::ReverseDecks => {
                for p in 0..2 {
                    self.players[p].deck.reverse();
                }
            }
            _ => unreachable!("not a movement operation"),
        }
        OpFlow::Next(done)
    }
}

impl Duel {
    /// `p` sends the top `n` cards of their Deck to the GY (fewer if it
    /// runs out); how many went.
    pub(super) fn mill(&mut self, p: PlayerId, n: usize, ev: &mut Vec<Event>) -> usize {
        let mut done = 0;
        for _ in 0..n {
            let Some(card) = self.players[p].deck.pop() else { break };
            let i = self.players[p].deck.len();
            self.put_in_grave(p, card, false, CardRef::new(p, Location::Deck, i), ev);
            ev.push(Event::SentToGrave { player: p, card });
            done += 1;
        }
        done
    }
}
