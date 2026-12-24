//! `saves/settings.txt`: one `key=value` per line. The UI's settings and
//! telemetry (`log::Telemetry`) share it; each writes only its own keys
//! and keeps every other line.

use std::path::Path;
use std::sync::Mutex;

/// Writes in this process take turns (the log upload thread saves a new
/// telemetry token while the UI may save its settings).
static WRITING: Mutex<()> = Mutex::new(());

/// The file's `key=value` pairs, trimmed, in order; none when it is missing.
pub fn read(path: &Path) -> Vec<(String, String)> {
    crate::plat::fs::read_to_string(path).map(|t| parse(&t)).unwrap_or_default()
}

pub fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

/// Set each of `pairs` in the file (`None`: remove the key), keeping every
/// other line as it is. New keys go at the end.
pub fn update(path: &Path, pairs: &[(&str, Option<String>)]) -> std::io::Result<()> {
    let _turn = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let old = crate::plat::fs::read_to_string(path).unwrap_or_default();
    let mut done = vec![false; pairs.len()];
    let mut out = String::new();
    for line in old.lines() {
        let key = line.split_once('=').map(|(k, _)| k.trim());
        match key.and_then(|k| pairs.iter().position(|(p, _)| *p == k)) {
            Some(i) => {
                // The first line of a key takes its new value; repeats go.
                if !done[i] {
                    done[i] = true;
                    if let Some(v) = &pairs[i].1 {
                        out += &format!("{}={v}\n", pairs[i].0);
                    }
                }
            }
            None => {
                out += line;
                out.push('\n');
            }
        }
    }
    for (i, (k, v)) in pairs.iter().enumerate() {
        if let (false, Some(v)) = (done[i], v) {
            out += &format!("{k}={v}\n");
        }
    }
    if let Some(dir) = path.parent() {
        crate::plat::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("txt.tmp");
    crate::plat::fs::write(&tmp, out)?;
    crate::plat::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_keeps_other_keys() {
        let dir = std::env::temp_dir().join(format!("duel-settings-{}", crate::log::new_id()));
        let path = dir.join("settings.txt");
        update(&path, &[("music", Some("3".into())), ("crt", Some("on".into()))]).unwrap();
        update(&path, &[("player_id", Some("x".into())), ("music", Some("5".into()))]).unwrap();
        update(&path, &[("crt", None)]).unwrap();
        let kv = read(&path);
        assert_eq!(kv, vec![("music".into(), "5".into()), ("player_id".into(), "x".into())]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
