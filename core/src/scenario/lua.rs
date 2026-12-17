//! Running one Lua scenario script against a `Host`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use mlua::{Lua, MultiValue, Table, Value};
use serde_json::Value as Json;

use crate::log::describe::{describe_ref, name};
use super::setup::{PlacedMonster, PlacedSpell, Setup, Side, build};
use super::{Failure, Host, Meta, Report, RunOptions, Status, StepKind, StepLog, describe_action, describe_event, event_table};
use crate::{Action, Agent, AttackTarget, CardDb, CardId, CardRef, Duel, DuelResult, Event, Location, Phase, PlayerId, Position, PromptKind, RuleAgent};

/// Helpers written in Lua (lists with `:has`, `expect_eq`, ...).
const PRELUDE: &str = include_str!("prelude.lua");

type LuaResult<T> = mlua::Result<T>;

fn err(msg: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(msg.into())
}

struct Run<'h> {
    host: &'h mut dyn Host,
    db: CardDb,
    opts: RunOptions,
    begun: bool,
    meta: Meta,
    steps: Vec<StepLog>,
    /// Every event since the scenario started.
    events: Vec<Event>,
    /// Readable copies of `events` (names as they were when it happened).
    event_json: Vec<Json>,
    /// `events()` returns what came after this.
    events_read: usize,
    /// `expect_event` looks after this.
    events_matched: usize,
    shots: usize,
    /// The script line being run.
    line: Option<u32>,
    ai: Option<RuleAgent>,
}

impl Run<'_> {
    fn duel(&self) -> LuaResult<&Duel> {
        if !self.begun {
            return Err(err("call scenario{...} first"));
        }
        Ok(self.host.duel())
    }

    fn lp(&self) -> [i32; 2] {
        if self.begun { [0, 1].map(|p| self.host.duel().players[p].lp) } else { [0, 0] }
    }

    fn log(&mut self, kind: StepKind, text: String, events: Vec<String>, shot: Option<PathBuf>) {
        let lp = self.lp();
        self.steps.push(StepLog { line: self.line, kind, text, events, lp, shot });
    }

    /// Do `a` (already checked legal) and log it.
    fn apply(&mut self, a: Action, prefix: &str) -> LuaResult<()> {
        let text = format!("{prefix}{}", describe_action(self.duel()?, &a));
        let events = self.host.apply(a).map_err(err)?;
        let duel = self.host.duel();
        let readable: Vec<String> = events.iter().map(|e| describe_event(duel, e)).collect();
        for e in &events {
            self.event_json.push(event_table(duel, e));
        }
        self.events.extend(events);
        self.log(StepKind::Act, text, readable, None);
        Ok(())
    }

    fn act(&mut self, kind: &str, args: &[Value]) -> LuaResult<()> {
        let a = resolve(self.duel()?, kind, args).map_err(err)?;
        self.apply(a, "")
    }

    fn rule_ai(&mut self) -> LuaResult<&mut RuleAgent> {
        if self.ai.is_none() {
            let path = self.opts.ai_path.clone().ok_or_else(|| err("ai_until: no AI file configured"))?;
            let ai = RuleAgent::load(&path).map_err(|e| err(format!("AI {}: {e}", path.display())))?;
            self.ai = Some(ai);
        }
        Ok(self.ai.as_mut().expect("just loaded"))
    }
}

/// The line of the scenario script that is running now.
fn script_line(lua: &Lua, chunk: &str) -> Option<u32> {
    for level in 0..32 {
        let info = lua.inspect_stack(level)?;
        if info.source().source.as_deref() == Some(chunk) {
            return u32::try_from(info.curr_line()).ok();
        }
    }
    None
}

fn kind_name(k: &PromptKind) -> String {
    let dbg = format!("{k:?}");
    dbg.split([' ', '{', '(']).next().unwrap_or_default().to_string()
}

// ---- Lua <-> Rust values -------------------------------------------------

fn int(v: &Value, what: &str) -> Result<i64, String> {
    match v {
        Value::Integer(i) => Ok(*i),
        Value::Number(n) if n.fract() == 0.0 => Ok(*n as i64),
        other => Err(format!("{what}: expected a number, got {}", other.type_name())),
    }
}

fn usize_arg(v: &Value, what: &str) -> Result<usize, String> {
    usize::try_from(int(v, what)?).map_err(|_| format!("{what}: must not be negative"))
}

