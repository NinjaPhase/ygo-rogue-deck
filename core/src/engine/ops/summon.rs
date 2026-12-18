//! Operations that summon or Set cards.

use super::*;

impl Duel {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn summon_op(&mut self, op: &Operation, ops: &[Operation], i: usize, ctx: &mut Ctx, me: PlayerId, picked: Vec<CardRef>, mut done: usize, ev: &mut Vec<Event>) -> OpFlow {
        match op {
            Operation::SetFaceDown { .. } => {
                done = 0;
                for t in picked {
                    let Some(m) = self.players[t.player].monsters.get_mut(t.idx).and_then(Option::as_mut) else {
                        continue;
                    };
                    if m.position == Position::FaceDownDefense {
                        continue;
                    }
                    m.position = Position::FaceDownDefense;
                    m.flipped = false;
                    // What it copied ends (Perfect Adaptation).
                    m.copied = None;
                    m.boosts.retain(|b| !b.face_up);
                    ev.push(Event::PositionChanged { player: t.player, zone: t.idx, position: Position::FaceDownDefense });
                    done += 1;
                }
            }
            Operation::SpecialSummon { position, to, proper: proper_summon, face_down, fusion, ignore_conditions, .. } => {
                let down: Vec<CardRef> =
                    ctx.chosen.iter().filter(|(n, _)| face_down.contains(n)).flat_map(|(_, v)| v.iter().copied()).collect();
                // Shield Breaker, amplified: the summoner's Defense Position
                // summons don't happen.
                let barred = self.defense_summons_barred(me);
                let me = to.map_or(me, |c| players_for(c, me)[0]);
                let cards: Vec<CardRef> = picked
                    .into_iter()
                    .filter(|_| !barred || *position == SummonPosition::Attack)
                    .filter(|&r| !is_field(r.loc) && self.card_at(r).is_some_and(|id| self.may_summon(me, id, true)))
                    .filter(|&r| *ignore_conditions || self.card_at(r).is_some_and(|id| self.can_special_summon_from(id, r.loc)))
                    .filter(|&r| {
                        *ignore_conditions || self.card_at(r).is_some_and(|id| self.may_be_summoned_by(id, ctx.card, ctx.procedure))
                    })
                    .collect();
                let from_deck = cards.iter().any(|r| r.loc == Location::Deck && r.player == me);
                let pos = match position {
                    SummonPosition::Attack => Position::FaceUpAttack,
                    SummonPosition::Defense => Position::FaceUpDefense,
                    SummonPosition::FaceDown if self.no_set() => Position::FaceUpDefense,
                    SummonPosition::FaceDown => Position::FaceDownDefense,
                };
                done = 0;
                // Chain Energy: a monster from the hand costs LP;
                // without it, it stays.
                let (cost, lp) = (self.hand_cost(), self.players[me].lp);
                let cards: Vec<CardRef> =
                    cards.into_iter().filter(|r| r.loc != Location::Hand || cost == 0 || lp >= cost).collect();
                let room = MONSTER_ZONES - self.players[me].monster_count();
                let cards: Vec<CardRef> = cards.into_iter().take(room).collect();
                for (from, card, proper, owner) in self.take_all(&cards, ev) {
                    let Some(zone) = self.players[me].free_monster_zone() else { break };
                    if from.loc == Location::Hand {
                        self.pay_hand_cost(me, ev);
                    }
                    // A summoning procedure, or an effect its summon
                    // condition names (Elegant Egotist), summons it
                    // properly: it can be revived later.
                    let proper = proper || ctx.procedure || *proper_summon;
                    // Face-down by choice: never under Shield Breaker.
                    let pos = if down.contains(&from) && pos == Position::FaceUpAttack && !self.no_set() && !barred {
                        Position::FaceDownDefense
                    } else {
                        pos
                    };
                    let proper = proper || *fusion;
                    let r = self.place_special(me, zone, card, proper, owner, pos, ev);
                    // Fusion Gate: a Fusion Summon.
                    if *fusion && let Some(m) = self.field_card_mut(r) {
                        m.fusion_summoned = true;
                    }
                    self.sod_summoned_by(r, ctx);
                    if ctx.procedure {
                        self.spawn_summoning(r, card, SummonKind::Special);
                    } else {
                        self.spawn_summon_window(r);
                        self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                    }
                    if from.loc == Location::Grave {
                        self.spawn_revived(from.player);
                        self.spawn_trigger(r, card, Trigger::RevivedFromGrave, None);
                    }
                    ctx.summoned.push(r);
                    done += 1;
                }
                if from_deck {
                    self.shuffle_deck(me);
                    ev.push(Event::DeckShuffled { player: me });
                }
            }
            Operation::FusionSummon { tribute: true, .. } => done = self.fet_hex_summon(me, ctx, ev),
            Operation::FusionSummon { banish, each_zone_once, .. } => {
                let chosen = ctx.chosen.clone();
                let mats: Vec<CardRef> = chosen.iter().flat_map(|(_, v)| v.iter().copied()).skip(1).collect();
                let from_deck = mats.iter().any(|r| r.loc == Location::Deck);
                done = 0;
                if let Some(r) = self.fusion_summon(me, &chosen, *banish, ev) {
                    ctx.summoned.push(r);
                    done = 1;
                    // Oblivion Fusion Destruction: that zone is used.
                    if *each_zone_once && let Some(m) = mats.first() {
                        self.sigf_fusion_zone_used(me, zone_of(m.loc));
                    }
                }
                if from_deck {
                    self.shuffle_deck(me);
                    ev.push(Event::DeckShuffled { player: me });
                }
            }
            Operation::RitualSummon | Operation::RitualSummonExact => {
                let refs: Vec<CardRef> = ctx.chosen.iter().flat_map(|(_, v)| v.iter().copied()).collect();
                done = 0;
                // Rogue sigil Ritual Archive: from the Deck too.
                if let Some((&ritual, tributes)) = refs.split_first()
                    && matches!(ritual.loc, Location::Hand | Location::Deck | Location::Extra)
                    && let Some(card) = self.card_at(ritual)
                {
                    // Thousand-Hand Rite: for an Extra Deck Ritual Monster,
                    // hand material is banished too.
                    let from_extra = ritual.loc == Location::Extra;
                    let mut all = tributes.to_vec();
                    all.push(ritual);
                    let taken = self.take_all(&all, ev);
                    for &(r, id, proper, owner) in &taken {
                        if r == ritual {
                            continue;
                        }
                        // Rogue sigil Corpse Ritual: GY material is banished.
                        if r.loc == Location::Grave || (from_extra && r.loc == Location::Hand) {
                            self.ss_banish_taken(me, r, id, owner, ev);
                            continue;
                        }
                        self.put_in_grave(owner, id, proper, r, ev);
                        ev.push(Event::Tribute { player: r.player, card: id });
                    }
                    if ritual.loc == Location::Deck {
                        self.shuffle_deck(me);
                        ev.push(Event::DeckShuffled { player: me });
                    }
                    if let Some(zone) = self.players[me].free_monster_zone() {
                        if ritual.loc == Location::Hand {
                            self.pay_hand_cost(me, ev);
                        }
                        let r = self.place_special(me, zone, card, true, me, Position::FaceUpAttack, ev);
                        self.players[me].rituals += 1;
                        self.spawn_summon_window(r);
                        self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                        // Rogue sigil Ritual Incense.
                        self.happen(EventKind::RitualSummoned, me, Some(r));
                        ctx.summoned.push(r);
                        done = 1;
                    } else {
                        self.put_in_grave(me, card, false, ritual, ev);
                    }
                }
            }
            Operation::TributeAsOwn { .. } => {
                done = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster && r.player != me) {
                    if let Some(id) = self.card_at(r) {
                        self.extra_tributes.push((me, r, id, self.turn));
                        done += 1;
                    }
                }
            }
            Operation::ExtraSummon => {
                let mut options = Vec::new();
                self.summon_actions(me, &mut options);
                if !options.is_empty() {
                    // The link waits for the summon (or the player
                    // declining it), then resumes.
                    self.extra_summon = Some(me);
                    self.suspended = Some((ops[i + 1..].to_vec(), ctx.clone()));
                    return OpFlow::Stop;
                }
                done = 0;
            }
            Operation::Token { id, count, to, defense, copy, half, own_attribute, stats, original, sum_of, level, race, attribute, plain, per, leave_damage } => {
                done = 0;
                // Physical Double: the Token copies a monster as it is
                // (Moth Brood, Machine Duplication: at half its ATK/DEF).
                let halve = |v: i32| match half {
                    Some(crate::effects::Rounding::Up) => (v.max(0) + 1) / 2,
                    Some(crate::effects::Rounding::Down) => v.max(0) / 2,
                    None => v,
                };
                let source = copy.as_ref().and_then(|sel| self.select(sel, ctx).into_iter().next());
                let mut copied = source.map(|r| {
                    // Machine King's Coating: its original ATK/DEF (at least 0).
                    let (a, d) = if *original { (self.base_atk(r).max(0), self.base_def(r).max(0)) } else { (self.atk(r), self.def(r)) };
                    TokenStats {
                        atk: halve(a),
                        def: halve(d),
                        level: self.level_of(r),
                        race: self.race_of(r),
                        attribute: self.attribute_of(r),
                    }
                });
                if *own_attribute && let Some(t) = copied.as_mut() {
                    t.attribute = self.card(*id).and_then(|c| c.attribute.clone());
                }
                // Pollinator: its own ATK and DEF.
                if let Some([atk, def]) = *stats {
                    let base = self.card(*id).map(|c| (c.level, c.race.clone(), c.attribute.clone()));
                    let (level, race, attribute) = base.unwrap_or_default();
                    let t = copied.get_or_insert(TokenStats { atk, def, level, race, attribute });
                    t.atk = atk;
                    t.def = def;
                }
                // Insect Swarm: the combined ATK/DEF of the matching monsters.
                if let Some(f) = sum_of {
                    let rs = self.candidates(&CardFilter { face_up: Some(true), ..f.clone() }, me, ctx.this);
                    let atk = rs.iter().map(|&r| self.atk(r).max(0)).sum();
                    let def = rs.iter().map(|&r| self.def(r).max(0)).sum();
                    let base = self.card(*id).map(|c| (c.level, c.race.clone(), c.attribute.clone()));
                    let (lv, rc, at) = base.unwrap_or_default();
                    copied = Some(TokenStats { atk, def, level: lv, race: rc, attribute: at });
                }
                // Overrides of its Level, Type and Attribute.
                if level.is_some() || race.is_some() || attribute.is_some() {
                    let base = self.card(*id).map(|c| (c.atk, c.def, c.level, c.race.clone(), c.attribute.clone()));
                    let (a, d, lv, rc, at) = base.unwrap_or_default();
                    let t = copied.get_or_insert(TokenStats { atk: a, def: d, level: lv, race: rc, attribute: at });
                    if let Some(l) = level {
                        t.level = *l;
                    }
                    if let Some(r) = race {
                        t.race = Some(r.clone());
                    }
                    if let Some(a) = attribute {
                        t.attribute = Some(a.clone());
                    }
                }
                let n = if copy.is_some() && source.is_none() { 0 } else { *count };
                // Tricky Spell 4: one for each card matching.
                let n = per.as_ref().map_or(n, |f| self.candidates(f, me, ctx.this).len());
                // Shield Breaker, amplified: no Defense Position Tokens.
                let n = if *defense && self.defense_summons_barred(me) { 0 } else { n };
                for p in players_for(*to, me) {
                    for _ in 0..n {
                        if !self.may_summon(p, *id, true) {
                            break;
                        }
                        let Some(zone) = self.players[p].free_monster_zone() else { break };
                        let pos = if *defense { Position::FaceUpDefense } else { Position::FaceUpAttack };
                        let r = self.place_special(p, zone, *id, false, p, pos, ev);
                        if let Some(m) = self.field_card_mut(r) {
                            m.token_stats = copied.clone();
                            m.token_from = Some((ctx.card, done.min(u8::MAX as usize) as u8));
                            m.leave_damage = *leave_damage;
                            m.plain = *plain;
                        }
                        self.spawn_summon_window(r);
                        ctx.summoned.push(r);
                        done += 1;
                    }
                }
            }
            Operation::DeFuse { .. } => {
                done = 0;
                for r in picked.into_iter().filter(|r| r.loc == Location::Monster) {
                    let Some(m) = self.field_card(r) else { continue };
                    if !self.card(m.card).is_some_and(|c| c.is_extra_deck()) {
                        continue;
                    }
                    let mats = m.materials.clone();
                    for (_, card, _, owner) in self.take_all(&[r], ev) {
                        self.put_in_hand(owner, card, false, ev);
                    }
                    done += 1;
                    // Its materials, if every one of them is in the GY.
                    let mut refs: Vec<CardRef> = Vec::new();
                    for id in &mats {
                        let grave = &self.players[me].graveyard;
                        let at = (0..grave.len()).rev().find(|&i| grave[i] == *id && !refs.contains(&CardRef::grave(me, i)));
                        if let Some(i) = at {
                            refs.push(CardRef::grave(me, i));
                        }
                    }
                    let room = MONSTER_ZONES - self.players[me].monster_count();
                    if mats.is_empty() || refs.len() != mats.len() || refs.len() > room || !self.may_summon(me, 0, true) {
                        continue;
                    }
                    for (_, card, proper, _) in self.take_all(&refs, ev) {
                        let Some(zone) = self.players[me].free_monster_zone() else { break };
                        let r = self.place_special(me, zone, card, proper, me, Position::FaceUpAttack, ev);
                        self.spawn_summon_window(r);
                        self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                    }
                    self.spawn_revived(me);
                }
            }
            Operation::SetCard { .. } => {
                // Rogue sigil Living Traps: from the Deck too, as many as
                // fit (the Deck's stay there otherwise).
                let room = self.players[me].spell_traps.iter().filter(|z| z.is_none()).count();
                let deck = picked.iter().filter(|r| r.loc == Location::Deck && r.player == me).take(room).copied();
                let cards: Vec<CardRef> = picked.iter().filter(|r| r.loc == Location::Hand && r.player == me).copied().chain(deck).collect();
                let from_deck = cards.iter().any(|r| r.loc == Location::Deck);
                done = 0;
                for (_, card, _, _) in self.take_all(&cards, ev) {
                    match self.players[me].free_spell_trap_zone() {
                        Some(zone) => {
                            self.players[me].spell_traps[zone] = Some(FieldCard::new(card, Position::FaceDownDefense, self.turn));
                            ev.push(Event::SetSpellTrap { player: me, zone, card, field: false });
                            done += 1;
                        }
                        None => self.players[me].hand.push(card),
                    }
                }
                if from_deck {
                    self.shuffle_deck(me);
                    ev.push(Event::DeckShuffled { player: me });
                }
            }
            Operation::Namesakes { of, zones, controller, only, banish, of_controller } => {
                let of_cards: Vec<CardRef> = of.as_ref().map(|sel| self.select(sel, ctx)).unwrap_or_default();
                let names: Vec<CardId> = match of {
                    Some(_) => of_cards.iter().filter_map(|&r| self.card_at(r)).collect(),
                    None => ctx.last_ids.iter().map(|&(_, id)| id).collect(),
                };
                // Those of the controller of `of`'s card (Chain Destruction).
                let controller = match of_cards.first() {
                    Some(r) if *of_controller => if r.player == me { Controller::You } else { Controller::Opponent },
                    _ => *controller,
                };
                let names: Vec<CardId> = names.into_iter().filter(|&id| only.as_ref().is_none_or(|f| self.card_matches(f, id))).collect();
                done = 0;
                if names.is_empty() {
                    ctx.done = 0;
                    return OpFlow::Skip;
                }
                let filter = CardFilter { zone: zones.clone(), controller, ids: names, include_self: true, ..Default::default() };
                let refs = self.candidates(&filter, me, None);
                let shuffled: Vec<PlayerId> = refs.iter().filter(|r| r.loc == Location::Deck).map(|r| r.player).collect();
                for (r, card, proper, owner) in self.take_all(&refs, ev) {
                    if *banish {
                        self.players[owner].banished.push(card);
                        ev.push(Event::Banished { player: r.player, card, by: me });
                        self.ioc_banished(owner, card);
                    } else {
                        self.put_in_grave(owner, card, proper, r, ev);
                        ev.push(Event::Destroyed { player: r.player, card, battle: false });
                    }
                    done += 1;
                }
                for p in [0, 1] {
                    if shuffled.contains(&p) {
                        self.shuffle_deck(p);
                        ev.push(Event::DeckShuffled { player: p });
                    }
                }
            }
            Operation::SummonEquip { position, .. } if *position == SummonPosition::Defense && self.defense_summons_barred(me) => {
                // Shield Breaker, amplified.
                done = 0;
            }
            Operation::SummonEquip { position, .. } => {
                    let turn = self.turn;
                done = 0;
                let pos = match position {
                    SummonPosition::Defense => Position::FaceUpDefense,
                    _ => Position::FaceUpAttack,
                };
                // A monster: the Union equipping it.
                let cards: Vec<CardRef> = picked
                    .into_iter()
                    .filter_map(|r| if r.loc == Location::Monster { self.union_of(r) } else { Some(r) })
                    .filter(|&r| r.loc == Location::SpellTrap)
                    .filter(|&r| self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster()))
                    .collect();
                for (_, card, _, owner) in self.take_all(&cards, ev) {
                    let Some(zone) = self.players[me].free_monster_zone() else {
                        self.put_in_grave(owner, card, false, CardRef::new(owner, Location::Banished, 0), ev);
                        ev.push(Event::SentToGrave { player: owner, card });
                        continue;
                    };
                    let r = self.place_special(me, zone, card, false, owner, pos, ev);
                    if card == ctx.card
                        && let Some(m) = self.field_card_mut(r)
                    {
                        m.used_turn = Some(turn);
                    }
                    self.spawn_summon_window(r);
                    self.spawn_trigger(r, card, Trigger::SpecialSummoned, None);
                    ctx.summoned.push(r);
                    done += 1;
                }
            }
            Operation::UseNormalSummon => self.players[me].normal_summoned_this_turn = true,
            _ => unreachable!("not a summon operation"),
        }
        OpFlow::Next(done)
    }
}
