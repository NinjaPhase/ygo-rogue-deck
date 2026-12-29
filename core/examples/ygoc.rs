//! ygoc: the YGOScript compiler.
//!
//! ```text
//! cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
//! cargo run -p duel_core --example ygoc -- --disasm legendary_sword
//! cargo run -p duel_core --example ygoc -- --check VOL6
//! cargo run -p duel_core --example ygoc -- --check my_list.txt
//! cargo run -p duel_core --example ygoc -- --check "Sangan, Polymerization"
//! ```
//!
//! Compiles every `.ygo` file under the source folder into `cards.dat` and
//! `cards.idx` in the output folder, and its `relic`, `sigil` and `curse`
//! blocks (the modes' own) into `sigils.dat` and `sigils.idx`, named by their ids in
//! `assets/data/rogue` (`--rogue` for another); card names (`legendary_sword`) are
//! looked up in `cards.db` there (`--db` for another). It then marks in
//! that database which cards are `unimplemented`: ones that need a script
//! (any but a Normal Monster or a Token) and have none. `--disasm <card>`
//! prints a compiled card's bytecode instead (`--disasm all`: every card's);
//! a sigil's or curse's id works too (`--disasm warrior_blade`, and
//! `frailty+` for a curse's amplified version).
//!
//! `--check <list>` compiles nothing: for each card of a set (its code in
//! `cards.db`'s `set_cards`, `VOL6`), of a file (one card a line: its
//! name, script name or id; `#` starts a comment) or of names joined with
//! `,`, it says whether the card needs nothing (a Normal Monster), is
//! scripted already (where: a reprint isn't scripted again) or needs a
//! script. A card listed twice, or a name no card has, is flagged.
//! `--check relics` and `--check curses` list Rogue Mode's: what each does
//! in a Duel is scripted already, still needs a script, or is nothing.
//! `--check sigils` lists Spirit Mode's (`assets/data/spirit`, beside
//! `--rogue`'s folder), whose scripts go in the same `sigils.dat`.

use std::path::PathBuf;
use std::process::ExitCode;

