//! Duel logs as web pages.
//!
//! ```text
//! cargo run -p duel_core --example duel_log -- <log.jsonl | folder> [--open]
//! ```
//!
//! A file becomes `<log>.html` next to it; a folder gets a page per log
//! and `summary.html` (totals, how the AI's rules fared, every duel).

use std::path::PathBuf;

use duel_core::log;

fn main() {
    let mut path = None;
    let mut open = false;
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--open" => open = true,
            _ if path.is_none() => path = Some(PathBuf::from(a)),
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let Some(path) = path else {
        eprintln!("usage: duel_log <log.jsonl | folder> [--open]");
        std::process::exit(2);
    };
    let page = if path.is_dir() {
        log::write_folder_pages(&path).map(|(p, s)| {
            println!("{} duel(s), {} finished", s.duels, s.finished);
            p
        })
    } else {
        log::write_duel_page(&path)
    };
    match page {
        Ok(p) => {
            println!("{}", p.display());
            if open {
                open_in_browser(&p);
            }
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            std::process::exit(1);
        }
    }
}

fn open_in_browser(p: &std::path::Path) {
    let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    #[cfg(windows)]
    let r = std::process::Command::new("cmd").args(["/c", "start", ""]).arg(&p).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&p).spawn();
    if let Err(e) = r {
        eprintln!("could not open a browser: {e}");
    }
}
