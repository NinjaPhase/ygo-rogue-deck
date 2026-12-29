//! `.ygo` source → [`CardDef`]s. Blocks of `field: value;` (option B).

use super::Error;
use super::ast::*;
use super::lexer::{Tok, Token, lex};

/// A file's cards (its procs and templates left out: [`parse_file`]).
pub fn parse(file: &str, src: &str) -> Result<Vec<CardDef>, Error> {
    parse_file(file, src).map(|p| p.cards)
}

/// A file's cards, `proc`s and `template`s.
pub fn parse_file(file: &str, src: &str) -> Result<Parsed, Error> {
    let toks = lex(file, src)?;
    let mut p = Parser { file, toks, i: 0 };
    let mut out = Parsed::default();
    while p.peek() != &Tok::Eof {
        match p.peek() {
            Tok::Ident(w) if w == "proc" => out.procs.push(p.proc_def()?),
            Tok::Ident(w) if w == "template" => out.templates.push(p.template_def()?),
            Tok::Ident(w) if w == "relic" || w == "sigil" || w == "curse" => out.sigils.push(p.sigil()?),
            _ => out.cards.push(p.card()?),
        }
    }
    Ok(out)
}

struct Parser<'a> {
    file: &'a str,
    toks: Vec<Token>,
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> &Tok {
        &self.toks[self.i].tok
    }

    fn pos(&self) -> Pos {
        Pos { line: self.toks[self.i].line, col: self.toks[self.i].col }
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, Error> {
        let t = &self.toks[self.i];
        Err(Error { file: self.file.to_string(), line: t.line, col: t.col, msg: msg.into() })
    }

    fn next(&mut self) -> Tok {
        let t = self.toks[self.i].tok.clone();
        if t != Tok::Eof {
            self.i += 1;
        }
        t
    }

    fn eat(&mut self, t: &Tok) -> bool {
        if self.peek() == t {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, t: Tok, what: &str) -> Result<(), Error> {
        if self.eat(&t) { Ok(()) } else { self.err(format!("expected {what}, found {}", show(self.peek()))) }
    }

    fn ident(&mut self, what: &str) -> Result<String, Error> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.i += 1;
                Ok(s)
            }
            t => self.err(format!("expected {what}, found {}", show(&t))),
        }
    }

    fn string(&mut self) -> Result<String, Error> {
        match self.peek().clone() {
            Tok::Str(s) => {
                self.i += 1;
                Ok(s)
            }
            t => self.err(format!("expected a string, found {}", show(&t))),
        }
    }

    /// `(a, b)`: a proc's or template's parameter names (none: no
    /// brackets).
    fn params(&mut self) -> Result<Vec<String>, Error> {
        let mut out = Vec::new();
        if self.eat(&Tok::LParen) {
            while !self.eat(&Tok::RParen) {
                out.push(self.ident("a parameter name")?);
                if !self.eat(&Tok::Comma) {
                    self.expect(Tok::RParen, "`,` or `)`")?;
                    break;
                }
            }
        }
        Ok(out)
    }

    /// `proc name(a, b) [ steps ];`
    fn proc_def(&mut self) -> Result<ProcDef, Error> {
        let pos = self.pos();
        self.i += 1;
        let name = self.ident("the proc's name")?;
        let params = self.params()?;
        let body = self.list()?;
        self.expect(Tok::Semi, "`;`")?;
        Ok(ProcDef { name, params, body, pos })
    }

    /// `template name(a) effect { ... }` (or `summon { ... }`).
    fn template_def(&mut self) -> Result<TemplateDef, Error> {
        let pos = self.pos();
        self.i += 1;
        let name = self.ident("the template's name")?;
        let params = self.params()?;
        let kind = self.ident("`effect` or `summon`")?;
        let mut body = match kind.as_str() {
            "effect" | "summon" => self.effect()?,
            _ => {
                self.i -= 1;
                return self.err("expected `effect` or `summon`");
            }
        };
        body.procedure = kind == "summon";
        if body.template.is_some() {
            return Err(Error { file: self.file.into(), line: pos.line, col: pos.col, msg: "a template can't start from another template".into() });
        }
        if body.label.is_some() || body.label_same {
            return Err(Error { file: self.file.into(), line: pos.line, col: pos.col, msg: "a template has no `label:`: the text is the card's, written where it is used".into() });
        }
        Ok(TemplateDef { name, params, body, pos })
    }

    fn card(&mut self) -> Result<CardDef, Error> {
        let pos = self.pos();
        if self.ident("`card`, `relic`, `sigil`, `curse`, `proc` or `template`")? != "card" {
            self.i -= 1;
            return self.err("expected `card`, `relic`, `sigil`, `curse`, `proc` or `template`");
        }
        let ident = self.ident("a card name")?;
        self.expect(Tok::LBrace, "`{`")?;
        let mut card = CardDef { kind: BlockKind::Card, amplified: None, opponents: None, ident, pos, lists: Vec::new(), materials: Vec::new(), substitute: false, summon_condition: Vec::new(), effects: Vec::new() };
        while !self.eat(&Tok::RBrace) {
            let field = self.ident("`lists:`, `materials:`, `substitute:`, `summon_condition:`, `effect` or `summon`")?;
            match field.as_str() {
                "lists" => {
                    self.expect(Tok::Colon, "`:`")?;
                    self.expect(Tok::LBrace, "`{`")?;
                    while !self.eat(&Tok::RBrace) {
                        let at = self.pos();
                        let name = self.ident("a card name")?;
                        self.expect(Tok::Colon, "`:`")?;
                        let kind = self.ident("what the card is listed for")?;
                        card.lists.push((name, kind, at));
                        if !self.eat(&Tok::Comma) {
                            self.expect(Tok::RBrace, "`,` or `}`")?;
                            break;
                        }
                    }
                    self.expect(Tok::Semi, "`;`")?;
                }
                "materials" => {
                    self.expect(Tok::Colon, "`:`")?;
                    self.expect(Tok::LBracket, "`[`")?;
                    while !self.eat(&Tok::RBracket) {
                        let at = self.pos();
                        card.materials.push((self.ident("a card name")?, at));
                        if !self.eat(&Tok::Comma) {
                            self.expect(Tok::RBracket, "`,` or `]`")?;
                            break;
                        }
                    }
                    self.expect(Tok::Semi, "`;`")?;
                }
                "substitute" => {
                    self.expect(Tok::Colon, "`:`")?;
                    if self.ident("`fusion_material`")? != "fusion_material" {
                        self.i -= 1;
                        return self.err("`substitute:` takes `fusion_material`");
                    }
                    card.substitute = true;
                    self.expect(Tok::Semi, "`;`")?;
                }
                "summon_condition" => {
                    self.expect(Tok::Colon, "`:`")?;
                    card.summon_condition.push(self.expr()?);
                    while self.eat(&Tok::Comma) {
                        card.summon_condition.push(self.expr()?);
                    }
                    self.expect(Tok::Semi, "`;`")?;
                }
                "effect" => card.effects.push(self.effect()?),
                // The card's own summon procedure (Larvae Moth).
                "summon" => {
                    let mut e = self.effect()?;
                    e.procedure = true;
                    card.effects.push(e);
                }
                _ => {
                    self.i -= 1;
                    return self.err(format!("unknown card field `{field}`"));
                }
            }
        }
        Ok(card)
    }

    /// `relic warrior_blade { effect { ... } }`, `curse frailty { effect {
    /// ... } amplified { effect { ... } } }`. A `relic` (Rogue Mode's) and a
    /// `sigil` (Spirit Mode's) are the same but for the word.
    fn sigil(&mut self) -> Result<CardDef, Error> {
        let pos = self.pos();
        let (kind, what) = match self.ident("`relic`, `sigil` or `curse`")?.as_str() {
            "curse" => (BlockKind::Curse, "curse"),
            "relic" => (BlockKind::Sigil, "relic"),
            _ => (BlockKind::Sigil, "sigil"),
        };
        let curse = kind == BlockKind::Curse;
        let ident = self.ident(&format!("the {what}'s id"))?;
        let mut out = CardDef { kind, amplified: None, opponents: None, ident, pos, lists: Vec::new(), materials: Vec::new(), substitute: false, summon_condition: Vec::new(), effects: Vec::new() };
        self.expect(Tok::LBrace, "`{`")?;
        while !self.eat(&Tok::RBrace) {
            match self.ident("`effect`")?.as_str() {
                "effect" => out.effects.push(self.effect()?),
                "amplified" if curse && out.amplified.is_none() => {
                    out.amplified = Some(self.version("`amplified` holds the curse's effects from Challenge level 2: `effect { ... }`")?);
                }
                "opponents" if !curse && out.opponents.is_none() => {
                    out.opponents = Some(self.version("`opponents` holds the effects of the relic an opponent has from Challenge level 5: `effect { ... }`")?);
                }
                field => {
                    self.i -= 1;
                    return self.err(match field {
                        "amplified" if curse => "`amplified` is written twice".to_string(),
                        "amplified" => "only a curse has an `amplified` version".to_string(),
                        "opponents" if curse => "only a relic has an `opponents` version".to_string(),
                        "opponents" => "`opponents` is written twice".to_string(),
                        _ => format!("a {what} is not a card: it has only `effect` blocks, not `{field}`"),
                    });
                }
            }
        }
        Ok(out)
    }

    /// The `{ effect { ... } ... }` of an `amplified` or `opponents` block.
    fn version(&mut self, holds: &str) -> Result<Vec<EffectDef>, Error> {
        self.expect(Tok::LBrace, "`{`")?;
        let mut effects = Vec::new();
        while !self.eat(&Tok::RBrace) {
            if self.ident("`effect`")? != "effect" {
                self.i -= 1;
                return self.err(holds);
            }
            effects.push(self.effect()?);
        }
        Ok(effects)
    }

    fn effect(&mut self) -> Result<EffectDef, Error> {
        let mut e = EffectDef { line: self.toks[self.i - 1].line, ..Default::default() };
        // `effect floater(EARTH) { ... }`: from a template.
        if let Tok::Ident(_) = self.peek() {
            let at = self.pos();
            let name = self.ident("a template name")?;
            let mut args = Vec::new();
            if self.eat(&Tok::LParen) {
                while !self.eat(&Tok::RParen) {
                    args.push(self.expr()?);
                    if !self.eat(&Tok::Comma) {
                        self.expect(Tok::RParen, "`,` or `)`")?;
                        break;
                    }
                }
            }
            e.template = Some((name, args, at));
        }
        self.expect(Tok::LBrace, "`{`")?;
        while !self.eat(&Tok::RBrace) {
            let at = self.pos();
            let field = self.ident("an effect field")?;
            self.expect(Tok::Colon, "`:`")?;
            if e.written.contains(&field) {
                return Err(Error { file: self.file.into(), line: at.line, col: at.col, msg: format!("`{field}` is written twice") });
            }
            e.written.push(field.clone());
            match field.as_str() {
                // `label: same;`: the effect before it's.
                "label" if matches!(self.peek(), Tok::Ident(w) if w == "same") => {
                    self.i += 1;
                    e.label_same = true;
                }
                "label" => e.label = Some(self.string()?),
                "prompt" => e.prompt = Some(self.string()?),
                "smart" => {
                    if self.ident("`opponent`")? != "opponent" {
                        self.i -= 1;
                        return self.err("expected `opponent`");
                    }
                    e.smart_opponent = true;
                }
                "optional" => {
                    e.optional = match self.ident("`true` or `false`")?.as_str() {
                        "true" => true,
                        "false" => false,
                        _ => {
                            self.i -= 1;
                            return self.err("expected `true` or `false`");
                        }
                    }
                }
                "speed" => {
                    let p = self.pos();
                    e.speed = Some((self.ident("`quick` or `counter`")?, p));
                }
                "both_players" | "maintenance" => {
                    let v = match self.ident("`true` or `false`")?.as_str() {
                        "true" => true,
                        "false" => false,
                        _ => {
                            self.i -= 1;
                            return self.err("expected `true` or `false`");
                        }
                    };
                    if field == "both_players" {
                        e.both_players = v;
                    } else {
                        e.maintenance = v;
                    }
                }
                "either_player" => {
                    e.either_player = match self.ident("`true` or `false`")?.as_str() {
                        "true" => true,
                        "false" => false,
                        _ => {
                            self.i -= 1;
                            return self.err("expected `true` or `false`");
                        }
                    }
                }
                "damage_step" | "to_opponent" | "ignores_graveyard_lock" | "needs_zone" => {
                    let on = match self.ident("`true` or `false`")?.as_str() {
                        "true" => true,
                        "false" => false,
                        _ => {
                            self.i -= 1;
                            return self.err("expected `true` or `false`");
                        }
                    };
                    match field.as_str() {
                        "damage_step" => e.damage_step = on,
                        "to_opponent" => e.to_opponent = on,
                        "needs_zone" => e.no_zone_needed = !on,
                        _ => e.ignores_graveyard_lock = on,
                    }
                }
                "cannot_be_negated" => {
                    e.unnegatable = match self.ident("`true` or `false`")?.as_str() {
                        "true" => true,
                        "false" => false,
                        _ => {
                            self.i -= 1;
                            return self.err("expected `true` or `false`");
                        }
                    }
                }
                "condition" => e.condition = self.list()?,
                "cost" => e.cost = self.list()?,
                "resolve" => e.resolve = self.list()?,
                "lasts" => e.lasts = Some(self.expr()?),
                "continuous" => e.continuous = self.list()?,
                "from" => {
                    let p = self.pos();
                    e.from = Some((self.ident("a zone, like `hand`")?, p));
                }
                "limit" => {
                    let p = self.pos();
                    e.limit = Some((self.ident("a limit, like `once_while_face_up`")?, p));
                }
                _ => {
                    return Err(Error { file: self.file.into(), line: at.line, col: at.col, msg: format!("unknown effect field `{field}`") });
                }
            }
            self.expect(Tok::Semi, "`;`")?;
        }
        Ok(e)
    }

    /// `[ a, b, c ]` (a trailing comma is allowed).
    fn list(&mut self) -> Result<Vec<Expr>, Error> {
        self.expect(Tok::LBracket, "`[`")?;
        let mut out = Vec::new();
        while !self.eat(&Tok::RBracket) {
            out.push(self.expr()?);
            if !self.eat(&Tok::Comma) {
                self.expect(Tok::RBracket, "`,` or `]`")?;
                break;
            }
        }
        Ok(out)
    }

    /// `|` binds loosest, then `&`, then comparisons, then `*` and `/`,
    /// then `!`.
    fn expr(&mut self) -> Result<Expr, Error> {
        let mut l = self.and()?;
        while self.peek() == &Tok::Pipe {
            let pos = self.pos();
            self.i += 1;
            let r = self.and()?;
            l = Expr { kind: ExprKind::Binary(BinOp::Or, Box::new(l), Box::new(r)), pos };
        }
        Ok(l)
    }

    fn and(&mut self) -> Result<Expr, Error> {
        let mut l = self.cmp()?;
        while self.peek() == &Tok::Amp {
            let pos = self.pos();
            self.i += 1;
            let r = self.cmp()?;
            l = Expr { kind: ExprKind::Binary(BinOp::And, Box::new(l), Box::new(r)), pos };
        }
        Ok(l)
    }

    fn cmp(&mut self) -> Result<Expr, Error> {
        let l = self.add()?;
        let op = match self.peek() {
            Tok::EqEq => BinOp::Eq,
            Tok::Ne => BinOp::Ne,
            Tok::Lt => BinOp::Lt,
            Tok::Le => BinOp::Le,
            Tok::Gt => BinOp::Gt,
            Tok::Ge => BinOp::Ge,
            _ => return Ok(l),
        };
        let pos = self.pos();
        self.i += 1;
        let r = self.add()?;
        Ok(Expr { kind: ExprKind::Binary(op, Box::new(l), Box::new(r)), pos })
    }

    /// `+` and `-`, between comparisons and `*` `/` (Buster Blader's
    /// `count(...) + count(...)`).
    fn add(&mut self) -> Result<Expr, Error> {
        let mut l = self.mul()?;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => return Ok(l),
            };
            let pos = self.pos();
            self.i += 1;
            let r = self.mul()?;
            l = Expr { kind: ExprKind::Binary(op, Box::new(l), Box::new(r)), pos };
        }
    }

    /// `*` and `/` bind tighter than comparisons.
    fn mul(&mut self) -> Result<Expr, Error> {
        let mut l = self.unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                _ => return Ok(l),
            };
            let pos = self.pos();
            self.i += 1;
            let r = self.unary()?;
            l = Expr { kind: ExprKind::Binary(op, Box::new(l), Box::new(r)), pos };
        }
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        if self.peek() == &Tok::Bang {
            let pos = self.pos();
            self.i += 1;
            let e = self.unary()?;
            return Ok(Expr { kind: ExprKind::Not(Box::new(e)), pos });
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, Error> {
        let mut e = self.primary()?;
        while self.peek() == &Tok::Dot {
            self.i += 1;
            let pos = self.pos();
            let name = match self.next() {
                Tok::Ident(s) => s,
                Tok::Int(n) => n.to_string(),
                t => {
                    self.i -= 1;
                    return self.err(format!("expected a field name after `.`, found {}", show(&t)));
                }
            };
            e = Expr { kind: ExprKind::Field(Box::new(e), name), pos };
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let pos = self.pos();
        let kind = match self.next() {
            Tok::Int(n) => ExprKind::Int(n),
            Tok::Str(s) => ExprKind::Str(s),
            Tok::Var(v) => ExprKind::Var(v),
            Tok::Ident(name) => {
                if self.eat(&Tok::LParen) {
                    let mut args = Vec::new();
                    while !self.eat(&Tok::RParen) {
                        // `name = value`: a named argument.
                        if let (Tok::Ident(n), Some(Tok::Assign)) = (self.peek().clone(), self.toks.get(self.i + 1).map(|t| &t.tok)) {
                            let at = self.pos();
                            self.i += 2;
                            let v = self.expr()?;
                            args.push(Expr { kind: ExprKind::Named(n, Box::new(v)), pos: at });
                        } else {
                            args.push(self.expr()?);
                        }
                        if !self.eat(&Tok::Comma) {
                            self.expect(Tok::RParen, "`,` or `)`")?;
                            break;
                        }
                    }
                    ExprKind::Call(name, args)
                } else {
                    ExprKind::Ident(name)
                }
            }
            Tok::LParen => {
                let e = self.expr()?;
                self.expect(Tok::RParen, "`)`")?;
                return Ok(e);
            }
            // Steps (`if`'s branches).
            Tok::LBracket => {
                self.i -= 1;
                ExprKind::List(self.list()?)
            }
            t => {
                self.i -= 1;
                return self.err(format!("expected a value, found {}", show(&t)));
            }
        };
        Ok(Expr { kind, pos })
    }
}

fn show(t: &Tok) -> String {
    match t {
        Tok::Ident(s) => format!("`{s}`"),
        Tok::Var(s) => format!("`${s}`"),
        Tok::Int(n) => format!("`{n}`"),
        Tok::Str(_) => "a string".into(),
        Tok::Eof => "the end of the file".into(),
        t => format!("`{}`", match t {
            Tok::LBrace => "{",
            Tok::RBrace => "}",
            Tok::LBracket => "[",
            Tok::RBracket => "]",
            Tok::LParen => "(",
            Tok::RParen => ")",
            Tok::Colon => ":",
            Tok::Semi => ";",
            Tok::Comma => ",",
            Tok::Dot => ".",
            Tok::Amp => "&",
            Tok::Pipe => "|",
            Tok::Bang => "!",
            Tok::EqEq => "==",
            Tok::Ne => "!=",
            Tok::Lt => "<",
            Tok::Le => "<=",
            Tok::Gt => ">",
            Tok::Assign => "=",
            Tok::Star => "*",
            Tok::Plus => "+",
            Tok::Minus => "-",
            Tok::Slash => "/",
            _ => ">=",
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_an_effect() {
        let src = r#"
            card fissure {
                effect {
                    label: "Destroy";
                    resolve: [
                        select(face_up & atk == min(atk, face_up, $opp.monster_zone), 1, $opp.monster_zone, 1),
                        destroy($out.1)
                    ];
                }
            }
        "#;
        let cards = parse("t.ygo", src).unwrap();
        assert_eq!(cards[0].ident, "fissure");
        let e = &cards[0].effects[0];
        assert_eq!(e.resolve.len(), 2);
        let ExprKind::Call(name, args) = &e.resolve[1].kind else { panic!() };
        assert_eq!(name, "destroy");
        assert!(matches!(&args[0].kind, ExprKind::Field(_, f) if f == "1"));
    }

    #[test]
    fn named_arguments() {
        let cards = parse("t.ygo", "card x { effect { resolve: [ target(face_up, 1, $user.monster_zone | $opp.monster_zone, 1, select = true) ]; } }").unwrap();
        let ExprKind::Call(_, args) = &cards[0].effects[0].resolve[0].kind else { panic!() };
        assert!(matches!(&args[4].kind, ExprKind::Named(n, v) if n == "select" && v.kind == ExprKind::Ident("true".into())));
    }

    #[test]
    fn errors_carry_line_and_column() {
        let e = parse("t.ygo", "card x {\n  effect {\n    lable: \"x\";\n  }\n}").unwrap_err();
        assert_eq!((e.line, e.col), (3, 5));
        assert!(e.msg.contains("lable"));
        let e = parse("t.ygo", "card x {\n  effect {\n    label: \"x\"\n  }\n}").unwrap_err();
        assert_eq!(e.line, 4);
    }
}
