//! The parsed form of a `.ygo` file.

#[derive(Debug, Clone, PartialEq)]
pub struct Pos {
    pub line: u32,
    pub col: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CardDef {
    pub ident: String,
    pub pos: Pos,
    /// `lists: { armed_dragon_lv5: special_summon };`
    pub lists: Vec<(String, String, Pos)>,
    /// `materials: [flame_manipulator, masaki_the_legendary_swordsman];`
    pub materials: Vec<(String, Pos)>,
    /// `summon_condition: special_only(by = elegant_egotist);`, or
    /// `special_only;` (only by its own `summon { ... }`).
    pub summon_condition: Option<Expr>,
    pub effects: Vec<EffectDef>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EffectDef {
    pub line: u32,
    pub label: Option<String>,
    pub condition: Vec<Expr>,
    pub optional: bool,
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
