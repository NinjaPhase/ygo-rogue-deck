//! Response windows: the question the duel asks between steps (activate
//! something? which?), and the chain modes that answer it for you.

use duel_core::*;
use duel_core::engine::{DeclareKind, Happening, WindowCause, opponent};

use crate::scene::HUMAN;
use super::{Battle, SelKind, Selection, Then};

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
// The coin, declaration and banner looks wait for YGOScript to have coin
// tosses and declarations again (their cards had JSON effects).
#[allow(dead_code)]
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
#[allow(dead_code)]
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
    /// "Activate the effect of a card?" (`title` ends with it).
    fn activate_or(&self, title: String, chain: Vec<ChainLink>, acts: Vec<Action>, no: Action) -> WindowPrompt {
        // One sigil's effect (it isn't on the field to click), or whether a
        // Spirit monster returns: Yes is enough to say which card.
        let mut sources = acts.iter().filter_map(super::action_subject);
        let first = sources.next().filter(|r| r.loc == Location::Sigil || self.duel.choosing_to_stay());
        if let Some(source) = first.filter(|r| sources.all(|s| s == *r))
            && let Some(yes) = super::activation(source, acts.clone(), self.always_select(source), self.duel.window_card())
        {
            return WindowPrompt { stacked: true, ..WindowPrompt::new(title, chain, vec![("Yes".into(), yes), ("No".into(), Then::Apply(no))]) };
        }
        WindowPrompt::activate_or(title, chain, acts, no)
    }

    /// The activations worth asking the human about in their own Draw,
    /// Standby or End Phase (Smart Activation: not Mystical Space Typhoon
    /// with only their own cards to target, unless FULL CHAIN is held).
    /// NO CHAIN: none, the phases go on by themselves.
    pub(crate) fn phase_acts(&self, legal: &[Action]) -> Vec<Action> {
        if self.chain_mode == Some(ChainMode::Skip) {
            return Vec::new();
        }
        legal.iter().filter(|a| matches!(a, Action::Activate { .. }) && self.duel.smart_worth(HUMAN, a)).cloned().collect()
    }

    /// The response window offered to the human, if one is open.
    pub fn window_prompt(&self) -> Option<WindowPrompt> {
        if !self.human_to_act() || self.selection.is_some() {
            return None;
        }
        // A script's `choose_player()` (Mooyan Curry): which player.
        if let PromptKind::ChoosePlayer { card } = self.duel.prompt().kind {
            let options = [("You", false), ("Your opponent", true)]
                .into_iter()
                .map(|(label, opponent)| (label.to_string(), Then::Apply(Action::ChoosePlayer { opponent })))
                .collect();
            return Some(WindowPrompt::new("Choose 1 player".to_string(), Vec::new(), options).by(card, "Effect"));
        }
        // A script's `call_coin()` (Time Wizard): Heads or Tails.
        if let PromptKind::CallCoin { card } = self.duel.prompt().kind {
            let options = [("Heads", true), ("Tails", false)]
                .into_iter()
                .map(|(label, heads)| (label.to_string(), Then::Apply(Action::CallCoin { heads })))
                .collect();
            return Some(
                WindowPrompt::new("Call it: Heads or Tails?".to_string(), Vec::new(), options)
                    .shown(Look::Coin, vec![Face::Text, Face::Text])
                    .by(card, "Coin toss"),
            );
        }
        // A script's `declare(...)`: a Type or an Attribute (icons), or one
        // of its options (DNA Surgery, 7 Completed).
        // (A card name is declared in the card search instead.)
        if let PromptKind::Declare { card } = self.duel.prompt().kind
            && let Some((kind, labels)) = self.duel.declare_options()
            && kind != DeclareKind::Name
        {
            let title = match kind {
                DeclareKind::Race => "Declare 1 Type",
                DeclareKind::Attribute => "Declare 1 Attribute",
                DeclareKind::Option => "Choose 1",
                DeclareKind::Order => "Which card's effect goes on the chain next?",
                DeclareKind::Zone => "Choose 1 Main Monster Zone",
                DeclareKind::Name => "Declare 1 card name",
            };
            let options = labels
                .iter()
                .enumerate()
                .map(|(i, l)| (declare_label(kind, l), Then::Apply(Action::Declare { index: i as u8 })))
                .collect();
            let w = WindowPrompt::new(title.to_string(), Vec::new(), options).by(card, "Declare");
            return Some(match kind {
                DeclareKind::Option | DeclareKind::Zone | DeclareKind::Order => w,
                _ => {
                    let faces = labels.iter().map(|l| Face::Icon(declare_icon(kind, l))).collect();
                    w.shown(Look::Icons, faces)
                }
            });
        }
        // A script's `ask(...)`: yes or no.
        if let PromptKind::Ask { card } = self.duel.prompt().kind {
            let options = [("Yes", true), ("No", false)]
                .into_iter()
                .map(|(label, yes)| (label.to_string(), Then::Apply(Action::Answer { yes })))
                .collect();
            let q = self.duel.ask_text().unwrap_or("Yes or no?").to_string();
            return Some(WindowPrompt::new(q, Vec::new(), options).by(card, "Effect"));
        }
        // A monster Special Summoned by a script (Monster Reborn): in which
        // position.
        if let PromptKind::ChoosePosition { card, monster } = self.duel.prompt().kind {
            // Spear Cretin, Cyber Jar: face-up Attack or face-down Defense.
            let defense = if self.duel.choosing_set() { "Face-down Defense Position" } else { "Defense Position" };
            // Shield Breaker leaves only Attack Position.
            let legal = self.legal();
            let options = [("Attack Position", false), (defense, true)]
                .into_iter()
                .filter(|&(_, defense)| legal.contains(&Action::ChoosePosition { defense }))
                .map(|(label, defense)| (label.to_string(), Then::Apply(Action::ChoosePosition { defense })))
                .collect();
            return Some(
                WindowPrompt::new(format!("Special Summon {} in which position?", self.card_name(monster)), Vec::new(), options)
                    .by(card, "Special Summon"),
            );
        }
        // An effect of the human's they may use or not ("you can"): Yes
        // outlines its card to pick.
        if let PromptKind::ChooseTargets { source } = self.duel.prompt().kind {
            let legal = self.legal();
            if !legal.contains(&Action::Pass) {
                return None;
            }
            let acts: Vec<Action> = legal.into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
            // A sigil says what it does: its own question.
            let own = self.duel.choosing_prompt().filter(|_| source.loc == Location::Sigil);
            let q = if self.duel.choosing_to_stay() { "Return this card to the hand?" } else { own.unwrap_or(ACTIVATE_Q) };
            let mut w = self.activate_or(q.into(), Vec::new(), acts, Action::Pass);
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
            let legal = self.legal();
            let acts = self.phase_acts(&legal);
            let on = if self.duel.phase == Phase::End { Action::EndTurn } else { Action::NextPhase };
            if !acts.is_empty() && legal.contains(&on) {
                let title = format!("{} Phase. {ACTIVATE_Q}", self.duel.phase.label());
                return Some(self.activate_or(title, Vec::new(), acts, on));
            }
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
                    self.legal().contains(&Action::Pass).then(|| ("Done".to_string(), Then::Apply(Action::Pass))),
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
        // A replay: the opponent's monsters changed during the attack.
        if let PromptKind::Replay { attacker } = self.duel.prompt().kind {
            let d = &self.duel;
            let me = d.prompt().player;
            let a = CardRef::monster(me, attacker);
            let name = d.card_at(a).map(|id| self.card_name(id)).unwrap_or_default();
            let mut options: Vec<(String, Then)> = self
                .legal()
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
            WindowCause::Summon(r) => format!("{} summoned {}.", who(r.player), shown(r)),
            // Before it succeeds: only a Counter Trap that negates a summon.
            WindowCause::WouldSummon(r) => format!("{} {} summoning {}.", who(r.player), if r.player == HUMAN { "are" } else { "is" }, shown(r)),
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
            // What just happened (the latest): Numinous Healer's damage,
            // Michizure's monster.
            WindowCause::Happened { from, to } => match d.happenings(from, to).last() {
                Some(Happening::Damage { player, .. }) => format!("{} took damage.", who(*player)),
                Some(Happening::ToGrave { card, destroyed_by: Some(_), .. }) => format!("{} was destroyed.", self.card_name(*card)),
                Some(Happening::ToGrave { card, .. }) => format!("{} was sent to the GY.", self.card_name(*card)),
                Some(Happening::Set { at, .. }) => format!("{} Set a monster.", who(at.player)),
                Some(Happening::Equipped { at, .. }) => format!("{} was equipped.", shown(*at)),
                Some(Happening::Drew { player, .. }) => format!("{} drew.", who(*player)),
                Some(Happening::NormalDraw { at, .. }) => format!("{} drew.", who(at.player)),
                Some(Happening::HandDiscard { player }) => format!("{} discarded.", who(*player)),
                Some(Happening::BattleDestroyed { card, .. }) => format!("{} was destroyed by battle.", self.card_name(*card)),
                Some(Happening::MonsterDestroyed { card, .. }) => format!("{} was destroyed.", self.card_name(*card)),
                Some(Happening::ToDefense { card, .. }) => format!("{} was changed to Defense Position.", self.card_name(*card)),
                Some(Happening::Returned { player, .. }) => format!("{} monster went back to the hand.", if *player == HUMAN { "Your" } else { "Their" }),
                Some(Happening::CounterNegated { player }) => format!("{} Counter Trap negated an activation.", if *player == HUMAN { "Your" } else { "Their" }),
                None => "Respond?".into(),
            },
        };
        let chain: Vec<ChainLink> = d.chain().iter().map(|l| ChainLink { card: l.card, player: l.player }).collect();
        let legal = self.legal();
        let acts: Vec<Action> = legal.into_iter().filter(|a| matches!(a, Action::Activate { .. })).collect();
        if acts.is_empty() {
            // Stopping at every window (A held): nothing to do here.
            return Some(WindowPrompt::new(title, chain, vec![("OK".into(), Then::Apply(Action::Pass))]));
        }
        // You know what you just did yourself: only the question.
        let own = match cause {
            WindowCause::Summon(r) | WindowCause::WouldSummon(r) => r.player == HUMAN,
            WindowCause::Attack { attacker, .. } => attacker.player == HUMAN,
            WindowCause::Chain => d.chain().last().is_some_and(|l| l.player == HUMAN),
            _ => false,
        };
        let title = if own { ACTIVATE_Q.to_string() } else { format!("{title} {ACTIVATE_Q}") };
        Some(self.activate_or(title, chain, acts, Action::Pass))
    }

    /// Hold A / B: stop at every window, or pass them all; None: as usual.
    pub fn set_chain_mode(&mut self, mode: Option<ChainMode>) {
        if self.chain_mode != mode {
            self.chain_mode = mode;
            self.duel.set_full_chain(HUMAN, mode == Some(ChainMode::Full));
            // FULL CHAIN changes what Smart Activation offers.
            self.forget_legal();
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

/// A declared Type's or Attribute's name as shown ("Beast-Warrior",
/// "Winged Beast", "DARK"); an option as written.
fn declare_label(kind: DeclareKind, l: &str) -> String {
    match kind {
        DeclareKind::Attribute => l.to_uppercase(),
        DeclareKind::Race if l == "winged" => "Winged Beast".into(),
        DeclareKind::Race => l
            .split_inclusive([' ', '-'])
            .map(|w| {
                let mut c = w.chars();
                c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
            })
            .collect(),
        DeclareKind::Option | DeclareKind::Zone | DeclareKind::Order | DeclareKind::Name => l.to_string(),
    }
}

/// The icon for a declared Type or Attribute, under `assets/img/icons/ygo`.
fn declare_icon(kind: DeclareKind, l: &str) -> String {
    match kind {
        DeclareKind::Attribute => format!("attributes/att_{l}.png"),
        _ => {
            let name = if l == "winged" { "winged_beast".to_string() } else { l.replace([' ', '-'], "_") };
            format!("monster_types/type_{name}.png")
        }
    }
}
