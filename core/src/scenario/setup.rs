//! Building the board a scenario starts from.

use crate::state::{Card, FieldCard, MONSTER_ZONES, SPELL_TRAP_ZONES};
use crate::{Action, CardDb, CardId, Duel, DuelConfig, Phase, PlayerId, Position, PromptKind};

/// The vanilla monster that fills decks nobody asked for (Silver Fang,
/// 1200/800).
pub const FILLER: CardId = 90357090;
/// How many filler cards an unspecified deck holds.
pub const FILLER_DECK: usize = 10;

/// A monster put straight into a zone.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedMonster {
    /// `None`: the first free zone.
    pub zone: Option<usize>,
    pub card: CardId,
    pub position: Position,
    /// Summoned this turn (it can't change position; a set one can't be
    /// Flip Summoned).
    pub this_turn: bool,
}

/// A Spell or Trap put straight into a zone.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedSpell {
    pub zone: Option<usize>,
    pub card: CardId,
    pub face_up: bool,
    /// Set this turn (a Trap can't be activated yet).
    pub this_turn: bool,
}

/// One player's side of the board.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Side {
    pub lp: Option<i32>,
    pub hand: Vec<CardId>,
    /// Top card first. `None`: `FILLER_DECK` filler monsters.
    pub deck: Option<Vec<CardId>>,
    pub extra: Vec<CardId>,
    /// Bottom card first. The bool: a properly summoned Fusion Monster.
    pub grave: Vec<(CardId, bool)>,
    pub banished: Vec<CardId>,
    pub monsters: Vec<PlacedMonster>,
    pub spell_traps: Vec<PlacedSpell>,
    pub field: Option<CardId>,
}

/// Where and when a scenario starts.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    /// The turn number (2 by default: turn 1 has no Battle Phase).
    pub turn: u32,
    /// Whose turn it is.
    pub active: PlayerId,
    pub phase: Phase,
    pub seed: u64,
    pub players: [Side; 2],
}

impl Default for Setup {
    fn default() -> Self {
        Self { turn: 2, active: 0, phase: Phase::Main1, seed: 1, players: Default::default() }
    }
}

/// Start a duel and move it to `setup`'s turn and phase, then lay out the
/// board. The duel's record no longer replays to this state, so it must not
/// be saved.
pub fn build(db: CardDb, setup: &Setup) -> Result<Duel, String> {
    build_with(db, setup, DuelConfig::default())
}

/// [`build`] with the rest of `cfg` (sigils, boosts, starting LP, hand
/// limits...): its seed, first player and Extra Decks are `setup`'s. A
/// sigil's start (a Token, a card to the hand) is laid over by the board.
pub fn build_with(db: CardDb, setup: &Setup, cfg: DuelConfig) -> Result<Duel, String> {
    if setup.turn == 0 {
        return Err("turn must be 1 or more".into());
    }
    if setup.active > 1 {
        return Err(format!("active must be 0 or 1, not {}", setup.active));
    }
    if setup.turn == 1 && matches!(setup.phase, Phase::Battle | Phase::Main2) {
        return Err(format!("turn 1 has no {:?} phase", setup.phase));
    }
    // Turn 1 belongs to the first player and turns alternate.
    let first_player = if setup.turn % 2 == 1 { setup.active } else { 1 - setup.active };
    let cfg = DuelConfig {
        seed: setup.seed,
        first_player,
        extra: [setup.players[0].extra.clone(), setup.players[1].extra.clone()],
        ..cfg
    };
    // Plenty of filler to draw while getting to the turn; replaced below.
    let filler = vec![FILLER; 20 + setup.turn as usize];
    let (mut duel, _) = Duel::new(db, [filler.clone(), filler], cfg).map_err(|e| e.to_string())?;
    advance(&mut duel, setup.turn, setup.phase)?;
    lay_out(&mut duel, setup)?;
    Ok(duel)
}

