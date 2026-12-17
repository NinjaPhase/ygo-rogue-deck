//! The HTML report of a scenario run: one self-contained page next to the
//! pictures (paths are relative, so the folder can be moved or zipped).

use std::path::{Path, PathBuf};

use duel_core::scenario::{Report, Status, StepKind};

/// About the run as a whole.
#[derive(Debug, Clone)]
pub struct RunInfo {
    /// `headless` or `headed`.
    pub mode: String,
    pub started: String,
    pub commit: Option<String>,
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// The current time, `2026-12-15 09:41 UTC`.
pub fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", rem / 3600, rem % 3600 / 60)
}

/// The short commit the repo is at, if git can say.
pub fn git_commit() -> Option<String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output()
        .ok()?;
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}

pub fn open_in_browser(page: &Path) {
    #[cfg(windows)]
    let r = std::process::Command::new("cmd").arg("/c").arg("start").arg("").arg(page).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(page).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(page).spawn();
    if let Err(e) = r {
        eprintln!("can't open {}: {e}", page.display());
    }
}

/// `shot` relative to `out`, with `/` (for `src`).
fn rel(out: &Path, shot: &Path) -> String {
    let p = shot.strip_prefix(out).unwrap_or(shot);
    p.to_string_lossy().replace('\\', "/")
}

fn order(s: Status) -> u8 {
    match s {
        Status::Fail => 0,
        Status::XPass => 1,
        Status::XFail => 2,
        Status::Pass => 3,
    }
}

fn img(out: &Path, shot: &Path, caption: &str) -> String {
    let src = escape(&rel(out, shot));
    let cap = escape(caption);
    format!(
        "<figure><img src=\"{src}\" alt=\"{cap}\" loading=\"lazy\" onclick=\"lb(this)\"><figcaption>{cap}</figcaption></figure>"
    )
}

fn scenario(out: &Path, r: &Report, idx: usize) -> String {
    let label = r.status.label();
    let file = r.file.to_string_lossy().replace('\\', "/");
    let name = if r.meta.name.is_empty() { file.clone() } else { r.meta.name.clone() };
    let mut h = format!(
        "<section class=\"sc {label}\" id=\"s{idx}\"><div class=\"head\"><span class=\"badge {label}\">{label}</span><h2>{}</h2><code>{}</code></div>",
        escape(&name),
        escape(&file)
    );
    if !r.meta.desc.is_empty() {
        h += &format!("<p class=\"desc\">{}</p>", escape(&r.meta.desc));
    }
    if let Some(bug) = &r.meta.known_bug {
        let note = if r.status == Status::XPass { "Known bug no longer happens (remove the mark): " } else { "Known bug: " };
        h += &format!("<p class=\"bug\">{note}{}</p>", escape(bug));
    }
    if let Some(f) = &r.failure {
        let at = f.line.map(|l| format!("{file}:{l}")).unwrap_or_else(|| file.clone());
        h += &format!("<div class=\"fail\"><div><b>Stopped at <code>{}</code></b></div><pre>{}</pre>", escape(&at), escape(&f.message));
        if let Some(shot) = &f.shot {
            h += &format!("<div class=\"shots\">{}</div>", img(out, shot, "at the failure"));
        }
        if !f.legal.is_empty() {
            h += &format!("<details><summary>Legal actions then ({})</summary><ul>", f.legal.len());
            for l in &f.legal {
                h += &format!("<li>{}</li>", escape(l));
            }
            h += "</ul></details>";
        }
        h += "</div>";
    }
    let shots: Vec<_> = r.steps.iter().filter_map(|s| s.shot.as_ref().map(|p| (p, &s.text))).collect();
    if !shots.is_empty() {
        h += "<div class=\"shots\">";
        for (p, text) in shots {
            h += &img(out, p, text);
        }
        h += "</div>";
    }
    let open = if r.status.is_bad() || r.failure.is_some() { " open" } else { "" };
    h += &format!(
        "<details class=\"steps\"{open}><summary>Steps ({})</summary><table><tr><th>line</th><th></th><th>what</th><th>LP p0 / p1</th></tr>",
        r.steps.len()
    );
    for s in &r.steps {
        let line = s.line.map(|l| l.to_string()).unwrap_or_default();
        let kind = s.kind.label();
        let mut what = escape(&s.text);
        if !s.events.is_empty() {
            what += "<ul class=\"ev\">";
            for e in &s.events {
                what += &format!("<li>{}</li>", escape(e));
            }
            what += "</ul>";
        }
        if let Some(p) = &s.shot {
            what += &format!("<img class=\"thumb\" src=\"{}\" alt=\"\" loading=\"lazy\" onclick=\"lb(this)\">", escape(&rel(out, p)));
        }
        let ok = if s.kind == StepKind::Expect { " ok" } else { "" };
        h += &format!(
            "<tr class=\"{kind}\"><td class=\"ln\">{line}</td><td><span class=\"k{ok}\">{kind}</span></td><td>{what}</td><td class=\"lp\">{} / {}</td></tr>",
            s.lp[0], s.lp[1]
        );
    }
    h += "</table></details></section>";
    h
}