fn player_arg(v: &Value) -> Result<PlayerId, String> {
    match usize_arg(v, "player")? {
        p @ (0 | 1) => Ok(p),
        p => Err(format!("player must be 0 or 1, not {p}")),
    }
}

fn str_arg(v: &Value, what: &str) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.to_str().map_err(|e| e.to_string())?.to_string()),
        other => Err(format!("{what}: expected a string, got {}", other.type_name())),
    }
}

fn parse_loc(s: &str) -> Result<Location, String> {
    Ok(match s.to_lowercase().as_str() {
        "hand" => Location::Hand,
        "monster" => Location::Monster,
        "spelltrap" | "spell_trap" | "st" => Location::SpellTrap,
        "grave" | "gy" => Location::Grave,
        "deck" => Location::Deck,
        "fieldzone" | "field_zone" | "field" => Location::FieldZone,
        "banished" => Location::Banished,
        "extra" => Location::Extra,
        other => return Err(format!("unknown location {other:?}")),
    })
}

fn ref_arg(v: &Value) -> Result<CardRef, String> {
    let Value::Table(t) = v else { return Err(format!("expected a card ref like mon(0, 1), got {}", v.type_name())) };
    let get = |k: &str| t.get::<Value>(k).map_err(|e| e.to_string());
    let player = player_arg(&get("player")?)?;
    let loc = parse_loc(&str_arg(&get("loc")?, "loc")?)?;
    let idx = usize_arg(&get("idx")?, "idx")?;
    Ok(CardRef::new(player, loc, idx))
}

fn ref_value(lua: &Lua, r: CardRef) -> LuaResult<Table> {
    let t = lua.create_table()?;
    t.set("player", r.player)?;
    t.set("loc", format!("{:?}", r.loc))?;
    t.set("idx", r.idx)?;
    Ok(t)
}

fn list<T>(v: &Value, what: &str, each: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
    match v {
        Value::Nil => Ok(Vec::new()),
        Value::Table(t) => {
            let mut out = Vec::new();
            for item in t.sequence_values::<Value>() {
                out.push(each(&item.map_err(|e| e.to_string())?)?);
            }
            Ok(out)
        }
        other => Err(format!("{what}: expected a list, got {}", other.type_name())),
    }
}

fn json_to_lua(lua: &Lua, v: &Json) -> LuaResult<Value> {
    Ok(match v {
        Json::Null => Value::Nil,
        Json::Bool(b) => Value::Boolean(*b),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::Integer(i),
            None => Value::Number(n.as_f64().unwrap_or(0.0)),
        },
        Json::String(s) => Value::String(lua.create_string(s)?),
        Json::Array(a) => {
            let t = lua.create_table()?;
            for (i, x) in a.iter().enumerate() {
                t.set(i + 1, json_to_lua(lua, x)?)?;
            }
            Value::Table(t)
        }
        Json::Object(m) => {
            let t = lua.create_table()?;
            for (k, x) in m {
                t.set(k.as_str(), json_to_lua(lua, x)?)?;
            }
            Value::Table(t)
        }
    })
}

fn lua_to_json(v: &Value) -> Result<Json, String> {
    Ok(match v {
        Value::Nil => Json::Null,
        Value::Boolean(b) => Json::Bool(*b),
        Value::Integer(i) => Json::from(*i),
        Value::Number(n) => serde_json::Number::from_f64(*n).map(Json::Number).unwrap_or(Json::Null),
        Value::String(s) => Json::String(s.to_str().map_err(|e| e.to_string())?.to_string()),
        Value::Table(t) => {
            if t.raw_len() > 0 {
                list(v, "list", lua_to_json)?.into()
            } else {
                let mut m = serde_json::Map::new();
                for pair in t.pairs::<String, Value>() {
                    let (k, x) = pair.map_err(|e| e.to_string())?;
                    m.insert(k, lua_to_json(&x)?);
                }
                Json::Object(m)
            }
        }
        other => return Err(format!("can't use a {} here", other.type_name())),
    })
}

/// Whether `event` has every field of `spec` (card names ignore case).
fn event_matches(event: &Json, spec: &Json) -> bool {
    let (Json::Object(e), Json::Object(s)) = (event, spec) else { return false };
    s.iter().all(|(k, want)| match (e.get(k), want) {
        (Some(Json::String(a)), Json::String(b)) => a.eq_ignore_ascii_case(b),
        (Some(Json::Number(a)), Json::Number(b)) => a.as_f64() == b.as_f64(),
        (Some(got), want) => got == want,
        (None, Json::Null) => true,
        (None, _) => false,
    })
}