use duel_core::card::CardDb;
use duel_core::rogue::RogueData;
use duel_core::script::{self, Idents};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut src = PathBuf::from("core/scripts");
    let mut out = PathBuf::from("assets/data/cards");
    let mut db_path = None;
    let mut rogue = PathBuf::from("assets/data/rogue");
    let mut disasm = None;
    let mut check = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "-o" => out = args.next().map(PathBuf::from).unwrap_or(out),
            "--db" => db_path = args.next().map(PathBuf::from),
            "--rogue" => rogue = args.next().map(PathBuf::from).unwrap_or(rogue),
            "--disasm" => disasm = args.next(),
            "--check" => check = args.next(),
            "-h" | "--help" => {
                eprintln!("usage: ygoc [<scripts dir>] [-o <out dir>] [--db <cards.db>] [--rogue <rogue data dir>] [--disasm <card | relic | sigil> | --check <set code | file | names | relics | curses | sigils>]");
                return ExitCode::SUCCESS;
            }
            _ => src = PathBuf::from(a),
        }
    }
    let db_path = db_path.unwrap_or_else(|| out.join("cards.db"));
    let mut db = match CardDb::load_cards(&db_path) {
        Ok(db) => db,
        Err(e) => {
            eprintln!("ygoc: {}: {e}", db_path.display());
            return ExitCode::FAILURE;
        }
    };
    let idents = Idents::from_db(&db);
    if let Some(card) = disasm {
        let read = |n: &str| std::fs::read(out.join(n));
        let (Ok(dat), Ok(idx)) = (read("cards.dat"), read("cards.idx")) else {
            eprintln!("ygoc: no cards.dat / cards.idx in {}", out.display());
            return ExitCode::FAILURE;
        };
        // A sigil or curse, unless a card has that name.
        if card != "all" && card.parse::<u32>().is_err() && idents.code(&card).is_err()
            && let (Ok(dat), Ok(idx)) = (read("sigils.dat"), read("sigils.idx"))
            && let Ok(f) = script::file::SigilFile::read(dat, idx, script::file::game_version())
            && f.entry(&card).is_some()
        {
            return match script::disasm::disasm_sigil(&f, &card, &idents) {
                Ok(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ygoc: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        let result = script::file::DatFile::read(dat, idx, script::file::game_version()).and_then(|f| {
            // Every card, in code order (to compare two builds).
            if card == "all" {
                let mut codes = f.codes();
                codes.sort_unstable();
                return codes.into_iter().map(|code| script::disasm::disasm(&f, code, &idents)).collect::<Result<Vec<_>, _>>().map(|v| v.join("\n"));
            }
            let code = card.parse::<u32>().or_else(|_| idents.code(&card))?;
            script::disasm::disasm(&f, code, &idents)
        });
        return match result {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ygoc: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let sources = match script::read_sources(&src) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ygoc: {}: {e}", src.display());
            return ExitCode::FAILURE;
        }
    };
    let data = match RogueData::load(&rogue) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("ygoc: {}: {e}", rogue.display());
            return ExitCode::FAILURE;
        }
    };
    // Spirit Mode's, beside it.
    let spirit = rogue.with_file_name("spirit");
    let spirit_data = match RogueData::load_spirit(&rogue, &spirit) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("ygoc: {}: {e}", spirit.display());
            return ExitCode::FAILURE;
        }
    };
    let ids = data.script_ids_with(&spirit_data);
    if let Some("sigils" | "spirit") = check.as_deref() {
        check_sigils("sigils", &spirit_data, &sources);
        return ExitCode::SUCCESS;
    }
    if let Some(kind @ ("relics" | "curses")) = check.as_deref() {
        check_sigils(kind, &data, &sources);
        return ExitCode::SUCCESS;
    }
    if let Some(list) = check {
        return match check_list(&list, &db_path, &db, &idents, &sources) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("ygoc: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let compiled = match script::compile_all(&sources, &idents, &ids) {
        Ok(files) => files,
        Err(errors) => {
            for e in &errors {
                eprintln!("{}/{e}", src.display());
            }
            eprintln!("ygoc: {} error(s)", errors.len());
            return ExitCode::FAILURE;
        }
    };
    let ((dat, idx), (sigil_dat, sigil_idx)) = (compiled.cards, compiled.sigils);
    for (name, bytes) in [("cards.dat", &dat), ("cards.idx", &idx), ("sigils.dat", &sigil_dat), ("sigils.idx", &sigil_idx)] {
        if let Err(e) = std::fs::write(out.join(name), bytes) {
            eprintln!("ygoc: {}: {e}", out.join(name).display());
            return ExitCode::FAILURE;
        }
    }
    // Which cards the game can't play as printed yet.
    if let Err(e) = db.load_scripts(dat.clone(), idx.clone()).and_then(|()| db.load_sigils(sigil_dat.clone(), sigil_idx)) {
        eprintln!("ygoc: {e}");
        return ExitCode::FAILURE;
    }
    let missing: Vec<u32> =
        db.ids().into_iter().filter(|&id| db.get(id).is_some_and(|c| c.needs_script()) && db.script(id).is_none()).collect();
    if let Err(e) = mark_unimplemented(&db_path, &missing) {
        eprintln!("ygoc: {}: {e}", db_path.display());
        return ExitCode::FAILURE;
    }
    let count = (idx.len() - 16) / 12;
    println!("ygoc: {count} card(s) from {} file(s) → {} ({} bytes)", sources.len(), out.join("cards.dat").display(), dat.len());
    println!("ygoc: {} card(s) unimplemented (no script)", missing.len());
    println!(
        "ygoc: {} relic(s) and sigil(s), {} curse(s) → {} ({} bytes)",
        data.sigils.iter().chain(&spirit_data.sigils).filter(|s| db.sigil_scripted(&s.id)).count(),
        data.curses.iter().filter(|c| db.sigil_scripted(&c.id)).count(),
        out.join("sigils.dat").display(),
        sigil_dat.len()
    );
    ExitCode::SUCCESS
}

/// `--check relics`, `--check curses`, `--check sigils`: each one and what it needs, then a
/// count.
fn check_sigils(kind: &str, data: &RogueData, sources: &[(String, String)]) {
    let at = script::sigils_scripted_at(sources);
    // (id, name, whether it does something in a Duel).
    let rows: Vec<(&str, &str, bool)> = if kind == "curses" {
        data.curses.iter().map(|c| (c.id.as_str(), c.name.as_str(), c.duel_half() || c.amplified_duel_half())).collect()
    } else {
        data.sigils.iter().map(|s| (s.id.as_str(), s.name.as_str(), s.duel_half())).collect()
    };
    let (mut nothing, mut done, mut todo) = (0, 0, 0);
    for (id, name, duels) in &rows {
        let what = match at.get(*id) {
            Some((f, l)) => {
                done += 1;
                format!("ok scripted at {f}:{l}")
            }
            None if *duels => {
                todo += 1;
                "!! needs a script".to_string()
            }
            None => {
                nothing += 1;
                "-- nothing to script (the run does it all)".to_string()
            }
        };
        println!("{id:<28} {name:<34} {what}");
    }
    println!("ygoc: {} {kind}: {todo} need a script, {done} scripted already, {nothing} need nothing", rows.len());
}

