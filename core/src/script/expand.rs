//! What a card is written with, turned into what the compiler reads, before
//! it is compiled: templates and procs put in place, and the shorthands
//! that read as the card does spelled out. The compiler sees the same
//! steps as if they had been written out, so its checks and the bytecode
//! don't change (REUSE.md in the ideas folder).
//!
//! - `effect floater(EARTH) { label: ...; }`: a [`TemplateDef`] with the
//!   arguments put in; the fields written on the card replace its.
//! - `equip_only(race == WARRIOR, 300, 300)` as a step: a [`ProcDef`]'s
//!   steps, with the arguments put in.
//! - `label: same;`: the label of the effect before it.
//! - `($user | $opp).field`: "on the field", the Monster Zones, Spell &
//!   Trap Zones and Field Zones.
//! - `during($user.standby_phase)`: `during(phase($user, standby_phase))`.
//! - `either(a, b, prompt = "...")`: "do A or B": A if it can be done and
//!   the player says so, else B.
//! - `on_field(<filter>[, <players>])`: `count(face_up & <filter>,
//!   ($user | $opp).field) > 0`.
//! - `boost(..., while = <condition>)`: `boost(..., per = <condition>)`.

use std::collections::HashMap;

use super::Error;
use super::ast::*;

/// Every file's procs and templates, by name.
#[derive(Debug, Default)]
pub struct Shared {
    procs: HashMap<String, (ProcDef, String)>,
    templates: HashMap<String, (TemplateDef, String)>,
}

/// How deep procs may call procs (a proc that calls itself stops here).
const MAX_DEPTH: usize = 16;

impl Shared {
    /// Add one file's procs and templates; a name given twice, or a proc
    /// named like a built-in function, is an error.
    pub fn add(&mut self, file: &str, parsed: &Parsed) -> Vec<Error> {
        let mut errors = Vec::new();
        let err = |pos: &Pos, msg: String| Error { file: file.into(), line: pos.line, col: pos.col, msg };
        for p in &parsed.procs {
            if super::compile::FUNCTIONS.contains(&p.name.as_str()) || p.name == "either" {
                errors.push(err(&p.pos, format!("`{}` is a built-in function: a proc needs another name", p.name)));
            } else if let Some((_, f)) = self.procs.get(&p.name) {
                errors.push(err(&p.pos, format!("proc `{}` is already defined in {f}", p.name)));
            } else {
                self.procs.insert(p.name.clone(), (p.clone(), file.into()));
            }
        }
        for t in &parsed.templates {
            if let Some((_, f)) = self.templates.get(&t.name) {
                errors.push(err(&t.pos, format!("template `{}` is already defined in {f}", t.name)));
            } else {
                self.templates.insert(t.name.clone(), (t.clone(), file.into()));
            }
        }
        errors
    }

    /// The card as the compiler reads it.
    pub fn expand(&self, file: &str, card: &CardDef) -> Result<CardDef, Error> {
        let x = Expander { file, shared: self };
        let mut out = card.clone();
        let mut prev_label: Option<String> = None;
        for eff in &mut out.effects {
            if let Some((name, args, at)) = eff.template.take() {
                *eff = x.from_template(eff, &name, &args, &at)?;
            }
            if eff.label_same {
                let Some(l) = &prev_label else {
                    return x.err(&card.pos, "`label: same;` takes the label of the effect before it, and this is the card's first".into());
                };
                eff.label = Some(l.clone());
                eff.label_same = false;
            }
            prev_label = eff.label.clone();
            eff.condition = x.steps(&eff.condition, 0)?;
            eff.cost = x.steps(&eff.cost, 0)?;
            eff.resolve = x.steps(&eff.resolve, 0)?;
            eff.continuous = x.steps(&eff.continuous, 0)?;
            if let Some(l) = &eff.lasts {
                eff.lasts = Some(x.expr(l, 0)?);
            }
        }
        Ok(out)
    }
}

struct Expander<'a> {
    file: &'a str,
    shared: &'a Shared,
}