const STYLE: &str = r#"
:root{--bg:#f6f7f9;--card:#fff;--ink:#1d2330;--mute:#677086;--line:#e3e6ec;
--pass:#1f8a4c;--fail:#c8322f;--xfail:#b7791f;--xpass:#7b4bc4}
*{box-sizing:border-box}body{margin:0;font:14px/1.45 system-ui,-apple-system,Segoe UI,sans-serif;background:var(--bg);color:var(--ink)}
header{position:sticky;top:0;z-index:2;background:var(--card);border-bottom:1px solid var(--line);padding:14px 24px}
h1{margin:0 0 4px;font-size:20px}.meta{color:var(--mute)}
.filters{margin-top:10px;display:flex;gap:6px;flex-wrap:wrap}
.filters button{border:1px solid var(--line);background:var(--bg);border-radius:999px;padding:4px 12px;cursor:pointer;font:inherit}
.filters button.on{background:var(--ink);color:#fff;border-color:var(--ink)}
main{padding:20px 24px;display:flex;flex-direction:column;gap:16px;max-width:1400px}
.sc{background:var(--card);border:1px solid var(--line);border-left:5px solid var(--pass);border-radius:8px;padding:14px 18px}
.sc.FAIL{border-left-color:var(--fail)}.sc.XFAIL{border-left-color:var(--xfail)}.sc.XPASS{border-left-color:var(--xpass)}
.head{display:flex;align-items:baseline;gap:10px;flex-wrap:wrap}.head h2{margin:0;font-size:16px}.head code{color:var(--mute)}
.badge{font-weight:700;font-size:12px;color:#fff;border-radius:4px;padding:1px 7px;background:var(--pass)}
.badge.FAIL{background:var(--fail)}.badge.XFAIL{background:var(--xfail)}.badge.XPASS{background:var(--xpass)}
.desc{margin:6px 0;color:var(--mute)}.bug{margin:6px 0;color:var(--xfail);font-weight:600}
.fail{margin:8px 0;padding:10px;border-radius:6px;background:#fdf0ef;border:1px solid #f3c9c7}
.fail pre{margin:6px 0;white-space:pre-wrap;font-size:13px}
.shots{display:flex;gap:10px;overflow-x:auto;padding:8px 0}
figure{margin:0;flex:0 0 auto}figure img{width:256px;height:160px;object-fit:cover;border-radius:4px;border:1px solid var(--line);cursor:zoom-in;display:block}
figcaption{font-size:12px;color:var(--mute);max-width:256px}
details.steps summary{cursor:pointer;color:var(--mute);margin-top:4px}
table{border-collapse:collapse;width:100%;margin-top:6px;font-size:13px}
th{text-align:left;color:var(--mute);font-weight:500;border-bottom:1px solid var(--line);padding:4px 6px}
td{border-bottom:1px solid var(--line);padding:4px 6px;vertical-align:top}
td.ln,td.lp{color:var(--mute);white-space:nowrap;font-variant-numeric:tabular-nums}
.k{font-size:11px;border-radius:3px;padding:0 5px;background:var(--bg);border:1px solid var(--line)}.k.ok{color:var(--pass)}
ul.ev{margin:2px 0 0;padding-left:18px;color:var(--mute);font-size:12px}
img.thumb{display:block;width:160px;margin-top:4px;border-radius:3px;border:1px solid var(--line);cursor:zoom-in}
#lb{display:none;position:fixed;inset:0;background:rgba(10,12,18,.88);z-index:9;align-items:center;justify-content:center;cursor:zoom-out}
#lb.on{display:flex}#lb img{max-width:96vw;max-height:92vh;box-shadow:0 8px 40px #000}
#lb p{position:fixed;bottom:12px;left:0;right:0;text-align:center;color:#fff;margin:0}
"#;

const SCRIPT: &str = r#"
function lb(i){const b=document.getElementById('lb');b.querySelector('img').src=i.src;b.querySelector('p').textContent=i.alt||'';b.classList.add('on')}
document.getElementById('lb').onclick=function(){this.classList.remove('on')};
document.addEventListener('keydown',e=>{if(e.key==='Escape')document.getElementById('lb').classList.remove('on')});
document.querySelectorAll('.filters button').forEach(b=>b.onclick=()=>{
  document.querySelectorAll('.filters button').forEach(x=>x.classList.toggle('on',x===b));
  const f=b.dataset.f;document.querySelectorAll('.sc').forEach(s=>s.style.display=(f==='all'||s.classList.contains(f))?'':'none')});
"#;

/// The report page for `reports`.
pub fn render(out: &Path, reports: &[Report], info: &RunInfo) -> String {
    let count = |s: Status| reports.iter().filter(|r| r.status == s).count();
    let mut sorted: Vec<&Report> = reports.iter().collect();
    sorted.sort_by_key(|r| order(r.status));
    let mut filters = format!("<button data-f=\"all\" class=\"on\">All {}</button>", reports.len());
    for s in [Status::Fail, Status::XPass, Status::XFail, Status::Pass] {
        let n = count(s);
        if n > 0 {
            filters += &format!("<button data-f=\"{0}\">{0} {n}</button>", s.label());
        }
    }
    let commit = info.commit.as_ref().map(|c| format!(" \u{B7} commit {}", escape(c))).unwrap_or_default();
    let mut body = String::new();
    for (i, r) in sorted.iter().enumerate() {
        body += &scenario(out, r, i);
    }
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>Scenario report</title><style>{STYLE}</style></head><body>\
<header><h1>Scenario report</h1><div class=\"meta\">{} run \u{B7} {}{commit} \u{B7} {} pass, {} fail, {} known bug, {} known bug gone</div>\
<div class=\"filters\">{filters}</div></header><main>{body}</main>\
<div id=\"lb\"><img alt=\"\"><p></p></div><script>{SCRIPT}</script></body></html>",
        escape(&info.mode),
        escape(&info.started),
        count(Status::Pass),
        count(Status::Fail),
        count(Status::XFail),
        count(Status::XPass),
    )
}

/// Write `out/report.html`; returns its path.
pub fn write(out: &Path, reports: &[Report], info: &RunInfo) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(out)?;
    let page = out.join("report.html");
    std::fs::write(&page, render(out, reports, info))?;
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::scenario::{Failure, Meta, StepLog};

    fn step(kind: StepKind, text: &str, shot: Option<&str>) -> StepLog {
        StepLog {
            line: Some(3),
            kind,
            text: text.into(),
            events: vec!["Destroyed p1 Celtic Guardian".into()],
            lp: [8000, 7200],
            shot: shot.map(|s| PathBuf::from("out").join(s)),
        }
    }

    fn report(name: &str, status: Status, failure: Option<Failure>, known_bug: Option<&str>) -> Report {
        Report {
            file: PathBuf::from(format!("scenarios/{name}.lua")),
            meta: Meta { name: name.into(), desc: "a <desc> & more".into(), known_bug: known_bug.map(String::from), shadow: false },
            status,
            failure,
            steps: vec![step(StepKind::Act, "attack <0>", None), step(StepKind::Shot, "after", Some("x/01-after.png"))],
        }
    }

    #[test]
    fn report_shows_status_escaped_text_and_relative_pictures() {
        let fail = Failure {
            line: Some(7),
            message: "expected <6> & got 7".into(),
            legal: vec!["next phase".into()],
            shot: Some(PathBuf::from("out/y/02-fail.png")),
        };
        let reports = [
            report("passing", Status::Pass, None, None),
            report("failing", Status::Fail, Some(fail), None),
            report("buggy", Status::XFail, None, Some("Pot <bug>")),
        ];
        let info = RunInfo { mode: "headless".into(), started: "2026-12-15 09:41 UTC".into(), commit: Some("abc123".into()) };
        let html = render(Path::new("out"), &reports, &info);
        assert!(html.contains("1 pass, 1 fail, 1 known bug, 0 known bug gone"));
        assert!(html.contains("<span class=\"badge FAIL\">FAIL</span><h2>failing</h2>"));
        assert!(html.find("<h2>failing").unwrap() < html.find("<h2>passing").unwrap(), "failures first");
        assert!(html.contains("expected &lt;6&gt; &amp; got 7"));
        assert!(html.contains("scenarios/failing.lua:7"));
        assert!(html.contains("a &lt;desc&gt; &amp; more"));
        assert!(html.contains("Known bug: Pot &lt;bug&gt;"));
        assert!(html.contains("src=\"x/01-after.png\""));
        assert!(html.contains("src=\"y/02-fail.png\""));
        assert!(!html.contains("attack <0>"));
        assert!(html.contains("commit abc123"));
    }

    #[test]
    fn dates_are_utc_calendar_dates() {
        let s = now_utc();
        assert_eq!(s.len(), "2026-12-15 09:41 UTC".len(), "{s}");
        assert!(s.starts_with("20"));
    }
}
