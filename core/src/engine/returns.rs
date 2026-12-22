//! Cards an effect takes away for a while and puts back: banished till the
//! End Phase (Interdimensional Matter Transporter), banished for a card
//! that returns them (Different Dimension Gate), and Fusion Monsters back to
//! the Extra Deck in the End Phase (Magical Scientist). Rule
//! `returned-to-the-field`.

use super::*;
use crate::pile::Uid;

/// A banished monster that goes back to the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Kept {
    /// It, as banished.
    pub(super) card: Tracked,
    /// The card that keeps it (Different Dimension Gate), if any.
    pub(super) by: Option<Uid>,
    /// The field it goes back to, and its battle position there.
    pub(super) controller: PlayerId,
    pub(super) position: Position,
    /// Back by itself at the start of this turn's End Phase.
    pub(super) end_of: Option<u32>,
    /// Back with its ATK doubled, and destroyed in its controller's next
    /// Standby Phase (Cybernetic Zone).
    pub(super) doubled: bool,
}

impl Duel {
    /// Banish the monsters at `cards`, each kept to go back to its field
    /// as it is now: for the card `by`, or at the start of this turn's End
    /// Phase. The cards banished.
    pub(super) fn banish_kept(&mut self, cards: &[CardRef], by: Option<Uid>, till_end_phase: bool, doubled: bool, me: PlayerId, ev: &mut Vec<Event>) -> Vec<CardRef> {
        let on_field: Vec<(CardRef, Position)> = cards.iter().filter_map(|&r| self.field_card(r).filter(|_| r.loc == Location::Monster).map(|f| (r, f.position))).collect();
        let refs: Vec<CardRef> = on_field.iter().map(|&(r, _)| r).collect();
        let mut done = Vec::new();
        for (r, moved, _, owner) in self.take_all(&refs, ev) {
            let position = on_field.iter().find(|&&(x, _)| x == r).map_or(Position::FaceUpAttack, |&(_, p)| p);
            if self.put_in_banished(owner, moved, r.player, me, ev)
                && let Some(t) = self.players[owner].banished.cards().last().map(|c| c.tracked())
            {
                let end_of = till_end_phase.then_some(self.turn);
                self.lasting.kept.push(Kept { card: t, by, controller: r.player, position, end_of, doubled });
                done.push(r);
            }
        }
        done
    }

    /// The monsters the card `by` keeps, still banished.
    pub(super) fn kept_by(&self, by: Uid) -> Vec<CardRef> {
        self.lasting.kept.iter().filter(|k| k.by == Some(by)).filter_map(|k| self.find(k.card)).filter(|r| r.loc == Location::Banished).collect()
    }

    /// The kept monsters at `cards` go back to the fields they left, in the
    /// positions they had (not a Summon); with no zone free, to the GY.
    pub(super) fn return_kept(&mut self, cards: &[CardRef], ev: &mut Vec<Event>) {
        for &r in cards {
            let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Banished) else { continue };
            let Some(i) = self.lasting.kept.iter().position(|k| k.card == t) else { continue };
            let k = self.lasting.kept.remove(i);
            let Some(at) = self.find(k.card) else { continue };
            let moved = self.players[at.player].banished.remove(at.idx);
            let (owner, card) = (at.player, moved.id);
            if self.players[k.controller].free_monster_zone().is_none() {
                self.put_in_grave(owner, moved, true);
                continue;
            }
            if let Some(zone) = self.place_monster(k.controller, moved, k.position) {
                // Back, not Summoned.
                if let Some(m) = self.players[k.controller].monsters[zone].as_mut() {
                    m.summoned_turn = None;
                    if k.controller != owner {
                        m.owner = Some(owner);
                    }
                }
                ev.push(Event::SpecialSummon { player: k.controller, card, zone });
                // Cybernetic Zone: its ATK as it comes back is doubled (what
                // it gains later isn't), for as long as it stays face-up;
                // destroyed in its controller's next Standby Phase, no chain.
                let at = CardRef::monster(k.controller, zone);
                if k.doubled {
                    let atk = self.atk(at);
                    if let Some(m) = self.players[k.controller].monsters[zone].as_mut().filter(|m| m.position.is_face_up()) {
                        m.boosts.push((atk, 0, u32::MAX));
                    }
                    if let Some(t) = self.tracked(at) {
                        self.lasting.doomed.push((t, k.controller, self.turn));
                    }
                }
            }
        }
    }

    /// The start of the End Phase: the monsters banished till now come
    /// back, and the Fusion Monsters due go back to the Extra Deck, with no
    /// chain.
    pub(super) fn end_phase_returns(&mut self, ev: &mut Vec<Event>) {
        let turn = self.turn;
        let due: Vec<CardRef> = self.lasting.kept.iter().filter(|k| k.end_of == Some(turn)).filter_map(|k| self.find(k.card)).filter(|r| r.loc == Location::Banished).collect();
        self.return_kept(&due, ev);
        self.lasting.kept.retain(|k| k.end_of.is_none_or(|t| t > turn));
        let back: Vec<CardRef> = self.lasting.to_extra_at_end.iter().filter(|&&(_, t)| t == turn).filter_map(|&(c, _)| self.find(c)).filter(|r| r.loc == Location::Monster).collect();
        self.lasting.to_extra_at_end.retain(|&(_, t)| t > turn);
        for (_, moved, _, owner) in self.take_all(&back, ev) {
            let card = moved.id;
            self.not_to_grave(card);
            self.players[owner].extra.push(moved);
            ev.push(Event::ReturnedToExtra { player: owner, card });
        }
    }
}
