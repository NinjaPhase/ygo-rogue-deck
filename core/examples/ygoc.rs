//! ygoc: the YGOScript compiler.
//!
//! ```text
//! cargo run -p duel_core --example ygoc -- core/scripts -o assets/data/cards
//! cargo run -p duel_core --example ygoc -- --disasm legendary_sword
//! ```
//!
//! Compiles every `.ygo` file under the source folder into `cards.dat` and
//! `cards.idx` in the output folder; card names (`legendary_sword`) are
//! looked up in `cards.db` there (`--db` for another). `--disasm <card>`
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
    let db = match CardDb::load(&db_path) {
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
    let count = (idx.len() - 16) / 12;
    println!("ygoc: {count} card(s) from {} file(s) → {} ({} bytes)", sources.len(), out.join("cards.dat").display(), dat.len());
    ExitCode::SUCCESS
}
