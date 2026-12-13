//! Vivah Biodata Maker – activity collector + admin panel.
//!
//! * `POST /api/events` – called by the apps (only after the user agreed to share usage statistics).
//!   Stores event names and a few small properties, never the biodata itself.
//! * `/admin` – password-protected panel: overview, live events, sessions, delete / purge, CSV export.
//! * Everything older than `RETENTION_DAYS` (default 7) is deleted automatically.
//!
//! Environment: `ADMIN_PASSWORD` (required, ≥ 10 chars), `PORT` (8080), `DATABASE_PATH`
//! (vivah-admin.db), `RETENTION_DAYS` (7), `COOKIE_SECURE` (1; set 0 only for plain-http testing),
//! `MAX_EVENTS` (500000).

mod db;

use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use db::{Db, Meta, NewEvent};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const ADMIN_HTML: &str = include_str!("admin.html");
const ADMIN_JS: &str = include_str!("admin.js");

pub struct Config {
    pub password: String,
    pub retention_secs: i64,
    pub cookie_secure: bool,
    pub max_events: i64,
}

#[derive(Default)]
struct Guards {
    tokens: HashMap<String, i64>,
    login_fails: Vec<i64>,
    per_session: HashMap<String, (i64, u32)>,
    last_purge: i64,
    last_purge_removed: (usize, usize),
}

#[derive(Clone)]
pub struct AppState {
    db: Arc<Db>,
    cfg: Arc<Config>,
    guards: Arc<Mutex<Guards>>,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn rand_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::getrandom(&mut b).expect("system randomness");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut d = (a.len() != b.len()) as u8;
    for i in 0..a.len().max(b.len()) {
        d |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    d == 0
}

fn err(code: StatusCode, msg: &str) -> Response {
    (code, Json(json!({ "error": msg }))).into_response()
}

// ───────────────────────── ingest ─────────────────────────

#[derive(Deserialize)]
struct Batch {
    session: String,
    #[serde(default)]
    platform: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    lang: String,
    events: Vec<Ev>,
}

#[derive(Deserialize)]
struct Ev {
    name: String,
    #[serde(default)]
    props: Value,
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| c.is_alphanumeric() || "-_. :/+".contains(*c)).take(max).collect()
}

/// Keeps only a small flat object of strings / numbers / booleans.
fn clean_props(v: &Value) -> String {
    let mut out = serde_json::Map::new();
    if let Value::Object(m) = v {
        for (k, val) in m.iter().take(8) {
            let key = clean(k, 24);
            if key.is_empty() {
                continue;
            }
            match val {
                Value::String(s) => out.insert(key, Value::String(clean(s, 64))),
                Value::Number(n) => out.insert(key, Value::Number(n.clone())),
                Value::Bool(b) => out.insert(key, Value::Bool(*b)),
                _ => None,
            };
        }
    }
    Value::Object(out).to_string()
}

fn cors<T: IntoResponse>(r: T) -> Response {
    let mut resp = r.into_response();
    let h = resp.headers_mut();
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*".parse().unwrap());
    h.insert(header::ACCESS_CONTROL_ALLOW_METHODS, "POST, OPTIONS".parse().unwrap());
    h.insert(header::ACCESS_CONTROL_ALLOW_HEADERS, "content-type".parse().unwrap());
    h.insert(header::ACCESS_CONTROL_MAX_AGE, "86400".parse().unwrap());
    resp
}

async fn preflight() -> Response {
    cors(StatusCode::NO_CONTENT)
}

async fn ingest(State(st): State<AppState>, body: axum::body::Bytes) -> Response {
    let b: Batch = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(_) => return cors(err(StatusCode::BAD_REQUEST, "bad json")),
    };
    let sid = b.session.trim();
    if !(8..=64).contains(&sid.len()) || !sid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return cors(err(StatusCode::BAD_REQUEST, "bad session"));
    }
    if b.events.is_empty() || b.events.len() > 50 {
        return cors(err(StatusCode::BAD_REQUEST, "1-50 events per request"));
    }
    let t = now();
    {
        let mut g = st.guards.lock().unwrap_or_else(|e| e.into_inner());
        let slot = g.per_session.entry(sid.to_string()).or_insert((t / 60, 0));
        if slot.0 != t / 60 {
            *slot = (t / 60, 0);
        }
        slot.1 += b.events.len() as u32;
        if slot.1 > 200 {
            return cors(err(StatusCode::TOO_MANY_REQUESTS, "slow down"));
        }
        if g.per_session.len() > 20_000 {
            g.per_session.retain(|_, v| v.0 == t / 60);
        }
    }
    if st.db.event_count() >= st.cfg.max_events {
        return cors(err(StatusCode::SERVICE_UNAVAILABLE, "storage full"));
    }
    let evs: Vec<NewEvent> = b
        .events
        .iter()
        .map(|e| NewEvent { name: clean(&e.name, 40), props: clean_props(&e.props) })
        .filter(|e| !e.name.is_empty())
        .collect();
    let meta = Meta { session: sid, platform: &clean(&b.platform, 16), version: &clean(&b.version, 16), lang: &clean(&b.lang, 12) };
    match st.db.insert(&meta, &evs, t) {
        Ok(()) => cors((StatusCode::OK, Json(json!({ "ok": true, "stored": evs.len() })))),
        Err(_) => cors(err(StatusCode::INTERNAL_SERVER_ERROR, "storage error")),
    }
}

