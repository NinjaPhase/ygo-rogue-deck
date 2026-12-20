//! Response windows: the question the duel asks between steps (activate
//! something? which?), and the chain modes that answer it for you.

use duel_core::*;
use duel_core::engine::{WindowCause, opponent};

use crate::scene::HUMAN;
use super::{Battle, SelKind, Selection, Then, action_subject, activation};

/// How the human answers response windows while a button is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainMode {
    /// Stop at every window, even with nothing to activate.
    Full,
    /// Pass every window.
    Skip,
}

/// One link of the chain a response window shows: its card and who
/// activated it.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainLink {
    pub card: CardId,
    pub player: PlayerId,
}

/// How a window's options are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Buttons under the question (Yes / No, zones, ...), in the window at
    /// the top of the field.
    Buttons,
    /// A banner at the top of the field, its buttons under the question:
    /// the choice itself is made on the field or in the hand.
    Banner,
    /// The rest are modals over the field, the asking card's art and name
    /// over the question. Cards to choose, as cards.
    Cards,
    /// Icons with their names (a Type, an Attribute).
    Icons,
    /// Number tiles (a Level, an amount of LP).
    Numbers,
    /// Full-width rows, left-aligned and numbered (long effect options).
    Rows,
    /// Card names to declare: rows with the card's art.
    CardRows,
    /// Heads / Tails.
    Coin,
}

/// What an option shows besides its label.
#[derive(Debug, Clone, PartialEq)]
pub enum Face {
    /// Only its label: in a modal, a button under the choices (Done).
    Text,
    /// A card (None: face down, as a card in the opponent's hand).
    Card(Option<CardId>),
    /// An icon, its path under `assets/img/icons/ygo`.
    Icon(String),
    /// A number tile.
    Number(u32),
}

/// A response window offered to the human.
pub struct WindowPrompt {
    pub title: String,
    /// The chain so far, first link first.
    pub chain: Vec<ChainLink>,
    pub options: Vec<(String, Then)>,
    /// What each option shows (as many as `options`).
    pub faces: Vec<Face>,
    /// The option highlighted first (the controller's A runs it).
    pub focus: usize,
    /// Options one above the other (Yes / No) instead of in a row.
    pub stacked: bool,
    pub look: Look,
    /// The card asking, shown over the question.
    pub source: Option<CardId>,
    /// A word on what is asked, beside the card's name ("Declare").
    pub what: &'static str,
    /// Card names: how many of the first options were seen this duel.
    pub seen: usize,
}

impl WindowPrompt {
    pub(crate) fn new(title: String, chain: Vec<ChainLink>, options: Vec<(String, Then)>) -> Self {
        let faces = vec![Face::Text; options.len()];
        Self { title, chain, options, faces, focus: 0, stacked: false, look: Look::Buttons, source: None, what: "", seen: 0 }
    }

    /// Drawn as `look`, the options showing `faces`.
    fn shown(mut self, look: Look, faces: Vec<Face>) -> Self {
        debug_assert_eq!(faces.len(), self.options.len());
        self.look = look;
        self.faces = faces;
        self
    }

    /// Asked by the card `source`: `what` beside its name.
    fn by(mut self, source: CardId, what: &'static str) -> Self {
        self.source = Some(source);
        self.what = what;
        self
    }

    /// The question and its aside, the asking card's name taken off the
    /// front (see [`split_head`]).
    pub fn head(&self, source_name: &str) -> Head {
        split_head(source_name, &self.title)
    }

    /// Which option is No, when the options are Yes / No: the controller's
    /// B runs it.
    pub fn no_index(&self) -> Option<usize> {
        self.options.iter().map(|o| o.0.as_str()).eq(["Yes", "No"]).then_some(1)
    }

    /// The title as what just happened (if it says) and the question:
    /// "Yugi summoned Dark Magician. Activate the effect of a card?" is
    /// ("Yugi summoned Dark Magician.", "Activate the effect of a card?").
    pub fn event_and_question(&self) -> (Option<&str>, &str) {
        let t = self.title.as_str();
        match t.rfind(". ") {
            Some(i) if t.ends_with('?') => (Some(&t[..=i]), &t[i + 2..]),
            _ => (None, t),
        }
    }