impl Expander<'_> {
    fn err<T>(&self, pos: &Pos, msg: String) -> Result<T, Error> {
        Err(Error { file: self.file.into(), line: pos.line, col: pos.col, msg })
    }

    /// The effect `eff` (written on the card) on top of template `name`.
    fn from_template(&self, eff: &EffectDef, name: &str, args: &[Expr], at: &Pos) -> Result<EffectDef, Error> {
        let Some((t, _)) = self.shared.templates.get(name) else {
            return self.err(at, format!("no template is called `{name}`"));
        };
        if t.body.procedure != eff.procedure {
            let (is, used) = if t.body.procedure { ("a `summon`", "`summon`") } else { ("an `effect`", "`effect`") };
            return self.err(at, format!("template `{name}` is {is} template: use it as {used} {name}(...)"));
        }
        if t.params.len() != args.len() {
            return self.err(at, format!("template `{name}` takes {} argument(s) ({}), not {}", t.params.len(), t.params.join(", "), args.len()));
        }
        let bind: HashMap<&str, &Expr> = t.params.iter().map(String::as_str).zip(args).collect();
        let put = |v: &Vec<Expr>| v.iter().map(|e| put_in(e, &bind, at)).collect::<Vec<_>>();
        let mut out = t.body.clone();
        out.condition = put(&out.condition);
        out.cost = put(&out.cost);
        out.resolve = put(&out.resolve);
        out.continuous = put(&out.continuous);
        out.lasts = out.lasts.as_ref().map(|l| put_in(l, &bind, at));
        // The card's own fields replace the template's.
        for f in &eff.written {
            match f.as_str() {
                "label" => {
                    out.label = eff.label.clone();
                    out.label_same = eff.label_same;
                }
                "prompt" => out.prompt = eff.prompt.clone(),
                "optional" => out.optional = eff.optional,
                "speed" => out.speed = eff.speed.clone(),
                "condition" => out.condition = eff.condition.clone(),
                "cost" => out.cost = eff.cost.clone(),
                "resolve" => out.resolve = eff.resolve.clone(),
                "lasts" => out.lasts = eff.lasts.clone(),
                "continuous" => out.continuous = eff.continuous.clone(),
                "from" => out.from = eff.from.clone(),
                "limit" => out.limit = eff.limit.clone(),
                "smart" => out.smart_opponent = eff.smart_opponent,
                "cannot_be_negated" => out.unnegatable = eff.unnegatable,
                "either_player" => out.either_player = eff.either_player,
                "both_players" => out.both_players = eff.both_players,
                "maintenance" => out.maintenance = eff.maintenance,
                _ => {}
            }
        }
        out.line = eff.line;
        out.written = eff.written.clone();
        Ok(out)
    }

    /// A list of steps, procs spliced in.
    fn steps(&self, steps: &[Expr], depth: usize) -> Result<Vec<Expr>, Error> {
        let mut out = Vec::new();
        for s in steps {
            match &s.kind {
                ExprKind::Call(name, args) if self.shared.procs.contains_key(name) => {
                    out.extend(self.call_proc(s, name, args, depth)?);
                }
                // A template's argument that was a list of steps.
                ExprKind::List(inner) => out.extend(self.steps(inner, depth)?),
                ExprKind::Call(name, args) if name == "either" => out.push(self.either(s, args, depth)?),
                _ => out.push(self.expr(s, depth)?),
            }
        }
        Ok(out)
    }

    fn call_proc(&self, s: &Expr, name: &str, args: &[Expr], depth: usize) -> Result<Vec<Expr>, Error> {
        if depth >= MAX_DEPTH {
            return self.err(&s.pos, format!("proc `{name}` calls procs more than {MAX_DEPTH} deep (does it call itself?)"));
        }
        let (p, _) = &self.shared.procs[name];
        if let Some(a) = args.iter().find(|a| matches!(a.kind, ExprKind::Named(..))) {
            return self.err(&a.pos, format!("proc `{name}` takes its arguments in order, without `name =`"));
        }
        if p.params.len() != args.len() {
            return self.err(&s.pos, format!("proc `{name}` takes {} argument(s) ({}), not {}", p.params.len(), p.params.join(", "), args.len()));
        }
        let bind: HashMap<&str, &Expr> = p.params.iter().map(String::as_str).zip(args).collect();
        let body: Vec<Expr> = p.body.iter().map(|e| put_in(e, &bind, &s.pos)).collect();
        self.steps(&body, depth + 1)
    }

    /// `either(a, b, prompt = "...", by = $opp)`.
    fn either(&self, s: &Expr, args: &[Expr], depth: usize) -> Result<Expr, Error> {
        let usage = "`either` takes what is done if it can be and the player chooses it, what is done otherwise, and the question: either(pay_lp($user, 100), destroy(this), prompt = \"Pay 100 LP to keep \\\"Messenger of Peace\\\"?\")";
        let mut prompt = None;
        let mut by = None;
        let mut pos = Vec::new();
        for a in args {
            match &a.kind {
                ExprKind::Named(n, v) if n == "prompt" && matches!(v.kind, ExprKind::Str(_)) => prompt = Some((**v).clone()),
                ExprKind::Named(n, v) if n == "by" => by = Some(a.clone()).filter(|_| matches!(&v.kind, ExprKind::Var(p) if p == "opp")),
                ExprKind::Named(..) => return self.err(&a.pos, usage.into()),
                _ => pos.push(a),
            }
        }
        let ([a, b], Some(prompt)) = (pos.as_slice(), prompt) else {
            return self.err(&s.pos, usage.into());
        };
        let can = self.can_do(a)?;
        let a = self.steps(std::slice::from_ref(a), depth)?;
        let b = self.steps(std::slice::from_ref(b), depth)?;
        let at = |kind| Expr { kind, pos: s.pos.clone() };
        let mut ask_args = vec![prompt];
        ask_args.extend(by);
        let ask = at(ExprKind::Call("ask".into(), ask_args));
        let inner = at(ExprKind::Call("if".into(), vec![ask, at(ExprKind::List(a)), at(ExprKind::List(b.clone()))]));
        Ok(at(ExprKind::Call("if".into(), vec![can, at(ExprKind::List(vec![inner])), at(ExprKind::List(b))])))
    }

    /// When `a` can be done: `pay_lp(p, n)` while `lp(p) >= n`;
    /// `tribute(select(f, n, z))` or `discard(select(f, n, z))` while `z` has
    /// `n` such cards.
    fn can_do(&self, a: &Expr) -> Result<Expr, Error> {
        let at = |kind| Expr { kind, pos: a.pos.clone() };
        let ge = |l, r| at(ExprKind::Binary(BinOp::Ge, Box::new(l), Box::new(r)));
        match &a.kind {
            ExprKind::Call(f, args) if f == "pay_lp" && args.len() == 2 => {
                Ok(ge(at(ExprKind::Call("lp".into(), vec![self.expr(&args[0], 0)?])), args[1].clone()))
            }
            ExprKind::Call(f, args) if (f == "tribute" || f == "discard") && args.len() == 1 => match &args[0].kind {
                ExprKind::Call(s, sel) if s == "select" => {
                    let p: Vec<&Expr> = sel.iter().filter(|e| !matches!(e.kind, ExprKind::Named(..))).collect();
                    let [filter, n, zones] = p.as_slice() else { return self.err(&a.pos, "expected select(<filter>, <count>, <zones>)".into()) };
                    Ok(ge(at(ExprKind::Call("count".into(), vec![(*filter).clone(), self.expr(zones, 0)?])), (*n).clone()))
                }
                _ => self.err(&a.pos, format!("`either`'s first choice `{f}`s a `select(...)`")),
            },
            _ => self.err(&a.pos, "`either`'s first choice is `pay_lp(...)`, `tribute(select(...))` or `discard(select(...))`: what it costs is known".into()),
        }
    }

    /// An expression with its shorthands spelled out (and `if`'s branches'
    /// steps expanded).
    fn expr(&self, e: &Expr, depth: usize) -> Result<Expr, Error> {
        let pos = e.pos.clone();
        let kind = match &e.kind {
            // `($user | $opp).field`: every zone "on the field".
            ExprKind::Field(base, f) if f == "field" && is_players(base) => {
                let base = self.expr(base, depth)?;
                let zone = |z: &str| Expr { kind: ExprKind::Field(Box::new(base.clone()), z.into()), pos: pos.clone() };
                let or = |a, b| Expr { kind: ExprKind::Binary(BinOp::Or, Box::new(a), Box::new(b)), pos: pos.clone() };
                return Ok(or(or(zone("monster_zone"), zone("spell_trap_zone")), zone("field_zone")));
            }
            ExprKind::Field(b, f) => ExprKind::Field(Box::new(self.expr(b, depth)?), f.clone()),
            // `during($opp.standby_phase)`.
            ExprKind::Call(name, args) if name == "during" && matches!(args.as_slice(), [Expr { kind: ExprKind::Field(b, _), .. }] if is_players(b)) => {
                let ExprKind::Field(b, phase) = &args[0].kind else { unreachable!() };
                let phase = Expr { kind: ExprKind::Ident(phase.clone()), pos: args[0].pos.clone() };
                let call = Expr { kind: ExprKind::Call("phase".into(), vec![self.expr(b, depth)?, phase]), pos: args[0].pos.clone() };
                ExprKind::Call(name.clone(), vec![call])
            }
            ExprKind::Call(name, _) if self.shared.procs.contains_key(name) => {
                return self.err(&pos, format!("proc `{name}` is steps: it goes in a list of steps, not inside another call"));
            }
            ExprKind::Call(name, _) if name == "either" => return self.err(&pos, "`either` is a step: it goes in a list of steps".into()),
            // `on_field(<filter>[, <players>])`: a face-up card it holds for
            // is on the field (either side's, or those players').
            ExprKind::Call(name, args) if name == "on_field" => {
                let at = |kind| Expr { kind, pos: pos.clone() };
                let (filter, players) = match args.as_slice() {
                    [f] => {
                        let var = |v: &str| Box::new(at(ExprKind::Var(v.into())));
                        (f, at(ExprKind::Binary(BinOp::Or, var("user"), var("opp"))))
                    }
                    [f, p] if is_players(p) => (f, p.clone()),
                    _ => return self.err(&pos, "`on_field` takes a filter and, optionally, players: on_field(name == castle_of_dark_illusions)".into()),
                };
                let zones = self.expr(&at(ExprKind::Field(Box::new(players), "field".into())), depth)?;
                let filter = at(ExprKind::Binary(BinOp::And, Box::new(at(ExprKind::Ident("face_up".into()))), Box::new(self.expr(filter, depth)?)));
                let count = at(ExprKind::Call("count".into(), vec![filter, zones]));
                return Ok(at(ExprKind::Binary(BinOp::Gt, Box::new(count), Box::new(at(ExprKind::Int(0))))));
            }
            // `boost(<filter>, atk, def, while = <condition>)`: the boost
            // while it holds (as `per =` a 0 or 1).
            ExprKind::Call(name, args) if name == "boost" && args.iter().any(|a| matches!(&a.kind, ExprKind::Named(n, _) if n == "while")) => {
                if args.iter().any(|a| matches!(&a.kind, ExprKind::Named(n, _) if n == "per")) {
                    return self.err(&pos, "`boost` takes `while =` or `per =`, not both".into());
                }
                let args = args
                    .iter()
                    .map(|a| match &a.kind {
                        ExprKind::Named(n, v) if n == "while" => Ok(Expr { kind: ExprKind::Named("per".into(), Box::new(self.expr(v, depth)?)), pos: a.pos.clone() }),
                        _ => self.expr(a, depth),
                    })
                    .collect::<Result<_, _>>()?;
                ExprKind::Call(name.clone(), args)
            }
            ExprKind::Call(name, args) => {
                ExprKind::Call(name.clone(), args.iter().map(|a| self.expr(a, depth)).collect::<Result<_, _>>()?)
            }
            ExprKind::Binary(op, a, b) => ExprKind::Binary(*op, Box::new(self.expr(a, depth)?), Box::new(self.expr(b, depth)?)),
            ExprKind::Not(a) => ExprKind::Not(Box::new(self.expr(a, depth)?)),
            ExprKind::Named(n, v) => ExprKind::Named(n.clone(), Box::new(self.expr(v, depth)?)),
            // `if`'s branches.
            ExprKind::List(l) => ExprKind::List(self.steps(l, depth)?),
            k => k.clone(),
        };
        Ok(Expr { kind, pos })
    }
}