// ───────────────────────── admin auth ─────────────────────────

fn cookie_token(h: &HeaderMap) -> Option<String> {
    let c = h.get(header::COOKIE)?.to_str().ok()?;
    c.split(';').filter_map(|p| p.trim().strip_prefix("vb_admin=")).next().map(str::to_string)
}

fn authed(st: &AppState, h: &HeaderMap, mutating: bool) -> Result<(), Response> {
    if mutating && h.get("x-requested-with").and_then(|v| v.to_str().ok()) != Some("admin") {
        return Err(err(StatusCode::FORBIDDEN, "missing header"));
    }
    let tok = cookie_token(h).ok_or_else(|| err(StatusCode::UNAUTHORIZED, "login required"))?;
    let t = now();
    let mut g = st.guards.lock().unwrap_or_else(|e| e.into_inner());
    g.tokens.retain(|_, exp| *exp > t);
    match g.tokens.get(&tok) {
        Some(exp) if *exp > t => Ok(()),
        _ => Err(err(StatusCode::UNAUTHORIZED, "login required")),
    }
}

#[derive(Deserialize)]
struct Login {
    password: String,
}

async fn login(State(st): State<AppState>, headers: HeaderMap, Json(l): Json<Login>) -> Response {
    if headers.get("x-requested-with").and_then(|v| v.to_str().ok()) != Some("admin") {
        return err(StatusCode::FORBIDDEN, "missing header");
    }
    let t = now();
    {
        let mut g = st.guards.lock().unwrap_or_else(|e| e.into_inner());
        g.login_fails.retain(|x| *x > t - 600);
        if g.login_fails.len() >= 8 {
            return err(StatusCode::TOO_MANY_REQUESTS, "too many attempts – wait 10 minutes");
        }
    }
    if !ct_eq(&l.password, &st.cfg.password) {
        st.guards.lock().unwrap_or_else(|e| e.into_inner()).login_fails.push(t);
        tokio::time::sleep(Duration::from_millis(600)).await;
        return err(StatusCode::UNAUTHORIZED, "wrong password");
    }
    let tok = rand_hex(32);
    st.guards.lock().unwrap_or_else(|e| e.into_inner()).tokens.insert(tok.clone(), t + 12 * 3600);
    let secure = if st.cfg.cookie_secure { "; Secure" } else { "" };
    (
        [(header::SET_COOKIE, format!("vb_admin={tok}; HttpOnly; SameSite=Strict; Path=/; Max-Age=43200{secure}"))],
        Json(json!({ "ok": true })),
    )
        .into_response()
}

async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(tok) = cookie_token(&headers) {
        st.guards.lock().unwrap_or_else(|e| e.into_inner()).tokens.remove(&tok);
    }
    ([(header::SET_COOKIE, "vb_admin=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0")], Json(json!({ "ok": true }))).into_response()
}

// ───────────────────────── admin API ─────────────────────────

macro_rules! guard {
    ($st:expr, $h:expr, $m:expr) => {
        if let Err(e) = authed(&$st, &$h, $m) {
            return e;
        }
    };
}

async fn config(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false);
    let g = st.guards.lock().unwrap_or_else(|e| e.into_inner());
    Json(json!({
        "retention_seconds": st.cfg.retention_secs,
        "last_purge": g.last_purge,
        "last_purge_removed": { "events": g.last_purge_removed.0, "sessions": g.last_purge_removed.1 },
        "now": now(),
    }))
    .into_response()
}

async fn live(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false);
    Json(st.db.live(now())).into_response()
}

