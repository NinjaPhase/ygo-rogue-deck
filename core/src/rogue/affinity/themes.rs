//! Theme chances ("theme_chances", "theme_groups"): sigils that suit the
//! same kind of Deck form a theme; on every shop stock or sigil offer each
//! theme the Deck fits has a chance that one of its sigils is offered.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::card::CardId;

use super::{Affinity, Share, WeightRule};
use crate::rogue::data::RogueData;

/// Theme chances: 25% for a Deck that fills the theme, up to 48% past it
/// ("THEME_START", "THEME_TOP"); a picked shop category's strong sigils
/// lift their theme to 88%, medium ones to 70% ("THEME_CATEGORY",
/// "THEME_CATEGORY_MEDIUM").
pub const THEME_START: f64 = 0.25;
pub const THEME_TOP: f64 = 0.48;
pub const THEME_CATEGORY: f64 = 0.88;
pub const THEME_CATEGORY_MEDIUM: f64 = 0.70;

/// What a theme part counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThemeKind {
    /// An archetype's cards.
    Set,
    Narrow,
    Common,
    Broad,
}

impl ThemeKind {
    /// Specific themes roll first ("THEME_RANK").
    pub fn rank(self) -> u8 {
        match self {
            ThemeKind::Set => 0,
            ThemeKind::Narrow => 1,
            ThemeKind::Common | ThemeKind::Broad => 2,
        }
    }

    fn of(share: Share) -> Self {
        match share {
            Share::Broad => ThemeKind::Broad,
            Share::Common => ThemeKind::Common,
            Share::Narrow => ThemeKind::Narrow,
        }
    }
}

/// One way a Deck fits a theme.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemePart {
    pub kind: ThemeKind,
    /// Its tags (sorted; empty for [`ThemeKind::Set`]).
    pub tags: Vec<String>,
    /// Its cards ([`ThemeKind::Set`] only).
    pub cards: BTreeSet<CardId>,
}

/// Sigils that suit the same kind of Deck, rolled once.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeGroup {
    pub parts: Vec<ThemePart>,
    /// Its sigils, in data order.
    pub members: Vec<String>,
}

/// Each archetype sigil's list joined with every list sharing at least
/// half of the smaller one's cards (all the relics of one archetype weigh
/// with one list).
pub(crate) fn family_lists(themes: &BTreeMap<String, Vec<CardId>>) -> HashMap<String, HashSet<CardId>> {
    let keys: Vec<&String> = themes.keys().collect();
    let sets: Vec<HashSet<CardId>> = keys.iter().map(|k| themes[*k].iter().copied().collect()).collect();
    let mut parent: Vec<usize> = (0..keys.len()).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for a in 0..keys.len() {
        for b in a + 1..keys.len() {
            if sets[a].intersection(&sets[b]).count() * 2 >= sets[a].len().min(sets[b].len()) {
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                parent[ra] = rb;
            }
        }
    }
    let mut fam: HashMap<usize, HashSet<CardId>> = HashMap::new();
    for i in 0..keys.len() {
        let r = root(&mut parent, i);
        fam.entry(r).or_default().extend(&sets[i]);
    }
    (0..keys.len()).map(|i| (keys[i].clone(), fam[&root(&mut parent, i)].clone())).collect()
}

/// The theme groups of every sigil that can be offered (not a fusion):
/// one part per archetype list and per rule; narrow parts sharing a tag,
/// and archetype lists sharing half their cards, merge into one theme.
pub(crate) fn groups(
    data: &RogueData,
    rules: &HashMap<String, Vec<WeightRule>>,
    lists: &HashMap<String, HashSet<CardId>>,
) -> Vec<ThemeGroup> {
    // Distinct parts, each with the sigils it comes from.
    let mut parts: Vec<(ThemePart, Vec<String>)> = Vec::new();
    let mut add = |part: ThemePart, sigil: &str| match parts.iter_mut().find(|(p, _)| *p == part) {
        Some((_, members)) => {
            if !members.iter().any(|m| m == sigil) {
                members.push(sigil.to_string());
            }
        }
        None => parts.push((part, vec![sigil.to_string()])),
    };
    for s in data.sigils.iter().filter(|s| !s.is_fusion()) {
        if let Some(ids) = lists.get(&s.id) {
            add(ThemePart { kind: ThemeKind::Set, tags: Vec::new(), cards: ids.iter().copied().collect() }, &s.id);
        }
        for r in rules.get(&s.id).into_iter().flatten() {
            let mut tags = r.tags.clone();
            tags.sort();
            add(ThemePart { kind: ThemeKind::of(r.share), tags, cards: BTreeSet::new() }, &s.id);
        }
    }
    let n = parts.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for a in 0..n {
        for b in a + 1..n {
            let (pa, pb) = (&parts[a].0, &parts[b].0);
            let same = match (pa.kind, pb.kind) {
                (ThemeKind::Set, ThemeKind::Set) => pa.cards.intersection(&pb.cards).count() * 2 >= pa.cards.len().min(pb.cards.len()),
                (ThemeKind::Narrow, ThemeKind::Narrow) => pa.tags.iter().any(|t| pb.tags.contains(t)),
                _ => false,
            };
            if same {
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                parent[ra] = rb;
            }
        }
    }
    let mut order: Vec<usize> = Vec::new();
    let mut merged: HashMap<usize, ThemeGroup> = HashMap::new();
    for i in 0..n {
        let r = root(&mut parent, i);
        let g = merged.entry(r).or_insert_with(|| {
            order.push(r);
            ThemeGroup { parts: Vec::new(), members: Vec::new() }
        });
        g.parts.push(parts[i].0.clone());
        for m in &parts[i].1 {
            if !g.members.contains(m) {
                g.members.push(m.clone());
            }
        }
    }
    order.into_iter().map(|r| merged.remove(&r).expect("rooted")).collect()
}