/// `$user`, `$opp`, `$user | $opp`, or `<cards>.controller`: players.
fn is_players(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Var(v) => v == "user" || v == "opp",
        ExprKind::Binary(BinOp::Or, a, b) => is_players(a) && is_players(b),
        ExprKind::Field(_, f) => f == "controller",
        _ => false,
    }
}

/// `e` with each parameter replaced by its argument. What came from the
/// proc or template is placed at `at` (the card's line, for errors and the
/// source map); the arguments keep their own places.
fn put_in(e: &Expr, bind: &HashMap<&str, &Expr>, at: &Pos) -> Expr {
    let kind = match &e.kind {
        ExprKind::Ident(n) if bind.contains_key(n.as_str()) => return bind[n.as_str()].clone(),
        ExprKind::Field(b, f) => ExprKind::Field(Box::new(put_in(b, bind, at)), f.clone()),
        ExprKind::Call(n, args) => ExprKind::Call(n.clone(), args.iter().map(|a| put_in(a, bind, at)).collect()),
        ExprKind::Binary(op, a, b) => ExprKind::Binary(*op, Box::new(put_in(a, bind, at)), Box::new(put_in(b, bind, at))),
        ExprKind::Not(a) => ExprKind::Not(Box::new(put_in(a, bind, at))),
        ExprKind::Named(n, v) => ExprKind::Named(n.clone(), Box::new(put_in(v, bind, at))),
        ExprKind::List(l) => ExprKind::List(l.iter().map(|a| put_in(a, bind, at)).collect()),
        k => k.clone(),
    };
    Expr { kind, pos: at.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::parser::parse_file;

    fn expand(src: &str) -> Result<CardDef, Error> {
        let parsed = parse_file("t.ygo", src)?;
        let mut shared = Shared::default();
        if let Some(e) = shared.add("t.ygo", &parsed).into_iter().next() {
            return Err(e);
        }
        shared.expand("t.ygo", parsed.cards.last().unwrap())
    }

    fn same(a: &str, b: &str) {
        let strip = |c: CardDef| {
            let mut c = c;
            for e in &mut c.effects {
                e.written.clear();
                e.line = 0;
            }
            format!("{c:?}").split("pos: Pos").map(|s| s.split_once('}').map_or(s, |(_, r)| r).to_string()).collect::<String>()
        };
        assert_eq!(strip(expand(a).unwrap()), strip(expand(b).unwrap()));
    }

    #[test]
    fn a_proc_is_its_steps() {
        same(
            "proc equip_only(f, a, d) [ target(face_up & f, 1, ($user | $opp).monster_zone, 1), equip($target.1, a, d) ];
             card x { effect { label: \"x\"; resolve: [ equip_only(race == WARRIOR, 300, 300) ]; } }",
            "card x { effect { label: \"x\"; resolve: [ target(face_up & race == WARRIOR, 1, ($user | $opp).monster_zone, 1), equip($target.1, 300, 300) ]; } }",
        );
    }

    #[test]
    fn a_template_is_its_fields_under_the_cards() {
        same(
            "template t(attr) effect { condition: [ when(flipped(this)) ]; optional: true; prompt: \"p\"; resolve: [ draw($user, attr) ]; }
             card x { effect t(2) { label: \"x\"; prompt: \"q\"; } }",
            "card x { effect { label: \"x\"; condition: [ when(flipped(this)) ]; optional: true; prompt: \"q\"; resolve: [ draw($user, 2) ]; } }",
        );
    }

    #[test]
    fn shorthands() {
        same(
            "card x { effect { label: \"x\"; condition: [ during($opp.standby_phase) ]; resolve: [ destroy(all(card, ($user | $opp).field)) ]; } effect { label: same; resolve: []; } }",
            "card x { effect { label: \"x\"; condition: [ during(phase($opp, standby_phase)) ]; resolve: [ destroy(all(card, ($user | $opp).monster_zone | ($user | $opp).spell_trap_zone | ($user | $opp).field_zone)) ]; } effect { label: \"x\"; resolve: []; } }",
        );
        same(
            "card x { effect { label: \"x\"; resolve: [ either(pay_lp($user, 100), destroy(this), prompt = \"p\") ]; } }",
            "card x { effect { label: \"x\"; resolve: [ if(lp($user) >= 100, [ if(ask(\"p\"), [ pay_lp($user, 100) ], [ destroy(this) ]) ], [ destroy(this) ]) ]; } }",
        );
        same(
            "card x { effect { label: \"x\"; continuous: [ boost(this, 100, 100, while = on_field(name == x)) ]; } }",
            "card x { effect { label: \"x\"; continuous: [ boost(this, 100, 100, per = count(face_up & name == x, ($user | $opp).field) > 0) ]; } }",
        );
        same(
            "card x { effect { label: \"x\"; condition: [ on_field(monster, $opp) ]; resolve: []; } }",
            "card x { effect { label: \"x\"; condition: [ count(face_up & monster, $opp.field) > 0 ]; resolve: []; } }",
        );
    }

    #[test]
    fn misuse_is_an_error() {
        assert!(expand("proc destroy(a) [ a ]; card x { }").unwrap_err().msg.contains("built-in"));
        assert!(expand("template t effect { label: \"x\"; } card x { }").unwrap_err().msg.contains("no `label:`"));
        assert!(expand("card x { effect { label: same; } }").unwrap_err().msg.contains("first"));
        assert!(expand("proc p(a) [ a ]; card x { effect { resolve: [ p(1, 2) ]; } }").unwrap_err().msg.contains("1 argument"));
        assert!(expand("card x { effect { resolve: [ either(draw($user, 1), destroy(this), prompt = \"p\") ]; } }").unwrap_err().msg.contains("first choice"));
        assert!(expand("card x { effect { continuous: [ boost(this, 1, 1, per = 1, while = 1) ]; } }").unwrap_err().msg.contains("not both"));
        assert!(expand("card x { effect { condition: [ on_field() ]; } }").unwrap_err().msg.contains("on_field"));
    }
}