async fn stats(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false);
    Json(st.db.stats(now())).into_response()
}

#[derive(Deserialize, Default)]
struct ListQ {
    q: Option<String>,
    name: Option<String>,
    session: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

async fn sessions(State(st): State<AppState>, h: HeaderMap, Query(q): Query<ListQ>) -> Response {
    guard!(st, h, false);
    let rows = st.db.sessions(q.q.as_deref().unwrap_or(""), q.limit.unwrap_or(50).clamp(1, 200), q.offset.unwrap_or(0).max(0));
    Json(rows).into_response()
}

async fn events(State(st): State<AppState>, h: HeaderMap, Query(q): Query<ListQ>) -> Response {
    guard!(st, h, false);
    let name = q.name.as_deref().filter(|s| !s.is_empty());
    let session = q.session.as_deref().filter(|s| !s.is_empty());
    Json(st.db.events(session, name, q.limit.unwrap_or(100).clamp(1, 1000))).into_response()
}

async fn del_session(State(st): State<AppState>, h: HeaderMap, Path(id): Path<String>) -> Response {
    guard!(st, h, true);
    Json(json!({ "deleted": st.db.delete_session(&id) })).into_response()
}

async fn del_event(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    guard!(st, h, true);
    Json(json!({ "deleted": st.db.delete_event(id) })).into_response()
}

#[derive(Deserialize)]
struct PurgeReq {
    /// "all" or "older_than_hours"
    mode: String,
    hours: Option<i64>,
}

async fn purge(State(st): State<AppState>, h: HeaderMap, Json(p): Json<PurgeReq>) -> Response {
    guard!(st, h, true);
    let (e, s) = match p.mode.as_str() {
        "all" => st.db.delete_all(),
        "older_than_hours" => st.db.purge_before(now() - p.hours.unwrap_or(24).clamp(0, 24 * 365) * 3600),
        _ => return err(StatusCode::BAD_REQUEST, "bad mode"),
    };
    Json(json!({ "events": e, "sessions": s })).into_response()
}

fn csv_cell(s: &str) -> String {
    let mut v = s.replace('"', "\"\"");
    if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        v.insert(0, '\'');
    }
    format!("\"{v}\"")
}

async fn export_csv(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false);
    let mut out = String::from("id,time_utc,session,name,props\n");
    for e in st.db.events(None, None, 1000).into_iter().rev() {
        out.push_str(&format!("{},{},{},{},{}\n", e.id, e.ts, csv_cell(&e.session), csv_cell(&e.name), csv_cell(&e.props.to_string())));
    }
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8"), (header::CONTENT_DISPOSITION, "attachment; filename=\"events.csv\"")], out).into_response()
}

// ───────────────────────── earnings ─────────────────────────

async fn earnings_list(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false);
    Json(json!({ "summary": st.db.earnings_summary(now()), "items": st.db.earnings(500) })).into_response()
}

#[derive(Deserialize)]
struct NewEarning {
    /// Amount in rupees, e.g. 499.50
    amount: f64,
    source: String,
    note: Option<String>,
    /// Optional unix time (seconds); defaults to now.
    ts: Option<i64>,
}

async fn earnings_add(State(st): State<AppState>, h: HeaderMap, Json(e): Json<NewEarning>) -> Response {
    guard!(st, h, true);
    if !e.amount.is_finite() || e.amount.abs() > 100_000_000.0 || e.amount == 0.0 {
        return err(StatusCode::BAD_REQUEST, "amount must be a non-zero number");
    }
    let source = clean(&e.source, 40);
    if source.is_empty() {
        return err(StatusCode::BAD_REQUEST, "source required");
    }
    let t = now();
    let ts = e.ts.filter(|x| *x > 1_000_000_000 && *x <= t + 86_400).unwrap_or(t);
    let paise = (e.amount * 100.0).round() as i64;
    match st.db.add_earning(ts, paise, &source, &clean(&e.note.unwrap_or_default(), 200)) {
        Some(id) => Json(json!({ "ok": true, "id": id })).into_response(),
        None => err(StatusCode::INTERNAL_SERVER_ERROR, "storage error"),
    }
}

async fn earnings_del(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    guard!(st, h, true);
    Json(json!({ "deleted": st.db.delete_earning(id) })).into_response()
}

