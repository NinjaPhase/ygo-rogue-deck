//! What an effect's operations work with while it resolves.

use super::*;

/// What an effect's operations work with while it resolves.
#[derive(Debug, Clone)]
pub(super) struct Ctx {
    pub(super) me: PlayerId,
    pub(super) card: CardId,
    /// The activated card's zone (spells/traps still on the field).
    pub(super) zone_ref: Option<CardRef>,
    pub(super) this: Option<CardRef>,
    pub(super) chosen: Vec<(String, Vec<CardRef>)>,
    pub(super) trigger_card: Option<CardRef>,
    pub(super) answers: Option<usize>,
    /// The chain index of the link resolving.
    pub(super) link: Option<usize>,
    pub(super) protects: Vec<(CardRef, CardId)>,
    pub(super) cost_atk: i32,
    /// The card stays on the field (equips).
    pub(super) stays: bool,
    /// A summoning procedure (`no_chain`): its summons can be negated.
    pub(super) procedure: bool,
    /// Negating a summon (the trigger card was not properly summoned).
    pub(super) negating_summon: bool,
    /// How many cards the last operation affected.
    pub(super) done: usize,
    /// The call made for this effect's coin toss (heads: true).
    pub(super) call: Option<bool>,
    /// The declarations made for it.
    pub(super) declared: Vec<u32>,
    /// Monsters it Special Summoned so far.
    pub(super) summoned: Vec<CardRef>,
    /// The cards the last operation with cards acted on: (owner, id).
    pub(super) last_ids: Vec<(PlayerId, CardId)>,
    /// How many cards the event it answers involved.
    pub(super) event_count: usize,
    /// Bait Doll: the forced trap's chosen cards.
    pub(super) forced: Option<Vec<CardRef>>,
    /// Where this card was just equipped (by this effect).
    pub(super) equip_ref: Option<CardRef>,
    /// Picks the player stopped early (`up_to`).
    pub(super) stopped: Vec<String>,
    /// The dice this effect rolled (`roll_dice`).
    pub(super) dice: Vec<u8>,
    /// The cards chosen for it, as they were when chosen (Level Up!'s sent
    /// "LV" monster).
    pub(super) target_ids: Vec<CardId>,
    /// Paying a cost: no effect (a cost reaches a monster unaffected by
    /// Spells: Level Up! sending Horus the Black Flame Dragon LV6).
    pub(super) paying: bool,
    /// A toss waiting on Let's Go Gambling's decision, and the decision.
    pub(super) gamble: Option<super::luck::Gamble>,
    /// Divine Gambler: the faces players chose for the toss the operation
    /// resolving now makes, not used yet: (who, a die (else a coin), the
    /// face: 1 heads / 0 tails, or the number).
    pub(super) faces: Vec<(PlayerId, bool, u8)>,
    /// The positions chosen for the monsters a YGOScript `special_summon`
    /// is summoning, in order (Defense: true).
    pub(super) positions: Vec<bool>,
    /// Players chosen for a script's `choose_player()`, in order.
    pub(super) players_chosen: Vec<PlayerId>,
}

impl Ctx {
    pub(super) fn new(me: PlayerId, card: CardId, this: Option<CardRef>) -> Self {
        Ctx {
            me,
            card,
            zone_ref: None,
            this,
            chosen: Vec::new(),
            trigger_card: None,
            answers: None,
            link: None,
            protects: Vec::new(),
            cost_atk: 0,
            stays: false,
            procedure: false,
            negating_summon: false,
            done: 0,
            call: None,
            declared: Vec::new(),
            summoned: Vec::new(),
            last_ids: Vec::new(),
            event_count: 0,
            forced: None,
            equip_ref: None,
            stopped: Vec::new(),
            dice: Vec::new(),
            target_ids: Vec::new(),
            paying: false,
            gamble: None,
            faces: Vec::new(),
            positions: Vec::new(),
            players_chosen: Vec::new(),
        }
    }
}
