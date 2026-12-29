//! Choosing cards: what a selection is, which cards it can take, and how
//! picks become an action.

use duel_core::*;
use duel_core::effects::Choice;
use duel_core::engine::opponent;
use duel_core::state::MONSTER_ZONES;

use crate::scene::HUMAN;
use super::{Battle, ListCard, Menu, MenuItem, action_subject, activation, off_field, tribute_ref};

/// What the human is choosing after picking a command.
#[derive(Debug, Clone, PartialEq)]
pub enum SelKind {
    /// Monsters to tribute (count).
    Tributes(usize),
    /// The targets of an effect, picked one card at a time.
    Target,
    /// The monster to attack.
    AttackTarget,
    /// The Dragon the monster in the hand rides (Dragonriders, from its
    /// menu).
    Ride(CardRef),
    /// The card whose effect to activate ("Activate the effect of a
    /// card?" answered Yes): its targets, if any, come next.
    Activation,
    /// Cards of the human's own hand an effect takes as it resolves (a
    /// discard: Graceful Charity): between `min` and `max` of them, picked
    /// in the hand and confirmed with Done.
    HandPick { min: usize, max: usize },
    /// Cards on the field a YGOScript `select` takes as it resolves
    /// (Fissure's tie): between `min` and `max`, clicked on the field; it
    /// goes once it has `max` (no question first).
    FieldPick { min: usize, max: usize },
}

#[derive(Debug, Clone)]
pub struct Selection {
    pub title: String,
    pub kind: SelKind,
    /// The legal actions still compatible with what was picked so far.
    pub candidates: Vec<Action>,
    pub picked: Vec<CardRef>,
    /// The attacking monster (for the attack marker).
    pub attacker: Option<CardRef>,
    /// The card whose effect is choosing targets.
    pub source: Option<CardRef>,
    /// A mandatory choice (a flip effect): it can't be cancelled.
    pub forced: bool,
    /// Optional choices (by index) answered Yes to: their cards are being
    /// picked (see [`Battle::optional_ask`]).
    pub asked: Vec<usize>,
    /// A choice picked from a card list, held for Done (or Cancel) before
    /// the next choice comes up: Polymerization's Fusion Monster, then its
    /// materials on the field and in the hand.
    pub review: Option<usize>,
}

impl Selection {
    pub(crate) fn new(title: String, kind: SelKind, candidates: Vec<Action>) -> Self {
        Self { title, kind, candidates, picked: vec![], attacker: None, source: None, forced: false, asked: vec![], review: None }
    }

    pub(crate) fn targets(source: CardRef, candidates: Vec<Action>) -> Self {
        Self { source: Some(source), ..Self::new(String::new(), SelKind::Target, candidates) }
    }
}

/// A prompt's heading: the card asking (its art and name), a word on what
/// it asks, the question, and how many cards are picked of how many.
#[derive(Debug, Clone, PartialEq)]
pub struct PromptHead {
    pub source: Option<CardId>,
    pub what: &'static str,
    pub head: super::Head,
    pub count: Option<(usize, usize)>,
    /// A rule asking, not a card (the hand size limit): its name and icon.
    pub rule: Option<(&'static str, &'static str)>,
}

/// Where a selection stands: the cards that may be picked next, the
/// action that the picks so far already make, and which choice is next.
pub(crate) struct Progress {
    options: Vec<CardRef>,
    complete: Option<Action>,
    choice: usize,
}

/// A target list split by the effect's choices (as the engine splits it:
/// each choice but the last takes its minimum, the last the rest).
pub(crate) fn segments(choices: &[Choice], targets: &[CardRef]) -> Vec<Vec<CardRef>> {
    if choices.is_empty() {
        return vec![targets.to_vec()];
    }
    let mut out = Vec::new();
    let mut rest = targets;
    for (i, c) in choices.iter().enumerate() {
        let n = if i + 1 == choices.len() {
            rest.len()
        } else if c.min == 0 {
            // A cost that may be left out (Enemy Controller): what the
            // choices after it don't take.
            rest.len().saturating_sub(choices[i + 1..].iter().map(|c| c.min).sum()).min(c.max.unwrap_or(0))
        } else {
            c.min.min(rest.len())
        };
        out.push(rest[..n].to_vec());
        rest = &rest[n..];
    }
    out
}

impl Battle {
    /// The question before an optional choice (`min` 0, with an `ask`:
    /// Dust Tornado's Set) comes up, while it waits for Yes or No: what it
    /// asks. Yes picks its cards; No skips it.
    pub fn optional_ask(&self) -> Option<String> {
        let sel = self.selection.as_ref().filter(|s| s.kind == SelKind::Target)?;
        if let Some(k) = self.leading_optional(sel) {
            return self.duel.choices(sel.source?).into_iter().nth(k).map(|c| c.prompt);
        }
        let p = self.progress(sel);
        if p.options.is_empty() || p.complete.is_none() || sel.asked.contains(&p.choice) {
            return None;
        }
        let choice = self.duel.choices(sel.source?).into_iter().nth(p.choice).filter(|c| c.min == 0 && !c.prompt.is_empty())?;
        Some(choice.prompt)
    }