// ---- Setup from Lua -----------------------------------------------------

fn card_id(db: &CardDb, v: &Value) -> Result<CardId, String> {
    match v {
        Value::String(_) => db.find_by_name(&str_arg(v, "card")?),
        Value::Integer(_) | Value::Number(_) => {
            let id = int(v, "card id")? as CardId;
            db.get(id).map(|_| id).ok_or_else(|| format!("unknown card id {id}"))
        }
        other => Err(format!("expected a card name, got {}", other.type_name())),
    }
}

/// A list entry that is either `"Name"` or `{ "Name", ..., key = value }`.
fn entry(v: &Value) -> Result<(Value, Option<Table>), String> {
    match v {
        Value::Table(t) => Ok((t.get::<Value>(1).map_err(|e| e.to_string())?, Some(t.clone()))),
        other => Ok((other.clone(), None)),
    }
}

fn opt<T: mlua::FromLua>(t: &Option<Table>, key: &str) -> Result<Option<T>, String> {
    match t {
        Some(t) => t.get::<Option<T>>(key).map_err(|e| format!("{key}: {e}")),
        None => Ok(None),
    }
}

fn parse_side(db: &CardDb, t: &Table) -> Result<Side, String> {
    let field = |k: &str| t.get::<Value>(k).map_err(|e| e.to_string());
    let cards = |k: &str| list(&field(k)?, k, |v| card_id(db, v));
    let mut side = Side {
        lp: t.get::<Option<i32>>("lp").map_err(|e| e.to_string())?,
        hand: cards("hand")?,
        deck: match field("deck")? {
            Value::Nil => None,
            v => Some(list(&v, "deck", |v| card_id(db, v))?),
        },
        extra: cards("extra")?,
        banished: cards("banished")?,
        ..Default::default()
    };
    side.grave = list(&field("grave")?, "grave", |v| {
        let (card, t) = entry(v)?;
        Ok((card_id(db, &card)?, opt::<bool>(&t, "proper")?.unwrap_or(false)))
    })?;
    side.monsters = list(&field("monsters")?, "monsters", |v| {
        let (card, t) = entry(v)?;
        let pos = match &t {
            Some(t) => t.get::<Option<String>>(2).map_err(|e| e.to_string())?,
            None => None,
        };
        let position = match pos.as_deref().unwrap_or("atk") {
            "atk" | "attack" => Position::FaceUpAttack,
            "def" | "defense" => Position::FaceUpDefense,
            "set" | "facedown" => Position::FaceDownDefense,
            other => return Err(format!("monster position {other:?}: use \"atk\", \"def\" or \"set\"")),
        };
        Ok(PlacedMonster {
            zone: opt::<usize>(&t, "zone")?,
            card: card_id(db, &card)?,
            position,
            this_turn: opt::<bool>(&t, "this_turn")?.unwrap_or(false),
        })
    })?;
    side.spell_traps = list(&field("spell_traps")?, "spell_traps", |v| {
        let (card, t) = entry(v)?;
        let face = match &t {
            Some(t) => t.get::<Option<String>>(2).map_err(|e| e.to_string())?,
            None => None,
        };
        let face_up = match face.as_deref().unwrap_or("set") {
            "set" | "facedown" => false,
            "up" | "faceup" => true,
            other => return Err(format!("spell/trap {other:?}: use \"set\" or \"up\"")),
        };
        Ok(PlacedSpell {
            zone: opt::<usize>(&t, "zone")?,
            card: card_id(db, &card)?,
            face_up,
            this_turn: opt::<bool>(&t, "this_turn")?.unwrap_or(false),
        })
    })?;
    side.field = match field("field")? {
        Value::Nil => None,
        v => Some(card_id(db, &v)?),
    };
    Ok(side)
}

fn parse_phase(s: &str) -> Result<Phase, String> {
    Phase::ALL
        .into_iter()
        .find(|p| format!("{p:?}").eq_ignore_ascii_case(s))
        .ok_or_else(|| format!("unknown phase {s:?} (Draw, Standby, Main1, Battle, Main2, End)"))
}

