//! What a resolving effect works with.

use super::*;

/// What a resolving effect works with: whose it is, its card, and the
/// answers the player has given it so far.
#[derive(Debug, Clone)]
pub(super) struct Ctx {
    pub(super) me: PlayerId,
    pub(super) card: CardId,
    pub(super) this: Option<CardRef>,
    pub(super) trigger_card: Option<CardRef>,
    pub(super) news: News,
    /// The chain index of the link resolving.
    pub(super) link: Option<usize>,
    /// The card stays on the field (equips, lasting cards).
    pub(super) stays: bool,
    /// Cards the player picked for a `select` waiting on them.
    pub(super) picked: Vec<CardRef>,
    /// Those of a [`Picking`] that is `aside`: the Dragon a monster rides
    /// instead of being Summoned, the Tributes for a rider.
    pub(super) aside: Vec<CardRef>,
    /// The positions chosen for the monsters a `special_summon` is
    /// summoning, in order (Defense: true).
    pub(super) positions: Vec<bool>,
    /// Players chosen for a `choose_player()`, in order.
    pub(super) players_chosen: Vec<PlayerId>,
    /// Options declared for `declare(...)`, in order.
    pub(super) declared: Vec<u16>,
    /// Calls made for a `call_coin()` (Heads: true), in order.
    pub(super) coin_calls: Vec<bool>,
    /// Answers to `ask(...)` (yes: true), in order.
    pub(super) answers: Vec<bool>,
    /// The player stopped an "up to" pick early (`Pass`).
    pub(super) pick_done: bool,
    /// A summon procedure (Larvae Moth) is resolving: its summon can be
    /// negated, as an effect's can't.
    pub(super) procedure: bool,
    /// A cost is being paid: a `this_turn(...)` in it is an oath, gone if
    /// the activation is negated (Burst Stream of Destruction).
    pub(super) paying: bool,
    /// The cost is a Spell Card's activation under Spell Economics: no LP
    /// is paid.
    pub(super) free_lp: bool,
    /// The GY monsters a `special_summon` already Tributed for (Tyrant
    /// Dragon), while it waits on more answers.
    pub(super) grave_paid: Vec<CardRef>,
}

impl Ctx {
    pub(super) fn new(me: PlayerId, card: CardId, this: Option<CardRef>) -> Self {
        Ctx {
            me,
            card,
            this,
            trigger_card: None,
            news: News::default(),
            link: None,
            stays: false,
            picked: Vec::new(),
            aside: Vec::new(),
            positions: Vec::new(),
            players_chosen: Vec::new(),
            declared: Vec::new(),
            coin_calls: Vec::new(),
            answers: Vec::new(),
            pick_done: false,
            procedure: false,
            paying: false,
            free_lp: false,
            grave_paid: Vec::new(),
        }
    }
}