/// A theme's chance from how well the Deck fits it (`x`: 1 fills it).
pub fn theme_chance(x: f64) -> f64 {
    if x <= 1.0 {
        THEME_START * x
    } else {
        (THEME_START + (THEME_TOP - THEME_START) * (x - 1.0)).min(THEME_TOP)
    }
}

/// A theme the Deck fits, for one stock: its chance, its sigils not owned,
/// how well the Deck fits it, and its rank.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeChance {
    pub chance: f64,
    pub members: Vec<String>,
    pub strength: f64,
    pub rank: u8,
}

impl Affinity<'_> {
    /// The themes the Deck fits ("theme_chances"); owned sigils are left
    /// out of their theme, and a theme with none left is skipped.
    pub fn theme_chances(&self) -> Vec<ThemeChance> {
        let Some(db) = self.db.filter(|_| !self.neutral) else { return Vec::new() };
        let total = self.deck_total();
        if total == 0 {
            return Vec::new();
        }
        let Some(idx) = self.tags() else { return Vec::new() };
        let minimum = self.deck_min.max(1) as f64;
        let is_monster = |id: &CardId| db.get(*id).is_some_and(|c| c.is_monster());
        let monsters: u32 = self.deck.iter().filter(|(id, _)| is_monster(id)).map(|(_, n)| n).sum();
        let empty = Vec::new();
        let tags_of = |id: &CardId| idx.tags.get(id).unwrap_or(&empty);
        let owned: HashSet<String> =
            self.owned.iter().filter_map(|id| self.data.sigil(id)).map(|s| s.id.clone()).collect();
        let strength = |p: &ThemePart| -> f64 {
            match p.kind {
                ThemeKind::Set => {
                    let count: u32 = self.deck.iter().filter(|(id, _)| p.cards.contains(id)).map(|(_, n)| n).sum();
                    let mons: u32 =
                        self.deck.iter().filter(|(id, _)| p.cards.contains(id) && is_monster(id)).map(|(_, n)| n).sum();
                    let by_monsters = if monsters > 0 { mons as f64 / (monsters as f64 * 0.5) } else { 0.0 };
                    by_monsters.max(count as f64 / (minimum / 4.0))
                }
                kind => {
                    let count: u32 =
                        self.deck.iter().filter(|(id, _)| tags_of(id).iter().any(|t| p.tags.contains(t))).map(|(_, n)| n).sum();
                    if kind == ThemeKind::Narrow {
                        return count as f64 / (minimum / 4.0);
                    }
                    let mon = p.tags.iter().all(|t| super::tags::monster_tag(t));
                    let base = if mon { monsters } else { total }.max(1);
                    let joined = p.tags.join("+");
                    let damp = self.data.weights.dampen.get(&joined).copied().unwrap_or_else(|| {
                        p.tags.iter().map(|t| self.data.weights.dampen.get(t).copied().unwrap_or(1.0)).fold(1.0, f64::min)
                    });
                    // Broad themes top out at 25% for a Deck made only of them.
                    count as f64 / base as f64 * damp
                }
            }
        };
        let mut out = Vec::new();
        for g in &self.data.weight_index.themes {
            let members: Vec<String> = g.members.iter().filter(|m| !owned.contains(*m)).cloned().collect();
            if members.is_empty() {
                continue;
            }
            // As strong as its best-fitting part.
            let x = g.parts.iter().map(strength).fold(0.0, f64::max);
            let p = theme_chance(x);
            if p > 0.0 {
                let rank = g.parts.iter().map(|p| p.kind.rank()).min().unwrap_or(2);
                out.push(ThemeChance { chance: p, members, strength: x, rank });
            }
        }
        out
    }
}
