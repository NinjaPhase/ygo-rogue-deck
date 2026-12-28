//! The parsed form of a `.ygo` file.

#[derive(Debug, Clone, PartialEq)]
pub struct Pos {
    pub line: u32,
    pub col: u32,
}

/// What a block scripts: `card`, `relic` (Rogue Mode's), `sigil` (Spirit
/// Mode's) or `curse`. A relic is a [`BlockKind::Sigil`] too.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BlockKind {
    #[default]
    Card,
    Sigil,
    Curse,
}

/// A `card`, `relic`, `sigil` or `curse` block. All but a card have effects
/// only, and are named by their id in `assets/data/rogue` or `spirit`.
#[derive(Debug, Clone, PartialEq)]
pub struct CardDef {
    pub kind: BlockKind,
    /// A curse's `amplified { effect { ... } }`: its effects from Challenge
    /// level 2, in place of the others.
    pub amplified: Option<Vec<EffectDef>>,
    /// A sigil's `opponents { effect { ... } }`: its effects as the one an
    /// opponent has from Challenge level 5, where they differ.
    pub opponents: Option<Vec<EffectDef>>,
    pub ident: String,
    pub pos: Pos,
    /// `lists: { armed_dragon_lv5: special_summon };`
    pub lists: Vec<(String, String, Pos)>,
    /// `materials: [flame_manipulator, masaki_the_legendary_swordsman];`
    pub materials: Vec<(String, Pos)>,
    /// `substitute: fusion_material;`: it can stand in for any 1 Fusion
    /// Material of a Fusion Summon (Mystical Sheep #1).
    pub substitute: bool,
    /// `summon_condition: special_only(by = elegant_egotist);`, or
    /// `special_only;` (only by its own `summon { ... }`), or another
    /// condition (`not_from_graveyard`); the field may be repeated.
    pub summon_condition: Vec<Expr>,
    pub effects: Vec<EffectDef>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EffectDef {
    pub line: u32,
    pub label: Option<String>,
    pub condition: Vec<Expr>,
    pub optional: bool,
    /// `smart: opponent;` (Mystical Space Typhoon).
    pub smart_opponent: bool,
    /// `cannot_be_negated: true;` (Spiritualism).
    pub unnegatable: bool,
    /// `either_player: true;` (Fusion Gate).
    pub either_player: bool,
    /// `both_players: true;` (Royal Oppression).
    pub both_players: bool,
    /// `maintenance: true;` (Spirit's Invitation).
    pub maintenance: bool,
    /// `damage_step: true;` (Gravekeeper's Watcher).
    pub damage_step: bool,
    /// `to_opponent: true;` on a `summon { ... }` (Lava Golem).
    pub to_opponent: bool,
    /// `ignores_graveyard_lock: true;` (Rite of Spirit).
    pub ignores_graveyard_lock: bool,
    /// `needs_zone: false;` (Relieve Monster).
    pub no_zone_needed: bool,
    pub prompt: Option<String>,
    pub speed: Option<(String, Pos)>,
    pub cost: Vec<Expr>,
    pub resolve: Vec<Expr>,
    /// `lasts: end_phases(3, $opp);`
    pub lasts: Option<Expr>,
    /// `continuous: [ cannot_attack($opp) ];`
    pub continuous: Vec<Expr>,
    /// `from: hand;`: where it is activated, if not the field.
    pub from: Option<(String, Pos)>,
    /// `limit: once_while_face_up;`
    pub limit: Option<(String, Pos)>,
    /// A `summon { ... }` block: the card's summon procedure, not an
    /// effect (Larvae Moth).
    pub procedure: bool,
    /// `label: same;`: the label of the effect before it in the card (one
    /// text the engine needs two effects for: Solemn Judgment).
    pub label_same: bool,
    /// `effect floater(EARTH) { ... }`: the template it starts from, with
    /// its arguments; the fields written here replace the template's.
    pub template: Option<(String, Vec<Expr>, Pos)>,
    /// The fields written in the block, in order (`label`, `cost`, ...).
    pub written: Vec<String>,
}

/// `proc equip_only(filter, atk, def) [ ... ];`: steps shared by several
/// cards. A call to it, as a step, is replaced by its steps with the
/// arguments put in for the parameters, before the card is compiled.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Expr>,
    pub pos: Pos,
}

/// `template floater(attr) effect { ... }`: a whole effect (or `summon`
/// block) shared by several cards; a card's `effect floater(EARTH) { label:
/// ...; }` starts from it. A template has no label: the text is the card's.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: EffectDef,
    pub pos: Pos,
}

/// One `.ygo` file: its cards, sigils and curses, procs and templates (procs and templates are
/// shared by every file).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parsed {
    pub cards: Vec<CardDef>,
    /// Its `sigil` and `curse` blocks.
    pub sigils: Vec<CardDef>,
    pub procs: Vec<ProcDef>,
    pub templates: Vec<TemplateDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    And,
    Or,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    /// `*`, `/`: numbers (integer division, rounding down).
    Mul,
    Div,
    /// `+`, `-`: numbers.
    Add,
    Sub,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Int(i64),
    Str(String),
    /// A plain name: `this`, `face_up`, `WARRIOR`, `toon_world`.
    Ident(String),
    /// `$user`, `$opp`, `$target`, `$out`, `$event`.
    Var(String),
    /// `a.b`, `$out.1` (the field as written).
    Field(Box<Expr>, String),
    Call(String, Vec<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    /// `[ a, b ]`: steps, as `if`'s branches take them.
    List(Vec<Expr>),
    /// A named argument of a call: `select = true`.
    Named(String, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub pos: Pos,
}
