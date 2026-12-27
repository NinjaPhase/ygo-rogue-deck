//! What the dashboard needs to know of one duel, worked out from its log
//! once (as it comes in, or as the server starts for logs from before a
//! change to this: [`VERSION`]) and kept beside it.

use std::collections::{BTreeMap, BTreeSet};

use duel_core::log::{Line, SeatKind, StepLine};
use duel_core::rogue::Build;
use serde::{Deserialize, Serialize};

/// Raise it when what is worked out changes: every log is read again.
pub const VERSION: i64 = 1;

/// LP the unfair signs go by.
const HALF_LP: i32 = 4000;

/// What about a lost Duel says there was little the player could do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sign {
    /// Lost within the player's first 3 turns.
    NoTime,
    /// From 4000 LP or more to 0 in one turn.
    Burst,
    /// The opponent's strongest monster beat all of the player's at the end
    /// of their last 2 turns.
    Outclassed,
    /// 2 plays or fewer to choose from on their last turn.
    FewPlays,
    /// Began at 4000 LP or less: an earlier Duel did it.
    WornDown,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Blow {
    pub card: String,
    pub damage: i32,
    pub battle: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Facts {
    pub duel_id: String,
    pub player_id: String,
    pub started_at: String,
    pub mode: String,
    pub version: String,
    /// A person played it (else AI against AI, told from seat 0).
    pub human: bool,
    pub opponent: String,
    /// 0-based (`None`: not a run's Duel).
    pub round: Option<u32>,
    pub shadow: bool,
    pub run_id: String,
    pub character: Option<String>,
    pub challenge: u32,
    pub build: Build,
    /// `None`: not finished. A draw is a loss, as in the game.
    pub won: Option<bool>,
    pub reason: String,
    pub turns: u32,
    pub my_turns: u32,
    pub first: bool,
    /// Milliseconds.
    pub took: u64,
    pub lp: [i32; 2],
    pub opponent_lp: [i32; 2],
    /// The Deck's cards by name, each once.
    pub deck: Vec<String>,
    pub deck_size: u32,
    pub opening: BTreeSet<String>,
    /// Cards that were ever in the player's hand; those of theirs that were
    /// ever on the field or activated; those in hand at the end.
    pub seen: BTreeSet<String>,
    pub played: BTreeSet<String>,
    pub stuck: BTreeSet<String>,
    /// Damage each card did to the opponent, and to the player.
    pub dealt: BTreeMap<String, i32>,
    pub taken: BTreeMap<String, i32>,
    pub blow: Option<Blow>,
    pub signs: BTreeSet<Sign>,
}

impl Facts {
    /// Whether a loss counts as unfair: no time to play, or no way out.
    /// Being worn down isn't this opponent's doing, so it doesn't count.
    pub fn unfair(&self) -> bool {
        let has = |s| self.signs.contains(&s);
        self.won == Some(false) && (has(Sign::NoTime) || has(Sign::Burst) || (has(Sign::Outclassed) && has(Sign::FewPlays)))
    }
}

/// `Activate p1 Trap Hole targets=[] link=1` as (player, card).
fn card_of<'a>(event: &'a str, kind: &str) -> Option<(usize, &'a str)> {
    let rest = event.strip_prefix(kind)?.strip_prefix(" p")?;
    let (player, rest) = rest.split_once(' ')?;
    // The card's name ends where the first `field=` starts.
    let end = rest
        .match_indices(' ')
        .map(|(i, _)| i)
        .find(|&i| {
            let word = rest[i + 1..].split(' ').next().unwrap_or("");
            word.split_once('=').is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
        })
        .unwrap_or(rest.len());
    Some((player.parse().ok().filter(|p| *p < 2)?, &rest[..end]))
}

fn field<'a>(event: &'a str, name: &str) -> Option<&'a str> {
    event.split(' ').find_map(|w| w.strip_prefix(name)?.strip_prefix('='))
}

fn player_of(event: &str) -> Option<usize> {
    event.split(' ').nth(1)?.strip_prefix('p')?.parse().ok().filter(|p| *p < 2)
}

fn is_play(action: &str) -> bool {
    ["summon ", "set ", "activate ", "attack ", "flip summon "].iter().any(|k| action.starts_with(k))
}

/// The strongest face-up monster's ATK (0: none).
fn strongest(s: &StepLine, p: usize) -> i32 {
    s.after.players[p].monsters.iter().flatten().filter(|m| m.pos != "set").filter_map(|m| m.atk).max().unwrap_or(0)
}

