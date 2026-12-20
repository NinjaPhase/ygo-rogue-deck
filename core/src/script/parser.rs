//! `.ygo` source → [`CardDef`]s. Blocks of `field: value;` (option B).

use super::Error;
use super::ast::*;
use super::lexer::{Tok, Token, lex};

pub fn parse(file: &str, src: &str) -> Result<Vec<CardDef>, Error> {
    let toks = lex(file, src)?;
    let mut p = Parser { file, toks, i: 0 };
    let mut cards = Vec::new();
    while p.peek() != &Tok::Eof {
        cards.push(p.card()?);
    }
    Ok(cards)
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

    fn card(&mut self) -> Result<CardDef, Error> {
        let pos = self.pos();
        if self.ident("`card`")? != "card" {
            self.i -= 1;
            return self.err("expected `card`");
        }
        let ident = self.ident("a card name")?;
        self.expect(Tok::LBrace, "`{`")?;
        let mut card = CardDef { ident, pos, lists: Vec::new(), materials: Vec::new(), summon_condition: None, effects: Vec::new() };
        while !self.eat(&Tok::RBrace) {
            let field = self.ident("`lists:`, `materials:`, `summon_condition:`, `effect` or `summon`")?;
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
                "summon_condition" => {
                    self.expect(Tok::Colon, "`:`")?;
                    card.summon_condition = Some(self.expr()?);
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

    fn effect(&mut self) -> Result<EffectDef, Error> {
        let mut e = EffectDef { line: self.toks[self.i - 1].line, ..Default::default() };
        self.expect(Tok::LBrace, "`{`")?;
        while !self.eat(&Tok::RBrace) {
            let at = self.pos();
            let field = self.ident("an effect field")?;
            self.expect(Tok::Colon, "`:`")?;
            match field.as_str() {
                "label" => e.label = Some(self.string()?),
                "prompt" => e.prompt = Some(self.string()?),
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