fn parse_setup(db: &CardDb, t: &Table) -> Result<(Setup, Meta), String> {
    let get_str = |k: &str| t.get::<Option<String>>(k).map_err(|e| format!("{k}: {e}"));
    let meta = Meta {
        name: get_str("name")?.unwrap_or_default(),
        desc: get_str("desc")?.unwrap_or_default(),
        known_bug: get_str("known_bug")?,
        shadow: t.get::<Option<bool>>("shadow").map_err(|e| format!("shadow: {e}"))?.unwrap_or(false),
    };
    let mut setup = Setup::default();
    if let Some(turn) = t.get::<Option<u32>>("turn").map_err(|e| e.to_string())? {
        setup.turn = turn;
    }
    if let Some(a) = t.get::<Option<usize>>("active").map_err(|e| e.to_string())? {
        setup.active = a;
    }
    if let Some(p) = get_str("phase")? {
        setup.phase = parse_phase(&p)?;
    }
    if let Some(s) = t.get::<Option<u64>>("seed").map_err(|e| e.to_string())? {
        setup.seed = s;
    }
    for (p, key) in ["p0", "p1"].into_iter().enumerate() {
        if let Some(side) = t.get::<Option<Table>>(key).map_err(|e| e.to_string())? {
            setup.players[p] = parse_side(db, &side).map_err(|e| format!("{key}: {e}"))?;
        }
    }
    Ok((setup, meta))
}

// ---- Matching script requests to legal actions --------------------------

fn same_refs(a: &[CardRef], b: &[CardRef]) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.contains(x)) && b.iter().all(|x| a.contains(x))
}

/// The legal action a script request stands for.
fn resolve(duel: &Duel, kind: &str, args: &[Value]) -> Result<Action, String> {
    let legal = duel.legal_actions();
    let p = duel.prompt().player;
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let card = |i: usize| card_id(duel.db(), &arg(i));
    let hand_is = |idx: usize, id: CardId| duel.players[p].hand.get(idx) == Some(&id);
    let found = |pred: &dyn Fn(&Action) -> bool| legal.iter().find(|a| pred(a)).cloned();
    let tribute_list = |i: usize| -> Result<Option<Vec<usize>>, String> {
        match arg(i) {
            Value::Nil => Ok(None),
            v => {
                let mut t = list(&v, "tributes", |v| usize_arg(v, "tribute zone"))?;
                t.sort_unstable();
                Ok(Some(t))
            }
        }
    };
    let same_tributes = |want: &Option<Vec<usize>>, got: &[usize]| {
        want.as_ref().is_none_or(|w| {
            let mut g = got.to_vec();
            g.sort_unstable();
            *w == g
        })
    };
    let action = match kind {
        "summon" | "set" => {
            let id = card(0)?;
            let want = tribute_list(1)?;
            found(&|a| match a {
                Action::NormalSummon { hand_idx, tributes } if kind == "summon" => {
                    hand_is(*hand_idx, id) && same_tributes(&want, tributes)
                }
                Action::SetMonster { hand_idx, tributes } if kind == "set" => {
                    hand_is(*hand_idx, id) && same_tributes(&want, tributes)
                }
                _ => false,
            })
        }
        "set_spell" => {
            let id = card(0)?;
            found(&|a| matches!(a, Action::SetSpellTrap { hand_idx } if hand_is(*hand_idx, id)))
        }
        "activate" => {
            let src = arg(0);
            let by_ref = matches!(src, Value::Table(_));
            let (want_ref, want_id) = if by_ref { (Some(ref_arg(&src)?), None) } else { (None, Some(card(0)?)) };
            let targets = match arg(1) {
                Value::Nil => None,
                v => Some(list(&v, "targets", ref_arg)?),
            };
            found(&|a| match a {
                Action::Activate { source, targets: t } => {
                    let src_ok = match (want_ref, want_id) {
                        (Some(r), _) => *source == r,
                        (_, Some(id)) => duel.card_at(*source) == Some(id) && source.player == p,
                        _ => false,
                    };
                    src_ok && targets.as_ref().is_none_or(|want| same_refs(want, t))
                }
                _ => false,
            })
        }
        "attack" => {
            let from = usize_arg(&arg(0), "attacker zone")?;
            let target = match arg(1) {
                Value::String(s) if s.to_str().map(|s| s.eq_ignore_ascii_case("direct")).unwrap_or(false) => {
                    AttackTarget::Direct
                }
                Value::Nil => AttackTarget::Direct,
                v => AttackTarget::Monster(usize_arg(&v, "target zone")?),
            };
            found(&|a| *a == Action::Attack { attacker: from, target })
        }
        "flip" => {
            let zone = usize_arg(&arg(0), "zone")?;
            found(&|a| *a == Action::FlipSummon { zone })
        }
        "change_position" => {
            let zone = usize_arg(&arg(0), "zone")?;
            found(&|a| *a == Action::ChangePosition { zone })
        }
        "pass" => found(&|a| *a == Action::Pass),
        "next_phase" => found(&|a| *a == Action::NextPhase),
        "battle_again" => found(&|a| *a == Action::BattleAgain),
        "call" => {
            let heads = match arg(0) {
                Value::Boolean(b) => b,
                v => str_arg(&v, "call")?.eq_ignore_ascii_case("heads"),
            };
            found(&|a| *a == Action::CallCoin { heads })
        }
        "choose_toss" => {
            let face = match arg(0) {
                Value::Boolean(b) => b as u8,
                Value::Integer(n) => n as u8,
                Value::String(_) => str_arg(&arg(0), "choose_toss")?.eq_ignore_ascii_case("heads") as u8,
                _ => 1,
            };
            found(&|a| *a == Action::ChooseToss { face })
        }
        "retry" => {
            let again = match arg(0) {
                Value::Boolean(b) => b,
                _ => true,
            };
            found(&|a| *a == Action::Retry { again })
        }
        "declare" => {
            let value = match arg(0) {
                Value::String(_) => {
                    let label = str_arg(&arg(0), "declare")?;
                    duel.declare_options()
                        .into_iter()
                        .find(|(_, l)| l.eq_ignore_ascii_case(&label))
                        .map(|(v, _)| v)
                        .ok_or_else(|| format!("nothing to declare is called {label:?}"))?
                }
                v => int(&v, "declare")? as u32,
            };
            found(&|a| *a == Action::Declare { value })
        }
        "pick" => {
            let card = ref_arg(&arg(0))?;
            found(&|a| *a == Action::Pick { card })
        }
        "choose" => {
            let refs = list(&arg(0), "choose", ref_arg)?;
            match duel.prompt().kind {
                PromptKind::ChooseTargets { source } => found(&|a| {
                    matches!(a, Action::Activate { source: s, targets } if *s == source && same_refs(&refs, targets))
                }),
                PromptKind::Pick { .. } => {
                    let [card] = refs[..] else { return Err("pick exactly one card".into()) };
                    found(&|a| *a == Action::Pick { card })
                }
                other => return Err(format!("nothing to choose now (prompt {})", kind_name(&other))),
            }
        }
        "act" => {
            let text = str_arg(&arg(0), "act")?;
            let a: Action = serde_json::from_str(&text).map_err(|e| format!("act: {e}"))?;
            found(&|x| *x == a)
        }
        other => return Err(format!("unknown action kind {other:?}")),
    };
    action.ok_or_else(|| {
        let shown: Vec<String> = args
            .iter()
            .map(|v| match v {
                Value::String(s) => format!("{:?}", s.to_string_lossy()),
                Value::Table(_) => match ref_arg(v) {
                    Ok(r) => describe_ref(duel, r),
                    Err(_) => lua_to_json(v).map(|j| j.to_string()).unwrap_or_else(|_| "{...}".into()),
                },
                other => format!("{other:?}"),
            })
            .collect();
        format!(
            "{kind}({}) is not a legal action for p{p} now ({:?} turn {}, prompt {})",
            shown.join(", "),
            duel.phase,
            duel.turn,
            kind_name(&duel.prompt().kind),
        )
    })
}