pub fn of(lines: &[Line], version: &str) -> Option<Facts> {
    let h = lines.iter().find_map(|l| if let Line::Header(h) = l { Some(h) } else { None })?;
    let seat = h.seats.iter().position(|s| s.kind == SeatKind::Human);
    let me = seat.unwrap_or(0);
    let foe = 1 - me;
    let result = lines.iter().rev().find_map(|l| if let Line::Result(r) = l { Some(r) } else { None });
    let mut f = Facts {
        duel_id: h.duel_id.clone(),
        player_id: h.player_id.clone(),
        started_at: h.started_at.clone(),
        mode: h.mode.clone(),
        version: version.to_string(),
        human: seat.is_some(),
        opponent: h.seats[foe].name.clone(),
        first: h.first_player == me,
        lp: [h.starting_lp[me]; 2],
        opponent_lp: [h.starting_lp[foe]; 2],
        won: result.map(|r| r.winner == Some(me)),
        reason: result.map(|r| r.reason.clone()).unwrap_or_default(),
        took: result.map_or(0, |r| r.duration_ms),
        deck_size: h.decks[me].main.len() as u32,
        ..Default::default()
    };
    let deck: BTreeSet<String> = h.decks[me].main.iter().map(|c| c.name.clone()).collect();
    if let Some(r) = &h.rogue {
        f.round = Some(r.round);
        f.shadow = r.shadow;
        f.run_id = r.run_id.clone();
        f.character = r.character.clone();
        f.challenge = r.challenge;
        f.build = r.build.clone();
        // Logs from before builds were kept, but with the sigils.
        if f.build.sigils.is_empty() && h.mode == "rogue" {
            f.build.sigils = h.sigils.get(me).cloned().unwrap_or_default();
        }
    }

    // The attack under way and the chain link resolving: what damage is by.
    let mut attacker: Option<String> = None;
    let mut link: Option<String> = None;
    let mut turn = 0;
    let mut turn_lp = f.lp[0];
    let mut my_turn_ends: BTreeMap<u32, (i32, i32)> = BTreeMap::new();
    let mut plays: BTreeMap<u32, BTreeSet<&str>> = BTreeMap::new();
    let steps = lines.iter().filter_map(|l| if let Line::Step(s) = l { Some(s) } else { None });
    for (i, s) in steps.enumerate() {
        let mine = &s.before.players[me];
        if i == 0 {
            f.opening = mine.hand.iter().cloned().collect();
        }
        if s.turn != turn {
            turn = s.turn;
            turn_lp = mine.lp;
        }
        for side in [&s.before.players[me], &s.after.players[me]] {
            f.seen.extend(side.hand.iter().cloned());
        }
        for (p, side) in s.after.players.iter().enumerate() {
            let on_field = side.monsters.iter().chain(&side.spell_traps).flatten().chain(&side.field);
            f.played.extend(on_field.filter(|c| c.owner.unwrap_or(p) == me).map(|c| c.card.clone()));
        }
        let first_players = s.turn % 2 == 1;
        if first_players == f.first {
            my_turn_ends.insert(s.turn, (strongest(s, me), strongest(s, foe)));
            if s.player == me && s.prompt == "Idle" {
                plays.entry(s.turn).or_default().extend(s.legal.iter().map(String::as_str).filter(|a| is_play(a)));
            }
        }
        for e in &s.events {
            if e.starts_with("Attack ") {
                let zone = field(e, "attacker").and_then(|z| z.parse::<usize>().ok());
                attacker = player_of(e).zip(zone).and_then(|(p, z)| Some(s.before.players[p].monsters.get(z)?.as_ref()?.card.clone()));
            } else if let Some((p, card)) = card_of(e, "Activate") {
                if p == me {
                    f.played.insert(card.to_string());
                }
            } else if let Some((_, card)) = card_of(e, "ChainLink") {
                link = Some(card.to_string());
            } else if e.starts_with("LpChanged ")
                && let Some(p) = player_of(e)
                && let Some(n) = field(e, "delta").and_then(|d| d.parse::<i32>().ok()).filter(|d| *d < 0)
            {
                let battle = field(e, "battle") == Some("true");
                let by = if battle { &attacker } else { &link }.clone().unwrap_or_else(|| "Unknown".into());
                if p == me {
                    *f.taken.entry(by.clone()).or_default() -= n;
                    f.blow = Some(Blow { card: by, damage: -n, battle });
                } else {
                    *f.dealt.entry(by).or_default() -= n;
                }
            }
        }
        f.turns = s.turn;
        f.stuck = s.after.players[me].hand.iter().cloned().collect();
        f.lp[1] = s.after.players[me].lp;
        f.opponent_lp[1] = s.after.players[foe].lp;
    }
    // Only cards of the Deck: not Tokens, nor what a sigil brought.
    for set in [&mut f.opening, &mut f.seen, &mut f.played, &mut f.stuck] {
        set.retain(|c| deck.contains(c));
    }
    f.deck = deck.into_iter().collect();
    f.turns = result.map_or(f.turns, |r| r.turns);
    f.my_turns = if f.first { f.turns.div_ceil(2) } else { f.turns / 2 };
    if f.won != Some(false) || f.reason != "LifePoints" {
        f.blow = None;
    }
    if f.won == Some(false) {
        if f.my_turns <= 3 {
            f.signs.insert(Sign::NoTime);
        }
        if f.reason == "LifePoints" && turn_lp >= HALF_LP {
            f.signs.insert(Sign::Burst);
        }
        let mut last = my_turn_ends.values().rev();
        if let (Some(a), Some(b)) = (last.next(), last.next())
            && a.1 > a.0
            && b.1 > b.0
        {
            f.signs.insert(Sign::Outclassed);
        }
        if plays.values().next_back().is_some_and(|p| p.len() <= 2) {
            f.signs.insert(Sign::FewPlays);
        }
        if f.lp[0] <= HALF_LP {
            f.signs.insert(Sign::WornDown);
        }
    }
    Some(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_words() {
        assert_eq!(card_of("Activate p1 Trap Hole targets=[] link=1", "Activate"), Some((1, "Trap Hole")));
        assert_eq!(card_of("ChainLink p0 7 Completed link=1 negated=false", "ChainLink"), Some((0, "7 Completed")));
        assert_eq!(card_of("Attack p0 attacker=1", "Activate"), None);
        assert_eq!(field("LpChanged p0 delta=-300 lp=0 battle=false", "delta"), Some("-300"));
        assert_eq!(player_of("LpChanged p0 delta=-300"), Some(0));
    }
}
