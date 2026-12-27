//! A Dragon monster ridden by focus monsters (Dragonriders, Spirit Mode) is
//! its own card with its riders' effects after its own (rule
//! `dragonriders-gain-effects`). Such a card isn't in any database: it is
//! made the first time it is needed and kept here, under an id of its own
//! that only a monster on the field ever has (`FieldCard::card`).
//! [`CardDb`](crate::card::CardDb) finds it like any other.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

use crate::card::{CardData, CardDb, CardId};
use crate::script::load::{Arg, CardScript, EffectScript, decode, shells};
use crate::script::op::{continuous, event};

/// The ids of these cards: above every real card's, below the sigils'.
const IDS: std::ops::Range<CardId> = 600_000_000..1_000_000_000;

struct Ridden {
    /// The Dragon, then its riders.
    of: Vec<CardId>,
    data: &'static CardData,
    script: &'static CardScript,
    shared: Arc<CardScript>,
}

static MADE: LazyLock<RwLock<HashMap<CardId, Ridden>>> = LazyLock::new(Default::default);

/// The card `id` is, riders or not.
pub fn plain(id: CardId) -> CardId {
    if !IDS.contains(&id) {
        return id;
    }
    MADE.read().unwrap().get(&id).map_or(id, |r| r.of[0])
}

/// Whether `a` and `b` are the same card, riders or not.
pub fn same(a: CardId, b: CardId) -> bool {
    a == b || plain(a) == plain(b)
}

pub fn is_ridden(id: CardId) -> bool {
    IDS.contains(&id)
}

pub(crate) fn data(id: CardId) -> Option<&'static CardData> {
    IDS.contains(&id).then(|| MADE.read().unwrap().get(&id).map(|r| r.data))?
}

pub(crate) fn script(id: CardId) -> Option<&'static CardScript> {
    IDS.contains(&id).then(|| MADE.read().unwrap().get(&id).map(|r| r.script))?
}

pub(crate) fn script_arc(id: CardId) -> Option<Arc<CardScript>> {
    IDS.contains(&id).then(|| MADE.read().unwrap().get(&id).map(|r| r.shared.clone()))?
}

/// The effects of `rider` a Dragon gains, by their place among its own: not
/// what makes it a Gemini monster, nor its own summon procedure. "Gearfried
/// the Iron Knight" gives none: he would throw himself off.
pub fn gained(db: &CardDb, rider: CardId) -> Vec<usize> {
    let Some(s) = db.script(rider).filter(|_| db.get(rider).is_some_and(|c| c.name != "Gearfried the Iron Knight")) else { return Vec::new() };
    let given = |e: &EffectScript| !e.procedure && !e.continuous.iter().any(|c| c.0 == continuous::GEMINI) && !matches!(e.trigger, Some([event::FLIPPED, ..]) | Some([event::SUMMONED, 0, _]));
    (0..s.effects.len()).filter(|&i| given(&s.effects[i])).collect()
}

/// The card `base` is with the effects of `riders`.
pub fn compose(db: &CardDb, base: CardId, riders: &[CardId]) -> CardId {
    let base = plain(base);
    if riders.iter().all(|&r| gained(db, r).is_empty()) {
        return base;
    }
    let of: Vec<CardId> = std::iter::once(base).chain(riders.iter().copied()).collect();
    // FNV-1a: the same id in every program.
    let hash = of.iter().flat_map(|id| id.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    let span = u64::from(IDS.end - IDS.start);
    let mut id = IDS.start + (hash % span) as CardId;
    let next = |id: CardId| if id + 1 == IDS.end { IDS.start } else { id + 1 };
    {
        let made = MADE.read().unwrap();
        while let Some(r) = made.get(&id) {
            if r.of == of {
                return id;
            }
            id = next(id);
        }
    }
    let Some((data, script)) = merge(db, id, &of) else { return base };
    let mut made = MADE.write().unwrap();
    while let Some(r) = made.get(&id) {
        if r.of == of {
            return id;
        }
        id = next(id);
    }
    let data = CardData { id, ..data };
    let script = CardScript { code: id, ..script };
    made.insert(id, Ridden { of, data: Box::leak(Box::new(data)), shared: Arc::new(script.clone()), script: Box::leak(Box::new(script)) });
    id
}

fn merge(db: &CardDb, id: CardId, of: &[CardId]) -> Option<(CardData, CardScript)> {
    let mut data = db.get(of[0])?.clone();
    let mut all = db.script(of[0]).cloned().unwrap_or_default();
    for &rider in &of[1..] {
        let (card, s) = (db.get(rider)?, db.script(rider)?);
        let at = u16::try_from(all.bytes.len()).ok()?;
        all.bytes.extend(moved(&s.bytes, at)?);
        u16::try_from(all.bytes.len()).ok()?;
        all.effects.extend(gained(db, rider).into_iter().map(|i| moved_effect(&s.effects[i], at)));
        data.text = format!("{}\n\nGained from \"{}\": {}", data.text, card.name, card.text);
    }
    data.effects = shells(&data, &all).ok()?;
    data.id = id;
    Some((data, all))
}

/// `bytes` as they are `by` further on: every address in them too.
fn moved(bytes: &[u8], by: u16) -> Option<Vec<u8>> {
    let mut out = bytes.to_vec();
    let mut pos = 0;
    while pos < bytes.len() {
        let i = decode(bytes, &mut pos).ok()?;
        // An address is 2 bytes, wherever it is among the operands: the
        // operands after it are looked at from the end.
        let mut end = pos;
        for arg in i.args.iter().rev() {
            let size = match arg {
                Arg::Addr(_) => 2,
                Arg::Code(_) => 4,
                // Its size isn't known: only operands before an address.
                _ => break,
            };
            end -= size;
            if let Arg::Addr(a) = arg {
                out[end..end + 2].copy_from_slice(&a.checked_add(by)?.to_le_bytes());
            }
        }
        debug_assert!({
            let first = i.args.iter().position(|a| matches!(a, Arg::Addr(_)));
            first.is_none_or(|k| i.args[k..].iter().all(|a| matches!(a, Arg::Addr(_) | Arg::Code(_))))
        });
    }
    Some(out)
}

fn moved_effect(e: &EffectScript, by: u16) -> EffectScript {
    let mut e = e.clone();
    e.resolution += by;
    let lists = [&mut e.conditions, &mut e.requires];
    lists.into_iter().flatten().chain(&mut e.activation).chain(&mut e.win).for_each(|a| *a += by);
    e.calc_boosts.iter_mut().chain(&mut e.gains).chain(&mut e.equip_gains).chain(&mut e.boost_ifs).for_each(|b| b.2 += by);
    e.attack_bans.iter_mut().chain(&mut e.rules).for_each(|b| b.1 += by);
    e.boost_if_pers.iter_mut().for_each(|b| (b.2, b.3) = (b.2 + by, b.3 + by));
    e
}
