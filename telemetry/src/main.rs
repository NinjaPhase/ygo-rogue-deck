//! `duel_telemetry`: the duel log server.
//!
//! Environment:
//! - `BOOTSTRAP_TOKEN`, `READ_TOKEN` (required, at least 24 characters, not
//!   the same) and `JWT_SECRET` (required, at least 32 characters): see the
//!   crate docs. `*_FILE` variants read them from a file (Docker secrets).
//! - `TOKEN_TTL_DAYS` (how long an app token lasts, default 30).
//! - `BIND` (default `0.0.0.0:8080`), `DB_PATH` (default `/data/duels.db`),
//!   `INGEST_PER_MINUTE` (default 120), `TOKENS_PER_MINUTE` (default 60).

use duel_telemetry::{AppState, Config, app, db, live};

fn secret(name: &str, min: usize) -> Result<String, String> {
    let value = match std::env::var(format!("{name}_FILE")) {
        Ok(path) => std::fs::read_to_string(&path).map_err(|e| format!("{name}_FILE {path}: {e}"))?,
        Err(_) => std::env::var(name).map_err(|_| format!("{name} is not set"))?,
    };
    let value = value.trim().to_string();
    if value.len() < min {
        return Err(format!("{name} must be at least {min} characters"));
    }
    Ok(value)
}

fn config() -> Result<(Config, String, String), String> {
    let bootstrap_token = secret("BOOTSTRAP_TOKEN", 24)?;
    let read_token = secret("READ_TOKEN", 24)?;
    let jwt_secret = secret("JWT_SECRET", 32)?;
    if bootstrap_token == read_token || jwt_secret == read_token || jwt_secret == bootstrap_token {
        return Err("BOOTSTRAP_TOKEN, READ_TOKEN and JWT_SECRET must all differ".into());
    }
    let num = |name: &str, default: u64| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default);
    let bind = std::env::var("BIND").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let db_path = std::env::var("DB_PATH").unwrap_or_else(|_| "/data/duels.db".into());
    let cfg = Config {
        bootstrap_token,
        read_token,
        jwt_secret: jwt_secret.into_bytes(),
        token_ttl: num("TOKEN_TTL_DAYS", 30) * 86_400,
        ingest_per_minute: num("INGEST_PER_MINUTE", 120) as u32,
        tokens_per_minute: num("TOKENS_PER_MINUTE", 60) as u32,
    };
    Ok((cfg, bind, db_path))
}

#[tokio::main]
async fn main() {
    let (cfg, bind, db_path) = match config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("duel_telemetry: {e}");
            std::process::exit(2);
        }
    };
    let conn = match db::open(&db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("duel_telemetry: {db_path}: {e}");
            std::process::exit(1);
        }
    };
    // Logs from before the dashboard's facts were kept, or changed.
    match db::fill_facts(&conn) {
        Ok(0) => {}
        Ok(n) => println!("duel_telemetry: read {n} logs for the dashboard"),
        Err(e) => eprintln!("duel_telemetry: reading the logs for the dashboard: {e}"),
    }
    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("duel_telemetry: bind {bind}: {e}");
            std::process::exit(1);
        }
    };
    println!("duel_telemetry listening on {bind}, database {db_path}");
    let shutdown = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let shutdown = async {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM");
        tokio::select! {
            _ = shutdown => {},
            _ = term.recv() => {},
        }
    };
    let state = AppState::new(cfg, conn);
    tokio::spawn(live::sweep(state.clone()));
    if let Err(e) = axum::serve(listener, app(state.clone())).with_graceful_shutdown(shutdown).await {
        eprintln!("duel_telemetry: {e}");
        std::process::exit(1);
    }
    // Duels still being played: as far as they got. (Their games come back
    // to the next server and send it all again.)
    live::close(&state).await;
}