    /// "Activate the effect of a card?": Yes, the default, picks the card
    /// among `acts` on the field (or in a list); No (B) does `no`.
    pub(crate) fn activate_or(title: String, chain: Vec<ChainLink>, acts: Vec<Action>, no: Action) -> Self {
        let yes = Then::Select(Selection::new("Choose a card to activate".into(), SelKind::Activation, acts));
        Self { stacked: true, ..Self::new(title, chain, vec![("Yes".into(), yes), ("No".into(), Then::Apply(no))]) }
    }
}

/// A prompt's question and the aside it ends with, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    pub question: String,
    pub hint: Option<String>,
}

/// `text` as a question under the card's name: "Last Will: Special Summon
/// a monster? (Done: wait ...)" by Last Will is "Special Summon a
/// monster?" with the hint "Done: wait ...". The name and its colon come
/// off the front, a closing full stop off the end, and the first letters
/// go up.
pub fn split_head(name: &str, text: &str) -> Head {
    let mut q = text.trim();
    if !name.is_empty()
        && let Some(rest) = q.strip_prefix(name)
        && let Some(rest) = rest.strip_prefix(": ")
    {
        q = rest;
    }
    let mut hint = None;
    if q.ends_with(')')
        && let Some(open) = q.rfind(" (")
    {
        hint = Some(upper_first(&q[open + 2..q.len() - 1]));
        q = &q[..open];
    }
    Head { question: upper_first(q.trim_end_matches('.')), hint }
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A prompt's "this card's ATK" (or DEF) as the figure the card has now:
/// Throwstone Unit's "DEF less than or equal to this card's ATK" with 1200
/// ATK reads "... to 1,200 ATK".
pub fn fill_figures(text: &str, atk: Option<i32>, def: Option<i32>) -> String {
    let mut out = text.to_string();
    for (stat, v) in [("ATK", atk), ("DEF", def)] {
        if let Some(v) = v {
            for phrase in [format!("this card's {stat}"), format!("this card’s {stat}")] {
                out = out.replace(&phrase, &format!("{} {stat}", crate::widgets::card_detail::thousands(v)));
            }
        }
    }
    out
}

/// The question of a response window that offers an activation.
const ACTIVATE_Q: &str = "Activate the effect of a card?";

impl Battle {
    /// "Activate the effect of a card?" (`title` ends with it), unless the
    /// one card that can is one of the human's sigils: then the sigil asks
    /// (its icon and name in the strip) its effect's own question ("Special
    /// Summon a "Dark Magician" monster?", the effect's `ask`), Yes / No in
    /// a row, and Yes uses it at once (no card to pick at the side).
    fn activate_or(&self, title: String, chain: Vec<ChainLink>, acts: Vec<Action>, no: Action) -> WindowPrompt {
        let source = acts.first().and_then(action_subject);
        let sigil = source
            .filter(|r| r.loc == Location::Sigil && r.player == HUMAN && acts.iter().all(|a| action_subject(a) == Some(*r)))
            .and_then(|r| Some((r, self.duel.card_at(r)?)))
            .filter(|&(_, id)| self.sigil_badge(id).is_some_and(|s| !s.curse));
        let Some((r, id)) = sigil else { return WindowPrompt::activate_or(title, chain, acts, no) };
        let ask = acts.iter().find_map(|a| match a {
            Action::Activate { source, targets } => self.duel.activation_effect(*source, targets)?.ask.clone(),
            _ => None,
        });
        let question = ask.unwrap_or_else(|| format!("Use {}?", self.card_name(id)));
        let title = match title.strip_suffix(ACTIVATE_Q) {
            Some(event) => format!("{event}{question}"),
            None => question,
        };
        let Some(yes) = activation(r, acts, self.always_select(r)) else {
            return WindowPrompt::new(title, chain, vec![("OK".into(), Then::Apply(no))]).by(id, "Sigil");
        };
        WindowPrompt::new(title, chain, vec![("Yes".into(), yes), ("No".into(), Then::Apply(no))]).by(id, "Sigil")
    }

    /// The response window offered to the human, if one is open.
    pub fn window_prompt(&self) -> Option<WindowPrompt> {
        if !self.human_to_act() || self.selection.is_some() {
            return None;
        }
        // A coin to call (EDOPro asks with a Heads / Tails option box).
        if let PromptKind::CallCoin { card } = self.duel.prompt().kind {
            return Some(
                WindowPrompt::new(
                    format!("{}: call the coin toss.", self.card_name(card)),
                    Vec::new(),
                    [true, false]
                        .into_iter()
                        .map(|heads| (crate::fx::coin_face(heads).to_string(), Then::Apply(Action::CallCoin { heads })))
                        .collect(),
                )
                .shown(Look::Coin, vec![Face::Text, Face::Text])
                .by(card, "Coin toss"),
            );
        }
        // A script's `choose_player()` (Mooyan Curry): which player.
        if let PromptKind::ChoosePlayer { card } = self.duel.prompt().kind {
            let options = [("You", false), ("Your opponent", true)]
                .into_iter()
                .map(|(label, opponent)| (label.to_string(), Then::Apply(Action::ChoosePlayer { opponent })))
                .collect();
            return Some(WindowPrompt::new("Choose 1 player".to_string(), Vec::new(), options).by(card, "Effect"));
        }
        // A monster Special Summoned by a script (Monster Reborn): in which
        // position.
        if let PromptKind::ChoosePosition { card, monster } = self.duel.prompt().kind {
            let options = [("Attack Position", false), ("Defense Position", true)]
                .into_iter()
                .map(|(label, defense)| (label.to_string(), Then::Apply(Action::ChoosePosition { defense })))
                .collect();
            return Some(
                WindowPrompt::new(format!("Special Summon {} in which position?", self.card_name(monster)), Vec::new(), options)
                    .by(card, "Special Summon"),
            );
        }
        // Divine Gambler: choose the coin's face or the die's number.
        if let PromptKind::ChooseToss { card, die } = self.duel.prompt().kind {
            let (what, options): (&str, Vec<(String, Then)>) = if die {
                ("choose the die roll", (1..=6).map(|n| (n.to_string(), Then::Apply(Action::ChooseToss { face: n }))).collect())
            } else {
                let faces = [true, false].into_iter().map(|heads| {
                    (crate::fx::coin_face(heads).to_string(), Then::Apply(Action::ChooseToss { face: u8::from(heads) }))
                });
                ("choose the coin toss", faces.collect())
            };
            let prompt = WindowPrompt::new(format!("{}: {what}.", self.card_name(card)), Vec::new(), options);
            let prompt = if die { prompt } else { prompt.shown(Look::Coin, vec![Face::Text, Face::Text]) };
            return Some(prompt.by(card, "Divine Gambler"));
        }
        // Let's Go Gambling: toss or roll again, or keep the result.
        if let PromptKind::Retry { card } = self.duel.prompt().kind {
            let what = match self.duel.retry_toss() {
                Some((coins, _, _)) if !coins.is_empty() => format!("tossed {}", crate::fx::coin_faces(coins, ", ")),
                Some((_, dice, _)) if !dice.is_empty() => {
                    let rolls: Vec<String> = dice.iter().map(|d| d.to_string()).collect();
                    format!("rolled {}", rolls.join(", "))
                }
                _ => "tossed".to_string(),
            };
            return Some(WindowPrompt::new(
                format!("{}: you {what}.", self.card_name(card)),
                Vec::new(),
                vec![
                    ("Toss again (Let's Go Gambling)".to_string(), Then::Apply(Action::Retry { again: true })),
                    ("Keep".to_string(), Then::Apply(Action::Retry { again: false })),
                ],
            ));
        }
        // An extra Normal Summon or Set (Ultimate Offering, as its link
        // resolves), which may be declined: the only Idle prompt that can be
        // passed.
        if self.duel.prompt().kind == PromptKind::Idle && self.duel.legal_actions().contains(&Action::Pass) {
            let mut hand: Vec<CardRef> = Vec::new();
            for a in self.duel.legal_actions() {
                if matches!(a, Action::NormalSummon { .. } | Action::SummonDefense { .. } | Action::SetMonster { .. })
                    && let Some(r) = action_subject(&a)
                    && !hand.contains(&r)
                {
                    hand.push(r);
                }
            }
            let mut options = Vec::new();
            for r in hand {
                let name = self.duel.card_at(r).map(|id| self.card_name(id)).unwrap_or_default();
                for item in self.commands_for(r) {
                    if matches!(item.label.as_str(), "Summon" | "Set") {
                        options.push((format!("{} {name}", item.label), item.then));
                    }
                }
            }
            options.push(("Don't summon".into(), Then::Apply(Action::Pass)));
            // Drawn as a banner: the summons are made in the hand, as in the
            // Main Phase; only "Don't summon" is a button.
            let faces = options.iter().map(|_| Face::Card(None)).take(options.len() - 1).chain([Face::Text]).collect();
            let mut w = WindowPrompt::new("Normal Summon or Set 1 monster".into(), Vec::new(), options).shown(Look::Banner, faces);
            w.what = "Extra summon";
            w.focus = w.options.len() - 1;
            return Some(w);
        }
        // An effect of the human's they may use or not ("you can"): Yes
        // outlines its card to pick.
        if let PromptKind::ChooseTargets { source } = self.duel.prompt().kind {
            let legal = self.duel.legal_actions();
            if !legal.contains(&Action::Pass) {
                return None;
            }
            let acts: Vec<Action> = legal.into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
            let mut w = self.activate_or(ACTIVATE_Q.into(), Vec::new(), acts, Action::Pass);
            if w.source.is_none()
                && let Some(id) = self.duel.choosing_card().map(|(id, _)| id).or_else(|| self.duel.card_at(source))
            {
                w = w.by(id, "Effect");
            }
            return Some(w);
        }
        // The human's own Draw, Standby or End Phase with something to
        // activate: ask, then go on (No) to the next phase.
        if self.duel.prompt().kind == PromptKind::Idle
            && matches!(self.duel.phase, Phase::Draw | Phase::Standby | Phase::End)
        {
            let legal = self.duel.legal_actions();
            let acts: Vec<Action> = legal.iter().filter(|a| matches!(a, Action::Activate { .. })).cloned().collect();
            let on = if self.duel.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
            if !acts.is_empty() && legal.contains(&on) {
                let title = format!("{} Phase. {ACTIVATE_Q}", self.duel.phase.label());
                return Some(self.activate_or(title, Vec::new(), acts, on));
            }
        }
        // A declaration (Duel.AnnounceRace, AnnounceAttribute, AnnounceCard,
        // SelectOption).
        if let PromptKind::Declare { card, .. } = self.duel.prompt().kind {
            use duel_core::effects::DeclareKind;
            let d = &self.duel;
            let what = match d.declaring_kind() {
                Some(DeclareKind::Race) => "declare a Type",
                Some(DeclareKind::Attribute | DeclareKind::AnyAttribute) => "declare an Attribute",
                Some(DeclareKind::CardName) => "declare a card name",
                Some(DeclareKind::EmptyZone) => "choose an unused Monster Zone",
                Some(DeclareKind::Number { .. }) => "declare a number",
                Some(DeclareKind::LpMultiple { .. }) => "declare an amount of LP",
                _ => "choose one",
            };
            let kind = d.declaring_kind();
            let mut opts = d.declare_options();
            // Card names: those seen in this duel first.
            let mut seen_n = 0;
            if matches!(kind, Some(DeclareKind::CardName)) {
                let seen = self.seen_cards();
                opts.sort_by_key(|(v, _)| !seen.contains(v));
                seen_n = opts.iter().take_while(|(v, _)| seen.contains(v)).count();
            }
            let (look, faces): (Look, Vec<Face>) = match kind {
                Some(DeclareKind::Race) => {
                    (Look::Icons, opts.iter().map(|(_, l)| Face::Icon(crate::widgets::card_icons::type_icon(l))).collect())
                }
                Some(DeclareKind::Attribute | DeclareKind::AnyAttribute) => {
                    (Look::Icons, opts.iter().map(|(_, l)| Face::Icon(format!("attributes/att_{}.png", l.to_lowercase()))).collect())
                }
                Some(DeclareKind::CardName) => (Look::CardRows, opts.iter().map(|(v, _)| Face::Card(Some(*v))).collect()),
                Some(DeclareKind::Number { .. } | DeclareKind::LpMultiple { .. }) => {
                    (Look::Numbers, opts.iter().map(|(v, _)| Face::Number(*v)).collect())
                }
                Some(DeclareKind::Option { .. }) => (Look::Rows, vec![Face::Text; opts.len()]),
                _ => (Look::Buttons, vec![Face::Text; opts.len()]),
            };
            let mut w = WindowPrompt::new(
                format!("{}: {what}.", self.card_name(card)),
                Vec::new(),
                opts.into_iter().map(|(value, label)| (label, Then::Apply(Action::Declare { value }))).collect(),
            )
            .shown(look, faces)
            .by(card, if look == Look::Rows { "Effect" } else { "Declare" });
            w.seen = seen_n;
            return Some(w);
        }
        // A card to pick while an effect resolves (Duel.SelectMatchingCard).
        if let PromptKind::Pick { card } = self.duel.prompt().kind {
            // From the human's hand alone: picked in the hand (a selection);
            // from piles they can see: the pick grid (copies stacked, places
            // tagged, tabs).
            if self.hand_pick_options().is_some() || self.field_pick_options().is_some() || self.pick_grid().is_some() {
                return None;
            }
            let d = &self.duel;
            let what = d.pick_prompt().map(|(p, _)| p.to_string()).filter(|p| !p.is_empty());
            let mut faces = Vec::new();
            let options: Vec<(String, Then)> = d
                .pick_options()
                .into_iter()
                .map(|r| {
                    // A card in the opponent's hidden hand is picked blind
                    // (The Inexperienced Spy).
                    if r.loc == Location::Hand && self.visible_card(r).is_none() {
                        faces.push(Face::Card(None));
                        return (format!("Card {} (opponent's hand)", r.idx + 1), Then::Apply(Action::Pick { card: r }));
                    }
                    faces.push(Face::Card(d.card_at(r)));
                    let name = d.card_at(r).map(|id| self.card_name(id)).unwrap_or_default();
                    let place = match r.loc {
                        Location::Hand => " (hand)".to_string(),
                        Location::Deck => " (Deck)".to_string(),
                        Location::Grave => " (Graveyard)".to_string(),
                        Location::Monster => format!(" (Monster Zone {})", r.idx + 1),
                        _ => String::new(),
                    };
                    (format!("{name}{place}"), Then::Apply(Action::Pick { card: r }))
                })
                .chain(
                    // "Any number of": the player may stop (Giant Germ,
                    // Cyber Jar's face-down monsters).
                    d.legal_actions().contains(&Action::Pass).then(|| ("Done".to_string(), Then::Apply(Action::Pass))),
                )
                .collect();
            faces.resize(options.len(), Face::Text);
            let wp = WindowPrompt::new(what.unwrap_or_else(|| format!("{}: choose a card.", self.card_name(card))), Vec::new(), options)
                .shown(Look::Cards, faces);
            // The hand size limit: no card asks (none to show as "#0").
            return Some(if d.hand_limit_discard().is_some() {
                WindowPrompt { what: "Hand size limit", ..wp }
            } else {
                wp.by(card, "Choose")
            });
        }
        // Patrician of Darkness: the player chooses which of their monsters
        // the opponent's monster attacks.
        if let PromptKind::AttackTarget { attacker } = self.duel.prompt().kind {
            let d = &self.duel;
            let me = d.prompt().player;
            let a = CardRef::monster(opponent(me), attacker);
            let name = d.card_at(a).map(|id| self.card_name(id)).unwrap_or_default();
            let mut faces = Vec::new();
            let options: Vec<(String, Then)> = d
                .legal_actions()
                .into_iter()
                .filter_map(|act| match act {
                    Action::Attack { target: AttackTarget::Monster(z), .. } => {
                        let id = d.card_at(CardRef::monster(me, z));
                        faces.push(Face::Card(id));
                        let shown = id.map(|id| self.card_name(id)).unwrap_or_default();
                        Some((format!("{shown} (zone {})", z + 1), Then::Apply(act)))
                    }
                    _ => None,
                })
                .collect();
            let mut w = WindowPrompt::new(format!("Patrician of Darkness: choose the monster {name} attacks."), Vec::new(), options)
                .shown(Look::Cards, faces);
            if let Some(id) = d.card_at(a) {
                w.source = Some(id);
                w.what = "Attacking";
                w.title = format!("Choose the monster {name} attacks");
            }
            return Some(w);
        }
        // A replay: the opponent's monsters changed during the attack.
        if let PromptKind::Replay { attacker } = self.duel.prompt().kind {
            let d = &self.duel;
            let me = d.prompt().player;
            let a = CardRef::monster(me, attacker);
            let name = d.card_at(a).map(|id| self.card_name(id)).unwrap_or_default();
            let mut options: Vec<(String, Then)> = d
                .legal_actions()
                .into_iter()
                .filter_map(|act| match act {
                    Action::Attack { target: AttackTarget::Direct, .. } => Some(("Attack directly".to_string(), Then::Apply(act))),
                    Action::Attack { target: AttackTarget::Monster(z), .. } => {
                        let r = CardRef::monster(opponent(me), z);
                        let up = d.field_card(r).is_some_and(|f| f.position.is_face_up());
                        let shown = match d.card_at(r) {
                            Some(id) if up => self.card_name(id),
                            _ => format!("the set monster in zone {}", z + 1),
                        };
                        Some((format!("Attack {shown}"), Then::Apply(act)))
                    }
                    _ => None,
                })
                .collect();
            options.push(("Don't attack".into(), Then::Apply(Action::Pass)));
            return Some(WindowPrompt::new(
                format!("The monsters changed: attack again with {name}?"),
                Vec::new(),
                options,
            ));
        }
        let PromptKind::Window { cause } = self.duel.prompt().kind else { return None };
        let d = &self.duel;
        let who = |p: PlayerId| if p == HUMAN { "You".to_string() } else { self.opponent_name.clone() };
        let shown = |r: CardRef| {
            let up = d.field_card(r).is_none_or(|f| f.position.is_face_up());
            match d.card_at(r) {
                Some(id) if up || r.player == HUMAN => self.card_name(id),
                _ => "a set card".into(),
            }
        };
        let title = match cause {
            WindowCause::Summoning(r) => format!("{} is summoning {}.", who(r.player), shown(r)),
            WindowCause::Summon(r) => format!("{} summoned {}.", who(r.player), shown(r)),
            WindowCause::Attack { attacker, target } => match target {
                AttackTarget::Direct => format!("{} attacks directly.", shown(attacker)),
                AttackTarget::Monster(z) => {
                    format!("{} attacks {}.", shown(attacker), shown(CardRef::monster(opponent(attacker.player), z)))
                }
            },
            WindowCause::DamageCalc { attacker, target } => match target {
                AttackTarget::Direct => format!("Damage calculation: {} attacks directly.", shown(attacker)),
                AttackTarget::Monster(z) => format!(
                    "Damage calculation: {} attacks {}.",
                    shown(attacker),
                    shown(CardRef::monster(opponent(attacker.player), z))
                ),
            },
            WindowCause::Phase(p) => format!("{} entered the {} Phase.", who(d.turn_player), p.label()),
            WindowCause::Chain => match d.chain().last() {
                Some(l) => format!("{} activated {}.", who(l.player), self.card_name(l.card)),
                None => "Respond?".into(),
            },
            WindowCause::Event(h) => {
                use duel_core::effects::EventKind;
                let w = who(h.player);
                let (has, is) = if h.player == HUMAN { ("have", "Your") } else { ("has", "Their") };
                match h.kind {
                    EventKind::Damage | EventKind::EffectDamage => format!("{w} took damage."),
                    EventKind::BattleDamage => format!("{w} took battle damage."),
                    EventKind::Draw | EventKind::DrawOutside | EventKind::NormalDraw => format!("{w} drew."),
                    EventKind::Discard => format!("{w} discarded."),
                    EventKind::SentToGrave => format!("{is} card went to the Graveyard."),
                    EventKind::MonsterToGrave
                    | EventKind::MonsterSentToGrave
                    | EventKind::MonsterCardToGrave
                    | EventKind::FieldToGrave => {
                        format!("{is} monster went to the Graveyard.")
                    }
                    EventKind::DiscardedByOpponent => format!("{w} discarded."),
                    EventKind::MonsterDestroyed => format!("{is} monster was destroyed."),
                    EventKind::DestroyedByBattle => format!("{is} monster was destroyed by battle."),
                    EventKind::SpellDestroyed => format!("{is} Spell was destroyed."),
                    EventKind::TrapDestroyed => format!("{is} Trap was destroyed."),
                    EventKind::Equipped => "A monster was equipped.".into(),
                    EventKind::MonsterSet => format!("{w} {has} Set a monster."),
                    EventKind::ReturnedToHand | EventKind::MonsterToHand => {
                        format!("{is} monster returned to the hand.")
                    }
                    EventKind::SpellActivated => format!("{w} activated a Spell."),
                    EventKind::EquipLeft => format!("{is} Equip Card left the field."),
                    EventKind::MonsterLeftField => format!("{is} monster left the field."),
                    EventKind::EquipLostMonster => format!("{is} Equip Spell lost its monster."),
                    EventKind::DestroyedByEffect | EventKind::MonsterDestroyedFaceUp => {
                        format!("{is} monster was destroyed.")
                    }
                    EventKind::FusionMonsterLeft => format!("{is} Fusion Monster left the field."),
                    EventKind::Banished => format!("{is} card was banished."),
                    EventKind::DrewCard => format!("{w} drew."),
                    EventKind::ToDefense => format!("{is} monster was changed to Defense Position."),
                    EventKind::DirectBattleDamage => format!("{is} monster attacked directly."),
                    EventKind::LpGained => format!("{w} gained LP."),
                    EventKind::LpPaid => format!("{w} paid LP."),
                    EventKind::TokenDestroyed => format!("{is} Token was destroyed."),
                    EventKind::MonsterToGraveByOpponent => format!("{is} monster went to the Graveyard."),
                    EventKind::MonsterFlipped => format!("{is} monster was flipped face-up."),
                    EventKind::RitualSummoned => format!("{w} Ritual Summoned."),
                }
            }
        };
        let chain: Vec<ChainLink> = d.chain().iter().map(|l| ChainLink { card: l.card, player: l.player }).collect();
        let legal = d.legal_actions();
        let acts: Vec<Action> = legal.into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
        if acts.is_empty() {
            // Stopping at every window (A held): nothing to do here.
            return Some(WindowPrompt::new(title, chain, vec![("OK".into(), Then::Apply(Action::Pass))]));
        }
        Some(self.activate_or(format!("{title} {ACTIVATE_Q}"), chain, acts, Action::Pass))
    }

    /// Hold A / B: stop at every window, or pass them all; None: as usual.
    pub fn set_chain_mode(&mut self, mode: Option<ChainMode>) {
        if self.chain_mode != mode {
            self.chain_mode = mode;
            self.duel.set_full_chain(HUMAN, mode == Some(ChainMode::Full));
            self.version += 1;
        }
    }
}

#[cfg(test)]
mod head_tests {
    use super::*;

    #[test]
    fn the_cards_name_comes_off_and_an_aside_is_a_hint() {
        let h = split_head("Last Will", "Last Will: special Summon a monster? (Done: wait for a later one.)");
        assert_eq!(h.question, "Special Summon a monster?");
        assert_eq!(h.hint.as_deref(), Some("Done: wait for a later one."));
        let h = split_head("", "Choose a target.");
        assert_eq!(h, Head { question: "Choose a target".into(), hint: None });
    }

    #[test]
    fn this_cards_atk_is_the_figure() {
        let t = fill_figures("Choose a face-up monster with DEF less than or equal to this card's ATK to destroy", Some(1200), Some(1600));
        assert_eq!(t, "Choose a face-up monster with DEF less than or equal to 1,200 ATK to destroy");
    }
}