    /// An optional choice that others come after (Enemy Controller's
    /// Tribute), not asked about yet: both ways are open.
    fn leading_optional(&self, sel: &Selection) -> Option<usize> {
        if !sel.picked.is_empty() {
            return None;
        }
        let choices = self.duel.choices(sel.source?);
        let k = choices.iter().position(|c| c.min == 0 && !c.prompt.is_empty()).filter(|k| k + 1 < choices.len() && !sel.asked.contains(k))?;
        let takes = |a: &Action| matches!(a, Action::Activate { targets, .. } if !segments(&choices, targets)[k].is_empty());
        (sel.candidates.iter().any(takes) && !sel.candidates.iter().all(takes)).then_some(k)
    }

    /// The optional choice's question answered: Yes, pick its cards; No,
    /// go without.
    pub fn answer_optional(&mut self, yes: bool) {
        if self.optional_ask().is_none() {
            return;
        }
        // One that others come after: the choices left are those with its
        // cards, or without.
        if let Some(k) = self.selection.as_ref().and_then(|s| self.leading_optional(s)) {
            let choices = self.selection.as_ref().and_then(|s| s.source).map(|s| self.duel.choices(s)).unwrap_or_default();
            if let Some(sel) = &mut self.selection {
                sel.asked.push(k);
                sel.candidates.retain(|a| matches!(a, Action::Activate { targets, .. } if segments(&choices, targets)[k].is_empty() != yes));
            }
            self.version += 1;
            return;
        }
        if yes {
            let Some(sel) = &self.selection else { return };
            let k = self.progress(sel).choice;
            if let Some(sel) = &mut self.selection {
                sel.asked.push(k);
            }
            self.version += 1;
        } else {
            self.finish();
        }
    }

    /// Cards/zones to outline as clickable.
    pub fn selectable(&self) -> Vec<CardRef> {
        if let Some(sel) = &self.selection {
            if self.optional_ask().is_some() {
                return Vec::new();
            }
            return self.selection_options(sel);
        }
        if !self.human_to_act() || !matches!(self.duel.prompt().kind, PromptKind::Idle | PromptKind::SummonOrSet { .. }) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for a in self.legal() {
            if let Some(r) = action_subject(&a)
                && !out.contains(&r)
            {
                out.push(r);
            }
        }
        out
    }

    pub(crate) fn selection_options(&self, sel: &Selection) -> Vec<CardRef> {
        // Every card the effect offers, those picked already included (to
        // pick them back).
        if let SelKind::HandPick { .. } | SelKind::FieldPick { .. } = sel.kind {
            // A Ritual Summon's Tributes, a Fusion Summon's materials:
            // those that still leave a way to
            // finish, and the ones picked (to take back).
            if self.duel.pick_narrows() {
                let mut out = sel.picked.clone();
                out.extend(self.duel.pick_allowed(&sel.picked));
                return out;
            }
            return self.duel.pick_options();
        }
        let op = opponent(HUMAN);
        let mut out = Vec::new();
        for a in &sel.candidates {
            let refs: Vec<CardRef> = match (&sel.kind, a) {
                (
                    SelKind::Tributes(_),
                    Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. },
                ) => {
                    let refs: Vec<CardRef> = tributes.iter().map(|&z| tribute_ref(z)).collect();
                    if sel.picked.iter().all(|p| refs.contains(p)) {
                        refs.into_iter().filter(|r| !sel.picked.contains(r)).collect()
                    } else {
                        vec![]
                    }
                }
                // Its picks too, to take them back; a choice held for Done:
                // its cards, to pick another instead.
                // Earlier choices' picks (Polymerization's Fusion Monster,
                // while its materials are picked) are left out.
                (SelKind::Target, _) => {
                    let k = self.current_choice(sel);
                    let mut out: Vec<CardRef> = sel.picked.iter().skip(self.picks_before(sel, k)).copied().collect();
                    let more = match sel.review {
                        Some(k) => self.choice_cards(sel, k),
                        None => self.progress(sel).options,
                    };
                    out.extend(more.into_iter().filter(|o| !sel.picked.contains(o)));
                    return out;
                }
                (
                    SelKind::AttackTarget,
                    Action::Attack {
                        target: AttackTarget::Monster(z),
                        ..
                    },
                ) => vec![CardRef::monster(op, *z)],
                (SelKind::Ride(_), Action::Pick { card }) => vec![*card],
                (SelKind::Activation, Action::Activate { source, .. }) => vec![*source],
                (SelKind::Activation, Action::NormalSummon { .. }) => super::action_subject(a).into_iter().collect(),
                _ => vec![],
            };
            for r in refs {
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        }
        out
    }