async fn earnings_csv(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false);
    let mut out = String::from("id,time_utc,amount_inr,source,note\n");
    for e in st.db.earnings(100_000) {
        out.push_str(&format!(
            "{},{},{:.2},{},{}\n",
            e["id"], e["ts"], e["amount"].as_i64().unwrap_or(0) as f64 / 100.0,
            csv_cell(e["source"].as_str().unwrap_or("")), csv_cell(e["note"].as_str().unwrap_or(""))
        ));
    }
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8"), (header::CONTENT_DISPOSITION, "attachment; filename=\"earnings.csv\"")], out).into_response()
}

// ───────────────────────── pages ─────────────────────────

fn secure_headers(mut r: Response) -> Response {
    let h = r.headers_mut();
    h.insert("content-security-policy", "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'".parse().unwrap());
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.insert("referrer-policy", "no-referrer".parse().unwrap());
    h.insert("cache-control", "no-store".parse().unwrap());
    h.insert("x-robots-tag", "noindex".parse().unwrap());
    r
}

async fn admin_page() -> Response {
    secure_headers(([(header::CONTENT_TYPE, "text/html; charset=utf-8")], ADMIN_HTML).into_response())
}

async fn admin_js() -> Response {
    secure_headers(([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], ADMIN_JS).into_response())
}

async fn root() -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], "Vivah Biodata Maker server. Admin panel: /admin\n").into_response()
}

async fn healthz() -> &'static str {
    "ok"
}

pub fn app(st: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/healthz", get(healthz))
        .route("/admin", get(admin_page))
        .route("/admin.js", get(admin_js))
        .route("/api/events", post(ingest).options(preflight))
        .route("/api/admin/login", post(login))
        .route("/api/admin/logout", post(logout))
        .route("/api/admin/config", get(config))
        .route("/api/admin/stats", get(stats))
        .route("/api/admin/live", get(live))
        .route("/api/admin/sessions", get(sessions))
        .route("/api/admin/sessions/{id}", delete(del_session))
        .route("/api/admin/events", get(events))
        .route("/api/admin/events/{id}", delete(del_event))
        .route("/api/admin/purge", post(purge))
        .route("/api/admin/earnings", get(earnings_list).post(earnings_add))
        .route("/api/admin/earnings/{id}", delete(earnings_del))
        .route("/api/admin/earnings.csv", get(earnings_csv))
        .route("/api/admin/export.csv", get(export_csv))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(st)
}

pub fn new_state(db: Db, cfg: Config) -> AppState {
    AppState { db: Arc::new(db), cfg: Arc::new(cfg), guards: Arc::new(Mutex::new(Guards::default())) }
}

fn run_purge(st: &AppState) {
    let cutoff = now() - st.cfg.retention_secs;
    let removed = st.db.purge_before(cutoff);
    let mut g = st.guards.lock().unwrap_or_else(|e| e.into_inner());
    g.last_purge = now();
    g.last_purge_removed = removed;
    if removed.0 + removed.1 > 0 {
        println!("retention: deleted {} events and {} sessions older than {} s", removed.0, removed.1, st.cfg.retention_secs);
    }
}