/// Move through phases (passing any window) until `turn`'s `phase`. What a
/// sigil asks on the way (Unstable DNA's Type) gets its first answer.
fn advance(duel: &mut Duel, turn: u32, phase: Phase) -> Result<(), String> {
    for _ in 0..500 {
        let prompt = duel.prompt();
        if duel.turn == turn && duel.phase == phase && prompt.kind == PromptKind::Idle {
            return Ok(());
        }
        if duel.is_over() || duel.turn > turn {
            break;
        }
        let legal = duel.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .ok_or_else(|| format!("stuck getting to turn {turn} {phase:?}: legal {legal:?}"))?;
        duel.apply(a).map_err(|e| e.to_string())?;
    }
    Err(format!("couldn't reach turn {turn} {phase:?} (at turn {} {:?})", duel.turn, duel.phase))
}

fn free_zone(taken: &[bool], want: Option<usize>, what: &str) -> Result<usize, String> {
    match want {
        Some(z) if z >= taken.len() => Err(format!("{what} zone {z} doesn't exist (0-{})", taken.len() - 1)),
        Some(z) if taken[z] => Err(format!("{what} zone {z} is used twice")),
        Some(z) => Ok(z),
        None => taken.iter().position(|t| !t).ok_or_else(|| format!("no free {what} zone left")),
    }
}

fn lay_out(duel: &mut Duel, setup: &Setup) -> Result<(), String> {
    let turn = duel.turn;
    for (p, side) in setup.players.iter().enumerate() {
        for &id in side
            .hand
            .iter()
            .chain(side.deck.iter().flatten())
            .chain(&side.extra)
            .chain(side.grave.iter().map(|(id, _)| id))
            .chain(&side.banished)
            .chain(side.monsters.iter().map(|m| &m.card))
            .chain(side.spell_traps.iter().map(|s| &s.card))
            .chain(&side.field)
        {
            if duel.card(id).is_none() {
                return Err(format!("unknown card id {id}"));
            }
        }
        let pl = &mut duel.players[p];
        if let Some(lp) = side.lp {
            pl.lp = lp;
        }
        // Each card is its own (rule `targets-are-cards`): dealt to this
        // player, numbered in the order the seed lays them out, after the
        // sigils (they stay, and were numbered as the Duel started).
        let mut serial = pl.sigils.iter().filter(|c| c.dealt_to() == Some(p)).map(|c| (c.uid & 0xff_ffff) as usize + 1).max().unwrap_or(0);
        let mut deal = |id: CardId| {
            serial += 1;
            Card::dealt(p, serial - 1, id)
        };
        pl.hand = side.hand.iter().map(|&id| deal(id)).collect();
        pl.deck = match &side.deck {
            Some(d) => d.iter().rev().map(|&id| deal(id)).collect(),
            None => (0..FILLER_DECK).map(|_| deal(FILLER)).collect(),
        };
        pl.extra = side.extra.iter().map(|&id| deal(id)).collect();
        pl.graveyard = side.grave.iter().map(|(id, _)| deal(*id)).collect();
        pl.grave_proper = side.grave.iter().filter(|(_, proper)| *proper).map(|(id, _)| *id).collect();
        pl.banished = side.banished.iter().map(|&id| deal(id)).collect();
        pl.monsters = Default::default();
        pl.spell_traps = Default::default();
        pl.field_zone = None;
        pl.normal_summoned_this_turn = false;

        let mut taken = [false; MONSTER_ZONES];
        for m in &side.monsters {
            let z = free_zone(&taken, m.zone, "monster")?;
            taken[z] = true;
            let mut fc = FieldCard::placed(deal(m.card), m.position, if m.this_turn { turn } else { 0 });
            if m.this_turn {
                fc.summoned_turn = Some(turn);
            }
            // Fusion Monsters on the field were Fusion Summoned.
            fc.proper = true;
            pl.monsters[z] = Some(fc);
        }
        let mut taken = [false; SPELL_TRAP_ZONES];
        for s in &side.spell_traps {
            let z = free_zone(&taken, s.zone, "spell/trap")?;
            taken[z] = true;
            let pos = if s.face_up { Position::FaceUpAttack } else { Position::FaceDownDefense };
            pl.spell_traps[z] = Some(FieldCard::placed(deal(s.card), pos, if s.this_turn { turn } else { 0 }));
        }
        if let Some(id) = side.field {
            pl.field_zone = Some(FieldCard::placed(deal(id), Position::FaceUpAttack, 0));
        }
    }
    Ok(())
}