    /// Whether the selection in progress takes cards of the human's hand
    /// (or already has): the hand shows its inactive / hovered / selected
    /// states.
    /// Whether the hand's pickable cards pulse, as targets on the field do
    /// (an effect's targets, Polymerization's materials), rather than
    /// light up only when pointed at (a discard).
    pub fn hand_flashing(&self) -> bool {
        self.selection.as_ref().is_some_and(|s| matches!(s.kind, SelKind::Target | SelKind::Activation | SelKind::FieldPick { .. }))
    }

    pub fn hand_picking(&self) -> bool {
        let in_hand = |r: &CardRef| r.player == HUMAN && r.loc == Location::Hand;
        self.selection.as_ref().is_some_and(|sel| sel.picked.iter().any(in_hand) || self.selection_options(sel).iter().any(in_hand))
    }

    /// The hand cards a selection has picked: they stay raised.
    pub fn lifted(&self) -> &[CardRef] {
        match &self.selection {
            Some(sel) if self.hand_picking() => &sel.picked,
            _ => &[],
        }
    }

    /// The choice to highlight first in the selection in progress: for an
    /// attack, the target zone closest to the attacker's.
    pub fn first_option(&self) -> Option<CardRef> {
        let sel = self.selection.as_ref()?;
        let opts = self.selection_options(sel);
        let from = sel.attacker.map_or(0, |a| a.idx) as i32;
        opts.into_iter().min_by_key(|o| ((o.idx as i32 - from).abs(), o.player != HUMAN, o.idx))
    }

    /// The human's monster zones whose monster can attack now.
    fn ready_zones(&self) -> Vec<usize> {
        if !self.human_to_act() || self.duel.prompt().kind != PromptKind::Idle {
            return vec![];
        }
        let mut ready: Vec<usize> = self
            .legal()
            .into_iter()
            .filter_map(|a| match a {
                Action::Attack { attacker, .. } => Some(attacker),
                _ => None,
            })
            .collect();
        ready.sort_unstable();
        ready.dedup();
        ready
    }

    /// The monsters that show the attack marker: every one of the human's
    /// that can attack now, and the one choosing a target.
    pub fn attack_markers(&self) -> Vec<CardRef> {
        let mut v: Vec<CardRef> = self.ready_zones().into_iter().map(|z| CardRef::monster(HUMAN, z)).collect();
        if let Some(a) = self.selection.as_ref().and_then(|s| s.attacker)
            && !v.contains(&a)
        {
            v.push(a);
        }
        v
    }

    /// The human's next monster (after zone `from`, wrapping round) that
    /// can still attack now.
    pub fn next_attacker(&self, from: usize) -> Option<CardRef> {
        let ready = self.ready_zones();
        (1..=MONSTER_ZONES)
            .map(|k| (from + k) % MONSTER_ZONES)
            .find(|z| ready.contains(z))
            .map(|z| CardRef::monster(HUMAN, z))
    }

