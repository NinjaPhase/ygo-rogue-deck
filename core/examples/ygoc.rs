//! ygoc: the YGOScript compiler.
//!
//! ```text
//! cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
//! cargo run -p duel_core --example ygoc -- --disasm legendary_sword
//! ```
//!
//! Compiles every `.ygo` file under the source folder into `cards.dat` and
//! `cards.idx` in the output folder; card names (`legendary_sword`) are
//! looked up in `cards.db` there (`--db` for another). It then marks in
//! that database which cards are `unimplemented`: ones that need a script
//! (any but a Normal Monster or a Token) and have none. `--disasm <card>`
//! prints a compiled card's bytecode instead.

use std::path::PathBuf;
use std::process::ExitCode;

use duel_core::card::CardDb;
use duel_core::script::{self, Idents};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut src = PathBuf::from("core/scripts");
    let mut out = PathBuf::from("assets/data/cards");
    let mut db_path = None;
    let mut disasm = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "-o" => out = args.next().map(PathBuf::from).unwrap_or(out),
            "--db" => db_path = args.next().map(PathBuf::from),
            "--disasm" => disasm = args.next(),
            "-h" | "--help" => {
                eprintln!("usage: ygoc [<scripts dir>] [-o <out dir>] [--db <cards.db>] [--disasm <card>]");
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
        let result = script::file::DatFile::read(dat, idx, script::file::game_version())
            .and_then(|f| {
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
    let (dat, idx) = match script::compile_sources(&sources, &idents) {
        Ok(files) => files,
        Err(errors) => {
            for e in &errors {
                eprintln!("{}/{e}", src.display());
            }
            eprintln!("ygoc: {} error(s)", errors.len());
            return ExitCode::FAILURE;
        }
    };
    for (name, bytes) in [("cards.dat", &dat), ("cards.idx", &idx)] {
        if let Err(e) = std::fs::write(out.join(name), bytes) {
            eprintln!("ygoc: {}: {e}", out.join(name).display());
            return ExitCode::FAILURE;
        }
    }
    // Which cards the game can't play as printed yet.
    if let Err(e) = db.load_scripts(dat.clone(), idx.clone()) {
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
    ExitCode::SUCCESS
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