// ---- The script API -----------------------------------------------------

/// Run the scenario script at `path` with `host`.
pub fn run_file(db: &CardDb, path: &Path, host: &mut dyn Host, opts: &RunOptions) -> Report {
    let chunk = format!("@{}", path.display());
    let run = RefCell::new(Run {
        host,
        db: db.clone(),
        opts: opts.clone(),
        begun: false,
        meta: Meta::default(),
        steps: Vec::new(),
        events: Vec::new(),
        event_json: Vec::new(),
        events_read: 0,
        events_matched: 0,
        shots: 0,
        line: None,
        ai: None,
    });
    let outcome = match std::fs::read_to_string(path) {
        Ok(src) => execute(&run, &chunk, &src),
        Err(e) => Err((None, format!("can't read {}: {e}", path.display()))),
    };
    let mut run = run.into_inner();
    let failure = match outcome {
        Ok(()) if !run.begun => Some((None, "the script never called scenario{...}".to_string())),
        Ok(()) => None,
        Err(f) => Some(f),
    };
    let failure = failure.map(|(line, message)| {
        let mut f = Failure { line: line.or(run.line), message, legal: Vec::new(), shot: None };
        if run.begun {
            let duel = run.host.duel();
            f.legal = duel.legal_actions().iter().map(|a| describe_action(duel, a)).collect();
            run.shots += 1;
            f.shot = run.host.screenshot(run.shots, "FAIL", super::ShotAt::Settled).ok().flatten();
        }
        f
    });
    let status = match (failure.is_some(), run.meta.known_bug.is_some()) {
        (false, false) => Status::Pass,
        (true, false) => Status::Fail,
        (true, true) => Status::XFail,
        (false, true) => Status::XPass,
    };
    Report { file: path.to_path_buf(), meta: run.meta, status, failure, steps: run.steps }
}