/// `--check`: each card of `list` (a set code, a file or names joined with
/// `,`) and what it needs, then a count.
fn check_list(list: &str, db_path: &std::path::Path, db: &CardDb, idents: &Idents, sources: &[(String, String)]) -> Result<(), String> {
    // (label, the card if found, what was asked for).
    let mut rows: Vec<(String, Option<u32>, String)> = Vec::new();
    let conn = rusqlite::Connection::open(db_path).map_err(|e| e.to_string())?;
    let in_set: Vec<(String, u32)> = conn
        .prepare("SELECT number, card_id FROM set_cards WHERE set_code = ?1 COLLATE NOCASE ORDER BY number")
        .and_then(|mut q| q.query_map([list], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?)))?.collect::<Result<Vec<_>, _>>())
        .map_err(|e| e.to_string())?;
    if !in_set.is_empty() {
        rows.extend(in_set.into_iter().map(|(n, id)| (n, Some(id), id.to_string())));
    } else {
        let text = match std::fs::read_to_string(list) {
            Ok(t) => t,
            Err(_) if list.contains(',') || !std::path::Path::new(list).exists() => list.replace(',', "\n"),
            Err(e) => return Err(format!("{list}: {e}")),
        };
        for line in text.lines() {
            let item = line.split('#').next().unwrap_or("").trim();
            if item.is_empty() {
                continue;
            }
            let id = item
                .parse::<u32>()
                .ok()
                .filter(|id| db.get(*id).is_some())
                .or_else(|| idents.code(item).ok())
                .or_else(|| idents.code(&script::card_ident(item)).ok());
            rows.push((String::new(), id, item.to_string()));
        }
        if rows.is_empty() {
            return Err(format!("`{list}` is no set code in set_cards, and lists no cards"));
        }
    }
    let at = script::scripted_at(sources, idents);
    let width = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    let (mut nothing, mut done, mut todo, mut bad) = (0, 0, 0, 0);
    let mut seen: Vec<u32> = Vec::new();
    for (label, id, asked) in &rows {
        let Some(id) = *id else {
            bad += 1;
            println!("{label:width$}  {asked:<34} ?? no card has this name");
            continue;
        };
        let name = db.get(id).map_or(String::new(), |c| c.name.clone());
        let twice = if seen.contains(&id) { "  (listed twice)" } else { "" };
        seen.push(id);
        let what = match (db.get(id).is_some_and(|c| c.needs_script()), at.get(&id)) {
            (false, _) => {
                nothing += 1;
                "-- nothing to script (a Normal Monster or Token)".to_string()
            }
            (true, Some((f, l))) => {
                done += 1;
                format!("ok scripted at {f}:{l} (don't script it again)")
            }
            (true, None) => {
                todo += 1;
                "!! needs a script".to_string()
            }
        };
        println!("{label:width$}  {name:<34} {what}{twice}");
    }
    println!(
        "ygoc: {} card(s): {todo} need a script, {done} scripted already, {nothing} need nothing{}",
        rows.len(),
        if bad > 0 { format!(", {bad} not found") } else { String::new() }
    );
    Ok(())
}

/// Set the database's `unimplemented` column: 1 for the cards in `ids`, 0
/// for the rest (only the rows that change are written).
fn mark_unimplemented(db_path: &std::path::Path, ids: &[u32]) -> rusqlite::Result<()> {
    let mut conn = rusqlite::Connection::open(db_path)?;
    let tx = conn.transaction()?;
    tx.execute("CREATE TEMP TABLE missing (id INTEGER PRIMARY KEY)", [])?;
    {
        let mut put = tx.prepare("INSERT INTO missing (id) VALUES (?1)")?;
        for id in ids {
            put.execute([id])?;
        }
    }
    tx.execute(
        "UPDATE cards SET unimplemented = (id IN (SELECT id FROM missing))
         WHERE unimplemented != (id IN (SELECT id FROM missing))",
        [],
    )?;
    tx.execute("DROP TABLE missing", [])?;
    tx.commit()
}