    pub(crate) fn pick(&mut self, mut sel: Selection, r: Option<CardRef>) {
        let Some(r) = r else {
            self.selection = Some(sel);
            return;
        };
        if !self.selection_options(&sel).contains(&r) {
            self.selection = Some(sel);
            return;
        }
        match sel.kind {
            SelKind::HandPick { max, .. } => {
                // Picking a card again takes it back.
                if let Some(i) = sel.picked.iter().position(|p| *p == r) {
                    sel.picked.remove(i);
                } else if sel.picked.len() < max {
                    sel.picked.push(r);
                }
                // All the cards (a Ritual Summon's Levels made): sure
                // about them?
                self.confirm_pick = if self.duel.pick_ritual().is_some() { self.duel.pick_complete(&sel.picked) } else { sel.picked.len() == max };
                self.selection = Some(sel);
            }
            SelKind::FieldPick { max, .. } => {
                if let Some(i) = sel.picked.iter().position(|p| *p == r) {
                    sel.picked.remove(i);
                } else if sel.picked.len() < max {
                    sel.picked.push(r);
                }
                // A Ritual Summon's Tributes, once their Levels are made:
                // sure about them?
                if self.duel.pick_ritual().is_some() {
                    self.confirm_pick = self.duel.pick_complete(&sel.picked);
                    self.selection = Some(sel);
                    return;
                }
                // "Up to" some number waits for Done; so do Fusion
                // Materials.
                let done = !self.duel.pick_narrows() && sel.picked.len() == max && matches!(sel.kind, SelKind::FieldPick { min, .. } if min == max);
                self.selection = Some(sel);
                if done {
                    self.finish();
                }
            }
            SelKind::Tributes(n) => {
                sel.picked.push(r);
                if sel.picked.len() < n {
                    self.selection = Some(sel);
                    return;
                }
                let picked = sel.picked.clone();
                let found = sel.candidates.into_iter().find(|a| match a {
                    Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. } => {
                        tributes.len() == picked.len() && tributes.iter().all(|&z| picked.contains(&tribute_ref(z)))
                    }
                    _ => false,
                });
                if let Some(mut a) = found {
                    // In the order picked: it goes to the first one's zone.
                    if let Action::NormalSummon { tributes, .. } | Action::SetMonster { tributes, .. } = &mut a {
                        tributes.sort_by_key(|&z| picked.iter().position(|&p| p == tribute_ref(z)));
                    }
                    self.apply(a);
                }
            }
            SelKind::Target => {
                // Picking a target again takes it back (and those after it).
                if let Some(i) = sel.picked.iter().position(|p| *p == r) {
                    sel.picked.truncate(i);
                    sel.review = None;
                    self.selection = Some(sel);
                    self.version += 1;
                    return;
                }
                // Held for Done: another card of that choice instead.
                if let Some(k) = sel.review {
                    let before = self.picks_before(&sel, k);
                    sel.picked.truncate(before);
                    sel.picked.push(r);
                    self.selection = Some(sel);
                    self.version += 1;
                    return;
                }
                let k0 = self.progress(&sel).choice;
                sel.picked.push(r);
                let p = self.progress(&sel);
                // A choice picked from a list, with more to come: held for
                // Done, so the list doesn't turn into the next question.
                let finished = p.complete.is_some() && p.options.is_empty();
                if off_field(r) && k0 != usize::MAX && p.choice != k0 && !finished {
                    sel.review = Some(k0);
                    self.selection = Some(sel);
                    return;
                }
                match p.complete {
                    // Nothing more to pick, and a set number of them: go.
                    // "Up to" some number waits for Done.
                    Some(a) if p.options.is_empty() && !self.target_count_varies(&sel) => self.apply(a),
                    _ => self.selection = Some(sel),
                }
            }
            // A monster in the GY to Normal Summon (Skull Servant): how, if
            // there is more than one way (1 Tribute or 2).
            SelKind::Activation if sel.candidates.iter().any(|a| matches!(a, Action::NormalSummon { .. })) => {
                self.selection = None;
                let mut items: Vec<MenuItem> = self.commands_for(r).into_iter().filter(|i| i.label.starts_with("Summon")).collect();
                if items.len() == 1 {
                    self.run(items.remove(0).then);
                } else if !items.is_empty() {
                    self.menu = Some(Menu { at: r, items });
                    self.version += 1;
                }
            }
            SelKind::Activation => {
                let group: Vec<Action> = sel
                    .candidates
                    .into_iter()
                    .filter(|a| matches!(a, Action::Activate { source, .. } if *source == r))
                    .collect();
                let select = self.always_select(r);
                if let Some(then) = activation(r, group, select, self.duel.window_card()) {
                    self.run(then);
                }
            }
            SelKind::Ride(rider) => self.ride(rider, r),
            SelKind::AttackTarget => {
                let found = sel.candidates.into_iter().find(|a| {
                    matches!(a, Action::Attack { target: AttackTarget::Monster(z), .. } if *z == r.idx)
                });
                if let Some(a) = found {
                    self.apply(a);
                }
            }
        }
    }

    /// Where a target selection stands (see [`Progress`]).
    pub(crate) fn progress(&self, sel: &Selection) -> Progress {
        let choices = sel.source.map(|s| self.duel.choices(s)).unwrap_or_default();
        let mut p = Progress { options: Vec::new(), complete: None, choice: usize::MAX };
        for a in &sel.candidates {
            let Action::Activate { targets, .. } = a else { continue };
            if !sel.picked.iter().all(|x| targets.contains(x)) {
                continue;
            }
            let segs = segments(&choices, targets);
            // The first choice not fully picked yet.
            let Some(k) = segs.iter().position(|seg| seg.iter().any(|t| !sel.picked.contains(t))) else {
                // Ordered picks (Big Eye): the action in the order picked.
                if targets.len() == sel.picked.len() && (p.complete.is_none() || targets == &sel.picked) {
                    p.complete = Some(a.clone());
                }
                continue;
            };
            // Picks must all belong to that choice or earlier ones.
            if !sel.picked.iter().all(|x| segs[..=k].iter().any(|seg| seg.contains(x))) {
                continue;
            }
            p.choice = p.choice.min(k);
            for &t in &segs[k] {
                if !sel.picked.contains(&t) && !p.options.contains(&t) {
                    p.options.push(t);
                }
            }
        }
        p
    }

    /// The selection in progress as its banner shows it: the card asking,
    /// what it asks (the card's own name off the front, "this card's ATK"
    /// as the figure, an aside as a hint) and how many are picked.
    pub fn selection_head(&self) -> Option<PromptHead> {
        let sel = self.selection.as_ref()?;
        let hand_source = || match self.duel.prompt().kind {
            PromptKind::Pick { card } => Some(card),
            _ => None,
        };
        match &sel.kind {
            // The hand size limit: the rule asks, with the limit as a hint.
            SelKind::HandPick { max, .. } if self.duel.hand_limit_discard().is_some() => {
                let (limit, held) = self.duel.hand_limit_discard().expect("checked");
                let mut head = super::split_head("", &sel.title);
                head.hint = Some(format!("Your hand size limit is {limit} · you hold {held}"));
                Some(PromptHead {
                    source: None,
                    what: "End Phase",
                    head,
                    count: Some((sel.picked.len(), *max)),
                    rule: Some(("Hand size limit", "back_hand")),
                })
            }
            SelKind::HandPick { max, .. } => {
                let source = hand_source();
                let name = source.map(|id| self.card_name(id)).unwrap_or_default();
                let good = self.duel.pick_prompt().is_some_and(|(_, good)| good);
                let ritual = self.duel.pick_ritual().is_some();
                Some(PromptHead {
                    source,
                    what: if ritual { "Ritual Summon" } else if good { "From your hand" } else { "Discard" },
                    head: super::split_head(&name, &sel.title),
                    count: Some(self.pick_count(sel, *max)),
                    rule: None,
                })
            }
            SelKind::FieldPick { max, .. } => {
                let source = hand_source();
                let name = source.map(|id| self.card_name(id)).unwrap_or_default();
                Some(PromptHead {
                    source,
                    what: if self.duel.pick_ritual().is_some() { "Ritual Summon" } else { "Effect" },
                    head: super::split_head(&name, &sel.title),
                    count: Some(self.pick_count(sel, *max)),
                    rule: None,
                })
            }
            SelKind::Target => {
                let source = sel.source?;
                let forced = self.duel.choosing_card().filter(|_| sel.forced);
                let id = forced.map(|(id, _)| id).or_else(|| self.duel.card_at(source));
                let p = self.progress(sel);
                let choices = self.duel.choices(source);
                // Picks made for this choice: the earlier ones each took
                // their minimum (see `segments`).
                let k = sel.review.unwrap_or(p.choice);
                let before: usize = choices.iter().take(k).map(|c| c.min).sum();
                // As many as some way to finish picks, where that is fewer
                // than it allows (Breath, before Rank III).
                let most = sel.candidates.iter().filter_map(|a| if let Action::Activate { targets, .. } = a { segments(&choices, targets).get(k).map(Vec::len) } else { None }).max();
                let choice = choices.into_iter().nth(k);
                let prompt = choice.as_ref().map(|c| c.prompt.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Choose a target".into());
                // The card's figures as they are now, while it is a monster
                // on the field.
                let on_field = source.loc == Location::Monster && self.duel.field_card(source).is_some();
                let prompt = if on_field {
                    super::fill_figures(&prompt, Some(self.duel.atk(source)), Some(self.duel.def(source)))
                } else {
                    prompt
                };
                let name = id.map(|id| self.card_name(id)).unwrap_or_default();
                let count = choice.map(|c| (sel.picked.len().saturating_sub(before), c.max.map_or(c.min, |m| m.min(most.unwrap_or(m))).max(1)));
                Some(PromptHead {
                    source: id,
                    what: if matches!(forced, Some((_, true))) { "Flip effect" } else { "Effect" },
                    head: super::split_head(&name, &prompt),
                    count,
                    rule: None,
                })
            }
            SelKind::Tributes(n) => Some(PromptHead {
                source: None,
                what: "",
                head: super::split_head("", &sel.title),
                count: Some((sel.picked.len(), *n)),
                rule: None,
            }),
            SelKind::Ride(rider) => Some(PromptHead {
                source: self.duel.card_at(*rider),
                what: "Dragonriders",
                head: super::split_head("", &sel.title),
                count: None,
                rule: None,
            }),
            SelKind::AttackTarget | SelKind::Activation => Some(PromptHead {
                source: sel.attacker.and_then(|r| self.duel.card_at(r)),
                what: if sel.kind == SelKind::AttackTarget { "Attack" } else { "" },
                head: super::split_head("", &sel.title),
                count: None,
                rule: None,
            }),
        }
    }

    /// The banner text for the selection in progress.
    pub fn selection_title(&self) -> String {
        let Some(sel) = &self.selection else { return String::new() };
        if let SelKind::HandPick { max, .. } = sel.kind {
            let (n, of) = self.pick_count(sel, max);
            return format!("{} ({n}/{of})", sel.title);
        }
        if sel.kind != SelKind::Target {
            return sel.title.clone();
        }
        let source = sel.source.expect("target selections have a source");
        // A mandatory effect's card may no longer be where it was used from
        // (Sangan in the GY, Share the Pain's follow-up).
        let forced = self.duel.choosing_card().filter(|_| sel.forced);
        let name = forced
            .map(|(id, _)| id)
            .or_else(|| self.duel.card_at(source))
            .map(|id| self.card_name(id))
            .unwrap_or_default();
        let p = self.progress(sel);
        let choice = self.duel.choices(source).into_iter().nth(p.choice);
        let mut prompt = target_prompt(choice.as_ref(), &p.options);
        // Cards chosen in the hand (a discard): how many of how many.
        let in_hand = |r: &CardRef| r.player == HUMAN && r.loc == Location::Hand;
        if let Some(c) = &choice
            && !p.options.is_empty()
            && p.options.iter().all(in_hand)
        {
            let n = sel.picked.iter().filter(|r| in_hand(r)).count();
            prompt = format!("{prompt} ({n}/{})", c.max.unwrap_or(c.min));
        }
        let what = match forced {
            Some((_, true)) => format!("{name}'s flip effect"),
            _ => name,
        };
        format!("{what}: {prompt}")
    }

    /// The selection's picks already make a whole action but more may be
    /// added (e.g. 1 of "up to 2"): it can be finished with a Done button.
    /// A pick from the hand can always be confirmed once it has its
    /// minimum.
    pub fn can_finish(&self) -> bool {
        let Some(sel) = &self.selection else { return false };
        match sel.kind {
            SelKind::HandPick { .. } | SelKind::FieldPick { .. } => self.duel.pick_complete(&sel.picked),
            SelKind::Target if sel.review.is_some() => true,
            SelKind::Target => {
                let p = self.progress(sel);
                p.complete.is_some() && (!p.options.is_empty() || self.target_count_varies(sel))
            }
            _ => false,
        }
    }

    /// Every card choice `k` could take (whatever was picked for it).
    pub(crate) fn choice_cards(&self, sel: &Selection, k: usize) -> Vec<CardRef> {
        let choices = sel.source.map(|s| self.duel.choices(s)).unwrap_or_default();
        let mut out = Vec::new();
        for a in &sel.candidates {
            let Action::Activate { targets, .. } = a else { continue };
            for &t in segments(&choices, targets).get(k).map(Vec::as_slice).unwrap_or_default() {
                if !out.contains(&t) {
                    out.push(t);
                }
            }
        }
        out
    }

    /// How many picks the choices before `k` take (each its minimum).
    fn picks_before(&self, sel: &Selection, k: usize) -> usize {
        let choices = sel.source.map(|s| self.duel.choices(s)).unwrap_or_default();
        choices.iter().take(k).map(|c| c.min).sum()
    }

    /// The choice the selection is on: one held for Done, else the first
    /// not fully picked, else (all picked) the last.
    fn current_choice(&self, sel: &Selection) -> usize {
        if let Some(k) = sel.review {
            return k;
        }
        let p = self.progress(sel);
        if p.choice != usize::MAX {
            return p.choice;
        }
        sel.source.map_or(0, |s| self.duel.choices(s).len().saturating_sub(1))
    }

    /// Whether the effect takes "up to" some number of targets (Gravedigger
    /// Ghoul): its target lists aren't all the same length.
    fn target_count_varies(&self, sel: &Selection) -> bool {
        let mut lens = sel.candidates.iter().filter_map(|a| match a {
            Action::Activate { targets, .. } => Some(targets.len()),
            _ => None,
        });
        lens.next().is_some_and(|n| lens.any(|m| m != n))
    }

    /// The Done button in the prompt bar. A hand pick with a set number of
    /// cards asks "Discard these cards?" by itself once it has them, so it
    /// has none; one that takes "up to" some number does.
    pub fn done_in_bar(&self) -> bool {
        let fixed = self.selection.as_ref().is_some_and(|s| matches!(s.kind, SelKind::HandPick { min, max } if min == max));
        self.can_finish() && !fixed
    }

    /// Every Fusion Material is picked: only Done and Cancel are left to
    /// press (a controller's highlight stays on them).
    pub fn materials_held(&self) -> bool {
        self.selection.as_ref().is_some_and(|s| matches!(s.kind, SelKind::FieldPick { .. })) && self.duel.pick_narrows() && self.duel.pick_ritual().is_none() && self.can_finish()
    }

    /// A pick's count for its head: the cards picked of the most, or for a
    /// Ritual Summon's Tributes, their Levels of the Level to make.
    fn pick_count(&self, sel: &Selection, max: usize) -> (usize, usize) {
        match self.duel.pick_ritual() {
            Some(level) => (sel.picked.iter().map(|&r| self.duel.level_of(r) as usize).sum(), level.max(0) as usize),
            None => (sel.picked.len(), max),
        }
    }

    /// The pick asks "... these cards?" before it is sent: a hand pick, or
    /// a Ritual Summon's Tributes.
    fn confirms(&self, sel: &Selection) -> bool {
        matches!(sel.kind, SelKind::HandPick { .. }) || matches!(sel.kind, SelKind::FieldPick { .. }) && self.duel.pick_ritual().is_some()
    }

    /// Done was pressed: a hand pick (or a Ritual Summon's Tributes) asks
    /// first.
    pub fn done(&mut self) {
        if self.selection.as_ref().is_some_and(|s| self.confirms(s)) {
            if self.can_finish() {
                self.confirm_pick = true;
                self.version += 1;
            }
        } else {
            self.finish();
        }
    }

    /// The question over a hand pick's cards, once asked: its title and the
    /// cards picked (to preview).
    pub fn pick_confirm(&self) -> Option<(String, Vec<CardId>)> {
        let sel = self.selection.as_ref().filter(|s| self.confirm_pick && self.confirms(s))?;
        let good = self.duel.pick_prompt().is_some_and(|(_, good)| good);
        let title = if self.duel.pick_ritual().is_some() {
            "Tribute these cards?"
        } else if good {
            "Choose these cards?"
        } else {
            "Discard these cards?"
        };
        Some((title.into(), sel.picked.iter().filter_map(|&r| self.duel.card_at(r)).collect()))
    }

    /// Use the picks so far (the Done button).
    pub fn finish(&mut self) {
        self.confirm_pick = false;
        let Some(sel) = &self.selection else { return };
        if let SelKind::HandPick { min, max } | SelKind::FieldPick { min, max } = sel.kind {
            if sel.picked.len() >= min {
                let picked = sel.picked.clone();
                self.take_hand_picks(&picked, max);
            }
            return;
        }
        // A choice held for Done: on to the next one.
        if sel.kind == SelKind::Target && sel.review.is_some() {
            if let Some(sel) = &mut self.selection {
                sel.review = None;
            }
            self.version += 1;
            return;
        }
        if let Some(a) = self.progress(sel).complete {
            self.apply(a);
        }
    }

    /// The cards a hand pick takes from, if the engine is asking the
    /// human to pick from their own hand alone (anything else stays a
    /// window prompt's list).
    pub(crate) fn hand_pick_options(&self) -> Option<Vec<CardRef>> {
        let prompt = self.duel.prompt();
        if self.scripted || prompt.player != HUMAN || !matches!(prompt.kind, PromptKind::Pick { .. }) {
            return None;
        }
        let options = self.duel.pick_options();
        (!options.is_empty() && options.iter().all(|r| r.player == HUMAN && r.loc == Location::Hand)).then_some(options)
    }

    /// The field cards a YGOScript `select` asks the human to pick from,
    /// when they are all on the field: picked there, not in a list.
    pub(crate) fn field_pick_options(&self) -> Option<Vec<CardRef>> {
        let prompt = self.duel.prompt();
        if self.scripted || prompt.player != HUMAN || !matches!(prompt.kind, PromptKind::Pick { .. }) || !self.duel.script_pick() {
            return None;
        }
        let options = self.duel.pick_options();
        let on_field = |r: &CardRef| matches!(r.loc, Location::Monster | Location::SpellTrap | Location::FieldZone);
        // With some of the human's hand too (a Ritual Summon's Tributes).
        let mine_in_hand = |r: &CardRef| r.player == HUMAN && r.loc == Location::Hand;
        (options.iter().any(on_field) && options.iter().all(|r| on_field(r) || mine_in_hand(r))).then_some(options)
    }

    /// Open the hand pick (or YGOScript field pick) the engine is asking
    /// for (once effects have played). Returns whether it did.
    pub(crate) fn sync_hand_pick(&mut self) -> bool {
        if self.selection.is_some() || self.fx.busy() || self.duel.is_over() {
            return false;
        }
        if let Some(options) = self.field_pick_options() {
            let Some(progress) = self.duel.pick_progress() else { return false };
            let PromptKind::Pick { card } = self.duel.prompt().kind else { return false };
            let title = self
                .duel
                .pick_prompt()
                .map(|(p, _)| p.to_string())
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| format!("{}: choose a card", self.card_name(card)));
            self.selection = Some(Selection {
                forced: true,
                ..Selection::new(title, SelKind::FieldPick { min: progress.min, max: progress.max }, Vec::new())
            });
            self.menu = None;
            self.focus_request = options.first().copied();
            self.version += 1;
            return true;
        }
        let Some(options) = self.hand_pick_options() else { return false };
        let Some(progress) = self.duel.pick_progress() else { return false };
        let PromptKind::Pick { card } = self.duel.prompt().kind else { return false };
        let title = self
            .duel
            .pick_prompt()
            .map(|(p, _)| p.to_string())
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| format!("{}: choose cards from your hand", self.card_name(card)));
        // No cancel: B takes back the last pick.
        self.selection = Some(Selection {
            forced: true,
            ..Selection::new(title, SelKind::HandPick { min: progress.min, max: progress.max }, Vec::new())
        });
        self.menu = None;
        self.focus_request = options.first().copied();
        self.version += 1;
        true
    }

    /// Hand the engine the cards picked in the hand, one pick at a time,
    /// then stop picking if the effect takes fewer than `max`.
    fn take_hand_picks(&mut self, picked: &[CardRef], max: usize) {
        for &r in picked {
            if !self.duel.pick_options().contains(&r) {
                break;
            }
            self.apply(Action::Pick { card: r });
        }
        // Short of the most the effect takes, or a Ritual Summon's Levels
        // made: it is still asking, and this is enough ("up to").
        let _ = max;
        if self.duel.pick_progress().is_some() && self.legal().contains(&Action::Pass) {
            self.apply(Action::Pass);
        }
    }

    /// The cards of the pile `r` stands for.
    pub fn pile(&self, r: CardRef) -> &[CardId] {
        let pl = &self.duel.players[r.player];
        match r.loc {
            Location::Grave => &pl.graveyard,
            Location::Extra => &pl.extra,
            Location::Banished => &pl.banished,
            _ => &[],
        }
    }

    /// Picking in the card list from both players' piles (Monster
    /// Reborn): the sides with a card to pick, yours first (none when the
    /// cards are all one player's).
    pub fn list_sides(&self) -> Vec<PlayerId> {
        let Some(sel) = &self.selection else { return Vec::new() };
        let opts: Vec<CardRef> = self.selection_options(sel).into_iter().filter(|r| off_field(*r)).collect();
        let sides: Vec<PlayerId> = [HUMAN, opponent(HUMAN)].into_iter().filter(|&p| opts.iter().any(|r| r.player == p)).collect();
        if sides.len() > 1 { sides } else { Vec::new() }
    }

    /// The side the card list shows while picking from both (see
    /// [`Battle::list_sides`]).
    pub fn shown_side(&self) -> Option<PlayerId> {
        let sides = self.list_sides();
        self.list_side.filter(|p| sides.contains(p)).or_else(|| sides.first().copied())
    }

    /// LB / RB: the other side's cards.
    pub fn step_list_side(&mut self) -> bool {
        let sides = self.list_sides();
        let Some(now) = self.shown_side() else { return false };
        let Some(next) = sides.into_iter().find(|&p| p != now) else { return false };
        self.list_side = Some(next);
        self.version += 1;
        true
    }

    /// A player's pile as a title: "Your Graveyard", "Kaiba's banished
    /// cards", "Your Extra Deck".
    pub fn pile_title(&self, player: PlayerId, loc: Location) -> String {
        let whose = if player == HUMAN { "Your".to_string() } else { format!("{}'s", self.opponent_name) };
        let what = match loc {
            Location::Extra => "Extra Deck",
            Location::Banished => "banished cards",
            Location::Deck => "Deck",
            _ => "Graveyard",
        };
        format!("{whose} {what}")
    }

    /// A card list to show over the field: the off-field cards a selection
    /// can pick (and those already picked), or the pile being viewed.
    /// Each entry: (where it is, the card, whether it can be picked, picked).
    pub fn card_list(&self) -> Option<(String, Vec<ListCard>)> {
        if let Some(sel) = &self.selection {
            let mut opts: Vec<CardRef> = self.selection_options(sel).into_iter().filter(|r| off_field(*r)).collect();
            let mut picked: Vec<CardRef> = sel.picked.iter().copied().filter(|r| off_field(*r)).collect();
            let mut refs: Vec<CardRef> = if sel.kind == SelKind::Target {
                // Only the cards of the choice it is on (Polymerization's
                // Fusion Monster, not its materials), every one of them,
                // dimmed while it can't be added (Gravedigger Ghoul with its
                // 2 picked).
                self.choice_cards(sel, self.current_choice(sel)).into_iter().filter(|r| off_field(*r)).collect()
            } else {
                if opts.is_empty() && picked.is_empty() {
                    return None;
                }
                // Tributes from the GY or the field (Family Plot): the list
                // covers the field, so all of them are in it.
                if matches!(sel.kind, SelKind::Tributes(_)) {
                    opts = self.selection_options(sel);
                    picked = sel.picked.clone();
                }
                picked.iter().chain(&opts).copied().collect()
            };
            if refs.is_empty() {
                return None;
            }
            refs.sort_by_key(|r| (r.player != HUMAN, r.loc as u8, r.idx));
            refs.dedup();
            let cards = refs
                .into_iter()
                .filter_map(|r| Some((r, self.duel.card_at(r)?, opts.contains(&r), picked.contains(&r))))
                .collect();
            return Some((self.selection_title(), cards));
        }
        let v = self.viewer.filter(|v| v.loc != Location::Grave || !self.duel.grave_hidden(v.player))?;
        let pile = self.pile(v);
        // Newest first.
        let cards = (0..pile.len())
            .rev()
            .map(|i| (CardRef::new(v.player, v.loc, i), pile[i]))
            .filter(|&(r, _)| v.loc != Location::Banished || self.banished_seen(r).is_some())
            .map(|(r, c)| (r, c, false, false))
            .collect();
        Some((self.pile_title(v.player, v.loc), cards))
    }
}

/// What a target pick asks: its own text, else worded from its candidates
/// ("Choose 2 of your monsters", "Choose 1 of your opponent's monsters"),
/// else "Choose a target".
fn target_prompt(choice: Option<&Choice>, options: &[CardRef]) -> String {
    let Some(c) = choice else { return "Choose a target".into() };
    if !c.prompt.is_empty() {
        return c.prompt.clone();
    }
    let monsters = !options.is_empty() && options.iter().all(|r| r.loc == Location::Monster);
    let whose = options.first().map(|r| r.player).filter(|&p| options.iter().all(|r| r.player == p));
    match (monsters, whose) {
        (true, Some(p)) => {
            let count = match c.max {
                Some(max) if max > c.min => format!("up to {max}"),
                _ => c.min.max(1).to_string(),
            };
            let whose = if p == HUMAN { "your" } else { "your opponent's" };
            let what = if c.min.max(1) == 1 && c.max.is_none_or(|m| m <= 1) { "monster" } else { "monsters" };
            format!("Choose {count} of {whose} {what}")
        }
        _ => "Choose a target".into(),
    }
}