/// The line and message of a Lua error.
fn split_error(e: &mlua::Error, chunk: &str) -> (Option<u32>, String) {
    let msg = match e {
        mlua::Error::CallbackError { cause, .. } => return split_error(cause, chunk),
        mlua::Error::RuntimeError(m) | mlua::Error::SyntaxError { message: m, .. } => m.clone(),
        other => other.to_string(),
    };
    // "path:12: message" from error()/assert in the script itself.
    let name = chunk.trim_start_matches('@');
    if let Some(rest) = msg.strip_prefix(name).and_then(|r| r.strip_prefix(':'))
        && let Some((line, text)) = rest.split_once(':')
        && let Ok(line) = line.parse()
    {
        return (Some(line), text.trim().to_string());
    }
    (None, msg)
}

fn execute(run: &RefCell<Run<'_>>, chunk: &str, src: &str) -> Result<(), (Option<u32>, String)> {
    let lua = Lua::new();
    let result = lua.scope(|scope| {
        let g = lua.globals();
        // Every API function notes the script line first.
        macro_rules! api {
            ($name:literal, |$lua:ident, $run:ident, $args:tt : $ty:ty| $body:expr) => {
                g.set(
                    $name,
                    scope.create_function(move |$lua: &Lua, $args: $ty| {
                        let mut guard = run.borrow_mut();
                        guard.line = script_line($lua, chunk);
                        let $run: &mut Run<'_> = &mut guard;
                        $body
                    })?,
                )?;
            };
        }

        api!("scenario", |_lua, r, t: Table| {
            if r.begun {
                return Err(err("scenario{...} may only be called once"));
            }
            let (setup, meta) = parse_setup(&r.db, &t).map_err(err)?;
            let duel = build(r.db.clone(), &setup).map_err(err)?;
            r.host.begin(duel, &meta).map_err(err)?;
            r.begun = true;
            r.meta = meta;
            let text = format!("turn {}, p{}'s {:?}", setup.turn, setup.active, setup.phase);
            r.log(StepKind::Setup, text, Vec::new(), None);
            Ok(())
        });

        // Single actions: summon("X"), activate("X", {targets}), attack(0, 1), ...
        for kind in [
            "summon", "set", "set_spell", "activate", "attack", "flip", "change_position", "pass", "next_phase", "battle_again", "call",
            "declare", "pick", "choose", "act", "retry",
        ] {
            g.set(
                kind,
                scope.create_function(move |lua: &Lua, args: MultiValue| {
                    let mut r = run.borrow_mut();
                    r.line = script_line(lua, chunk);
                    let args: Vec<Value> = args.into_iter().collect();
                    r.act(kind, &args)
                })?,
            )?;
        }
        api!("can", |_lua, r, args: MultiValue| {
            let mut args: Vec<Value> = args.into_iter().collect();
            if args.is_empty() {
                return Err(err("can(kind, ...): say which action"));
            }
            let kind = str_arg(&args.remove(0), "kind").map_err(err)?;
            Ok(resolve(r.duel()?, &kind, &args).is_ok())
        });

        api!("phase", |_lua, r, name: String| {
            let want = parse_phase(&name).map_err(err)?;
            let turn = r.duel()?.turn;
            for _ in 0..50 {
                let d = r.duel()?;
                if d.phase == want {
                    return Ok(());
                }
                if d.turn != turn || d.is_over() {
                    break;
                }
                let legal = d.legal_actions();
                let a = [Action::Pass, Action::NextPhase]
                    .into_iter()
                    .find(|a| legal.contains(a))
                    .ok_or_else(|| err(format!("phase({name}): stopped at a {} prompt", kind_name(&d.prompt().kind))))?;
                r.apply(a, "")?;
            }
            Err(err(format!("phase({name}): couldn't get there this turn")))
        });

        api!("end_turn", |_lua, r, (): ()| {
            let turn = r.duel()?.turn;
            for _ in 0..50 {
                let d = r.duel()?;
                if d.turn != turn || d.is_over() {
                    return Ok(());
                }
                let legal = d.legal_actions();
                let Some(a) = [Action::Pass, Action::EndTurn, Action::ToEndPhase, Action::NextPhase]
                    .into_iter()
                    .find(|a| legal.contains(a))
                else {
                    // A choice (a discard, a pick): the script makes it.
                    r.log(StepKind::Note, format!("end_turn stopped at a {} prompt", kind_name(&d.prompt().kind)), Vec::new(), None);
                    return Ok(());
                };
                r.apply(a, "")?;
            }
            Err(err("end_turn: the turn didn't end"))
        });

        api!("pass_until", |_lua, r, (player, kind): (Value, Option<String>)| {
            let player = player_arg(&player).map_err(err)?;
            for _ in 0..200 {
                let d = r.duel()?;
                let prompt = d.prompt();
                if d.is_over()
                    || (prompt.player == player && kind.as_ref().is_none_or(|k| kind_name(&prompt.kind).eq_ignore_ascii_case(k)))
                {
                    return Ok(());
                }
                if !d.legal_actions().contains(&Action::Pass) {
                    return Err(err(format!(
                        "pass_until({player}): p{} has a {} prompt that can't be passed",
                        prompt.player,
                        kind_name(&prompt.kind)
                    )));
                }
                r.apply(Action::Pass, "")?;
            }
            Err(err("pass_until: never got there"))
        });

        api!("ai_until", |_lua, r, player: Value| {
            let player = player_arg(&player).map_err(err)?;
            for _ in 0..500 {
                let d = r.duel()?;
                if d.is_over() || d.prompt().player == player {
                    return Ok(());
                }
                let legal = d.legal_actions();
                let duel = r.host.duel().clone();
                let a = r.rule_ai()?.choose(&duel, &legal);
                r.apply(a, "(AI) ")?;
            }
            Err(err("ai_until: the AI never handed over"))
        });

        api!("full_chain", |_lua, r, (player, on): (Value, bool)| {
            let player = player_arg(&player).map_err(err)?;
            r.duel()?;
            r.host.set_full_chain(player, on);
            Ok(())
        });

        api!("settle", |_lua, r, (): ()| {
            r.duel()?;
            r.host.settle();
            Ok(())
        });

        api!("shot", |_lua, r, (name, opts): (String, Option<Table>)| {
            r.duel()?;
            let (settle, ms) = match &opts {
                Some(t) => (t.get::<Option<bool>>("settle")?.unwrap_or(true), t.get::<Option<u64>>("ms")?),
                None => (true, None),
            };
            let at = match (settle, ms) {
                (true, _) => super::ShotAt::Settled,
                (false, Some(ms)) => super::ShotAt::After(std::time::Duration::from_millis(ms)),
                (false, None) => super::ShotAt::MID_EFFECT,
            };
            r.shots += 1;
            let path = r.host.screenshot(r.shots, &name, at).map_err(err)?;
            r.log(StepKind::Shot, name, Vec::new(), path);
            Ok(())
        });

        api!("note", |_lua, r, text: String| {
            r.log(StepKind::Note, text, Vec::new(), None);
            Ok(())
        });

        // expect(cond, msg [, text logged when it holds])
        api!("expect", |_lua, r, (ok, msg, ok_text): (Value, Option<String>, Option<String>)| {
            let ok = !matches!(ok, Value::Nil | Value::Boolean(false));
            let msg = msg.unwrap_or_else(|| "expectation".into());
            if !ok {
                return Err(err(msg));
            }
            r.log(StepKind::Expect, ok_text.unwrap_or(msg), Vec::new(), None);
            Ok(())
        });

        api!("expect_event", |_lua, r, spec: Value| {
            r.duel()?;
            let want = lua_to_json(&spec).map_err(err)?;
            let from = r.events_matched;
            match r.event_json[from..].iter().position(|e| event_matches(e, &want)) {
                Some(i) => {
                    r.events_matched = from + i + 1;
                    r.log(StepKind::Expect, format!("event {want}"), Vec::new(), None);
                    Ok(())
                }
                None => {
                    let duel = r.host.duel();
                    let seen: Vec<String> = r.events[from..].iter().map(|e| describe_event(duel, e)).collect();
                    Err(err(format!("no event matches {want}; events since the last match: [{}]", seen.join("; "))))
                }
            }
        });

        // ---- Queries ----
        api!("lp", |_lua, r, p: Value| Ok(r.duel()?.players[player_arg(&p).map_err(err)?].lp));
        api!("turn", |_lua, r, (): ()| Ok(r.duel()?.turn));
        api!("turn_player", |_lua, r, (): ()| Ok(r.duel()?.turn_player));
        api!("current_phase", |_lua, r, (): ()| Ok(format!("{:?}", r.duel()?.phase)));
        api!("legal", |_lua, r, (): ()| {
            let d = r.duel()?;
            Ok(d.legal_actions().iter().map(|a| describe_action(d, a)).collect::<Vec<_>>())
        });
        api!("prompt", |lua, r, (): ()| {
            let d = r.duel()?;
            let p = d.prompt();
            let t = lua.create_table()?;
            t.set("player", p.player)?;
            t.set("kind", kind_name(&p.kind))?;
            t.set("detail", format!("{:?}", p.kind))?;
            Ok(t)
        });
        api!("result", |lua, r, (): ()| {
            let Some(res) = r.duel()?.result else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            match res {
                DuelResult::Win { winner, reason } => {
                    t.set("winner", winner)?;
                    t.set("reason", format!("{reason:?}"))?;
                }
                DuelResult::Draw => t.set("draw", true)?,
            }
            Ok(Value::Table(t))
        });
        api!("card", |lua, r, at: Value| {
            let d = r.duel()?;
            let at = ref_arg(&at).map_err(err)?;
            let Some(id) = d.card_at(at) else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            t.set("id", id)?;
            t.set("name", name(d, id))?;
            if let Some(fc) = d.field_card(at) {
                t.set("pos", match fc.position {
                    Position::FaceUpAttack => "atk",
                    Position::FaceUpDefense => "def",
                    Position::FaceDownDefense => "set",
                })?;
                if at.loc == Location::Monster {
                    t.set("atk", d.atk(at))?;
                    t.set("def", d.def(at))?;
                }
            }
            Ok(Value::Table(t))
        });
        api!("_pile", |_lua, r, (p, which): (Value, String)| {
            let d = r.duel()?;
            let pl = &d.players[player_arg(&p).map_err(err)?];
            let ids = match which.as_str() {
                "hand" => &pl.hand,
                "grave" => &pl.graveyard,
                // Top card first, as scenarios write decks.
                "deck" => return Ok(pl.deck.iter().rev().map(|&id| name(d, id)).collect::<Vec<_>>()),
                "banished" => &pl.banished,
                "extra" => &pl.extra,
                other => return Err(err(format!("unknown pile {other:?}"))),
            };
            Ok(ids.iter().map(|&id| name(d, id)).collect::<Vec<_>>())
        });
        api!("events", |lua, r, (): ()| {
            r.duel()?;
            let from = r.events_read;
            r.events_read = r.event_json.len();
            let t = lua.create_table()?;
            for (i, e) in r.event_json[from..].iter().enumerate() {
                t.set(i + 1, json_to_lua(lua, e)?)?;
            }
            Ok(t)
        });
        api!("_ref", |lua, _r, (p, loc, idx): (Value, String, Value)| {
            let r = CardRef::new(player_arg(&p).map_err(err)?, parse_loc(&loc).map_err(err)?, usize_arg(&idx, "index").map_err(err)?);
            ref_value(lua, r)
        });

        lua.load(PRELUDE).set_name("@prelude.lua").exec()?;
        lua.load(src).set_name(chunk).exec()
    });
    result.map_err(|e| split_error(&e, chunk))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn events_match_by_subset() {
        let e = json!({"name": "Destroyed", "player": 1, "card": "Celtic Guardian", "battle": true});
        assert!(event_matches(&e, &json!({"name": "Destroyed"})));
        assert!(event_matches(&e, &json!({"name": "destroyed", "card": "celtic guardian", "player": 1})));
        assert!(!event_matches(&e, &json!({"name": "Destroyed", "player": 0})));
        assert!(!event_matches(&e, &json!({"name": "Destroyed", "zone": 2})));
    }

    #[test]
    fn errors_carry_the_script_line() {
        let chunk = "@scenarios/x.lua";
        let e = mlua::Error::RuntimeError("scenarios/x.lua:12: boom".into());
        assert_eq!(split_error(&e, chunk), (Some(12), "boom".to_string()));
        let e = mlua::Error::RuntimeError("plain".into());
        assert_eq!(split_error(&e, chunk), (None, "plain".to_string()));
    }
}