#[tokio::main]
async fn main() {
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_default();
    if password.chars().count() < 10 {
        eprintln!("ADMIN_PASSWORD must be set to at least 10 characters.");
        std::process::exit(2);
    }
    let days: i64 = std::env::var("RETENTION_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(7).clamp(1, 365);
    let retention_secs = std::env::var("RETENTION_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(days * 86_400);
    let cfg = Config {
        password,
        retention_secs,
        cookie_secure: std::env::var("COOKIE_SECURE").map(|v| v != "0").unwrap_or(true),
        max_events: std::env::var("MAX_EVENTS").ok().and_then(|v| v.parse().ok()).unwrap_or(500_000),
    };
    let path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "vivah-admin.db".into());
    let db = Db::open(&path).unwrap_or_else(|e| {
        eprintln!("cannot open database {path}: {e}");
        std::process::exit(2);
    });
    let st = new_state(db, cfg);
    run_purge(&st);
    let bg = st.clone();
    tokio::spawn(async move {
        let secs = if bg.cfg.retention_secs < 600 { 5 } else { 600 };
        let mut tick = tokio::time::interval(Duration::from_secs(secs));
        loop {
            tick.tick().await;
            run_purge(&bg);
        }
    });
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await.expect("bind");
    println!("Vivah Biodata server on :{port} – retention {} s – admin at /admin", st.cfg.retention_secs);
    axum::serve(listener, app(st)).with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    }).await.expect("server");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(ret: i64) -> AppState {
        new_state(Db::open(":memory:").unwrap(), Config { password: "correct-horse-battery".into(), retention_secs: ret, cookie_secure: false, max_events: 1000 })
    }

    fn meta(s: &str) -> Meta<'_> {
        Meta { session: s, platform: "web", version: "0.3.0", lang: "hi" }
    }

    fn ev(n: &str, p: &str) -> NewEvent {
        NewEvent { name: n.into(), props: p.into() }
    }

    #[test]
    fn heartbeat_counts_as_live_but_is_not_stored() {
        let db = Db::open(":memory:").unwrap();
        db.insert(&meta("session-aaaa"), &[ev("app_open", "{}")], 1000).unwrap();
        db.insert(&meta("session-aaaa"), &[ev("heartbeat", "{}")], 1100).unwrap();
        db.insert(&meta("session-bbbb"), &[ev("heartbeat", "{}")], 1050).unwrap();
        assert_eq!(db.event_count(), 1);
        let l = db.live(1200);
        assert_eq!(l["now"], 2);
        assert_eq!(db.live(1100 + 301)["now"], 0);
    }

    #[test]
    fn earnings_survive_purge_and_sum() {
        let db = Db::open(":memory:").unwrap();
        let now = 1_800_000_000;
        db.add_earning(now - 10, 49_950, "Donation", "").unwrap();
        db.add_earning(now - 8 * 86_400, 10_000, "Ads", "old").unwrap();
        db.add_earning(now - 5, -5_000, "Refund", "").unwrap();
        db.purge_before(now + 1);
        let m = db.earnings_summary(now);
        assert_eq!(m["total"], 54_950);
        assert_eq!(m["d7"], 44_950);
        assert_eq!(db.earnings(10).len(), 3);
        assert_eq!(db.delete_earning(1), 1);
    }

    #[test]
    fn insert_list_delete() {
        let db = Db::open(":memory:").unwrap();
        db.insert(&meta("session-aaaa"), &[ev("app_open", "{}"), ev("template_selected", r#"{"id":"royal-maroon"}"#)], 1000).unwrap();
        db.insert(&meta("session-bbbb"), &[ev("export", r#"{"kind":"pdf"}"#)], 1001).unwrap();
        assert_eq!(db.event_count(), 3);
        assert_eq!(db.sessions("", 10, 0).len(), 2);
        assert_eq!(db.events(Some("session-aaaa"), None, 10).len(), 2);
        assert_eq!(db.events(None, Some("export"), 10).len(), 1);
        let s = db.stats(1002);
        assert_eq!(s["events"], 3);
        assert_eq!(s["templates"][0]["key"], "royal-maroon");
        assert_eq!(s["exports"][0]["key"], "pdf");
        db.delete_session("session-aaaa");
        assert_eq!(db.event_count(), 1);
        assert_eq!(db.sessions("", 10, 0).len(), 1);
    }

    #[test]
    fn retention_purges_old_data_only() {
        let db = Db::open(":memory:").unwrap();
        db.insert(&meta("old-session-1"), &[ev("a", "{}")], 100).unwrap();
        db.insert(&meta("new-session-1"), &[ev("b", "{}")], 10_000).unwrap();
        let (e, s) = db.purge_before(5_000);
        assert_eq!((e, s), (1, 1));
        assert_eq!(db.event_count(), 1);
        assert_eq!(db.sessions("", 10, 0)[0].id, "new-session-1");
    }

    #[test]
    fn props_are_sanitised() {
        let p = clean_props(&json!({"id":"<script>alert(1)</script>","n":3,"nested":{"a":1},"ok":true}));
        assert!(!p.contains('<') && !p.contains("nested") && p.contains("\"n\":3"));
        assert!(ct_eq("abc", "abc") && !ct_eq("abc", "abd") && !ct_eq("abc", "abcd"));
        assert_eq!(csv_cell("=1+1"), "\"'=1+1\"");
    }

    #[test]
    fn cookie_parsing() {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, "a=1; vb_admin=tok123; b=2".parse().unwrap());
        assert_eq!(cookie_token(&h).as_deref(), Some("tok123"));
        let st = state(60);
        assert!(authed(&st, &h, false).is_err());
        st.guards.lock().unwrap().tokens.insert("tok123".into(), now() + 100);
        assert!(authed(&st, &h, false).is_ok());
        assert!(authed(&st, &h, true).is_err(), "mutating calls need the header");
        h.insert("x-requested-with", "admin".parse().unwrap());
        assert!(authed(&st, &h, true).is_ok());
    }
}
