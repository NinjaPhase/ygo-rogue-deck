//! What went wrong with sending, for whoever looks: never the player's
//! concern, and never in the way of a duel. Nothing here can fail.

use std::path::PathBuf;
use std::sync::Mutex;

/// The most the file may grow to before it is begun again.
#[cfg(not(target_family = "wasm"))]
const MOST: u64 = 256 * 1024;

#[derive(Default)]
struct To {
    file: Option<PathBuf>,
    /// The last thing written: the same again isn't.
    last: String,
}

static TO: Mutex<To> = Mutex::new(To { file: None, last: String::new() });

/// Write it to `file` too (a release for Windows has no console).
pub fn trouble_to(file: PathBuf) {
    TO.lock().unwrap_or_else(|e| e.into_inner()).file = Some(file);
}

/// Note `text`, on stderr (a page's console) and in the file, if there is one.
pub fn trouble(text: &str) {
    TO.lock().unwrap_or_else(|e| e.into_inner()).note(text);
}

impl To {
    fn note(&mut self, text: &str) {
        if self.last == text {
            return;
        }
        self.last = text.to_string();
        #[cfg(target_family = "wasm")]
        web_sys::console::log_1(&format!("[telemetry] {text}").into());
        #[cfg(not(target_family = "wasm"))]
        {
            use std::io::Write;
            // (`eprintln!` would panic if it couldn't.)
            let _ = writeln!(std::io::stderr(), "[telemetry] {text}");
            let Some(file) = &self.file else { return };
            if let Some(dir) = file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let full = std::fs::metadata(file).is_ok_and(|m| m.len() > MOST);
            let open = std::fs::OpenOptions::new().create(true).write(true).append(!full).truncate(full).open(file);
            if let Ok(mut f) = open {
                let _ = writeln!(f, "{} {text}", super::utc_now());
            }
        }
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;

    #[test]
    fn it_is_noted_once_and_a_file_it_cannot_write_is_no_trouble() {
        let dir = std::env::temp_dir().join(format!("duel-trouble-{}", crate::log::new_id()));
        let file = dir.join("logs/telemetry.log");
        let mut to = To { file: Some(file.clone()), last: String::new() };
        for t in ["no server", "no server", "refused"] {
            to.note(t);
        }
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!((text.matches("no server").count(), text.matches("refused").count()), (1, 1), "{text}");
        // A folder in its place.
        to.file = Some(dir.clone());
        to.note("nowhere to put this");
        let _ = std::fs::remove_dir_all(dir);
    }
}
