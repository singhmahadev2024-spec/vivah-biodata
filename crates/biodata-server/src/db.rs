//! SQLite storage: sessions and events, with automatic retention.

use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::Value;
use std::sync::Mutex;

pub struct Db(Mutex<Connection>);

#[derive(Serialize)]
pub struct SessionRow {
    pub id: String,
    pub first_seen: i64,
    pub last_seen: i64,
    pub platform: String,
    pub version: String,
    pub lang: String,
    pub events: i64,
}

#[derive(Serialize)]
pub struct EventRow {
    pub id: i64,
    pub session: String,
    pub ts: i64,
    pub name: String,
    pub props: Value,
}

pub struct Meta<'a> {
    pub session: &'a str,
    pub platform: &'a str,
    pub version: &'a str,
    pub lang: &'a str,
}

pub struct NewEvent {
    pub name: String,
    pub props: String,
}

impl Db {
    pub fn open(path: &str) -> rusqlite::Result<Db> {
        let c = if path == ":memory:" { Connection::open_in_memory()? } else { Connection::open(path)? };
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;
             CREATE TABLE IF NOT EXISTS sessions(
               id TEXT PRIMARY KEY, first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL,
               platform TEXT NOT NULL, version TEXT NOT NULL, lang TEXT NOT NULL, events INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE IF NOT EXISTS events(
               id INTEGER PRIMARY KEY AUTOINCREMENT, session TEXT NOT NULL, ts INTEGER NOT NULL,
               name TEXT NOT NULL, props TEXT NOT NULL DEFAULT '{}');
             CREATE INDEX IF NOT EXISTS ev_ts ON events(ts);
             CREATE INDEX IF NOT EXISTS ev_session ON events(session, ts);
             CREATE INDEX IF NOT EXISTS ev_name ON events(name, ts);
             CREATE INDEX IF NOT EXISTS se_last ON sessions(last_seen);
             -- Earnings are business records: they are NOT removed by the 7-day retention or by 'delete all'.
             CREATE TABLE IF NOT EXISTS earnings(
               id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, amount INTEGER NOT NULL,
               source TEXT NOT NULL, note TEXT NOT NULL DEFAULT '');
             CREATE INDEX IF NOT EXISTS ea_ts ON earnings(ts);
             -- Admin accounts (the ADMIN_PASSWORD owner account is not stored here), audit trail and website content.
             CREATE TABLE IF NOT EXISTS users(
               id INTEGER PRIMARY KEY AUTOINCREMENT, username TEXT NOT NULL UNIQUE, pw TEXT NOT NULL,
               role TEXT NOT NULL DEFAULT 'viewer', perms TEXT NOT NULL DEFAULT 'view',
               disabled INTEGER NOT NULL DEFAULT 0, created INTEGER NOT NULL, last_login INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE IF NOT EXISTS audit(
               id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, user TEXT NOT NULL, action TEXT NOT NULL, detail TEXT NOT NULL DEFAULT '');
             CREATE TABLE IF NOT EXISTS kv(key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS pages(
               id INTEGER PRIMARY KEY AUTOINCREMENT, slug TEXT NOT NULL UNIQUE, title TEXT NOT NULL, description TEXT NOT NULL DEFAULT '',
               status TEXT NOT NULL DEFAULT 'draft', in_nav INTEGER NOT NULL DEFAULT 0, nav_order INTEGER NOT NULL DEFAULT 100,
               modules TEXT NOT NULL DEFAULT '[]', updated INTEGER NOT NULL, updated_by TEXT NOT NULL DEFAULT '');
             CREATE TABLE IF NOT EXISTS revisions(
               id INTEGER PRIMARY KEY AUTOINCREMENT, page_id INTEGER NOT NULL, ts INTEGER NOT NULL, user TEXT NOT NULL, snapshot TEXT NOT NULL);
             CREATE INDEX IF NOT EXISTS rev_page ON revisions(page_id, id);",
        )?;
        Ok(Db(Mutex::new(c)))
    }

    fn c(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn event_count(&self) -> i64 {
        self.c().query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0)).unwrap_or(0)
    }

    pub fn insert(&self, m: &Meta, evs: &[NewEvent], now: i64) -> rusqlite::Result<()> {
        let mut c = self.c();
        let tx = c.transaction()?;
        tx.execute(
            "INSERT INTO sessions(id,first_seen,last_seen,platform,version,lang,events) VALUES(?1,?2,?2,?3,?4,?5,0)
             ON CONFLICT(id) DO UPDATE SET last_seen=?2, platform=?3, version=?4, lang=?5",
            params![m.session, now, m.platform, m.version, m.lang],
        )?;
        // "heartbeat" only proves the visitor is still here (updates last_seen); it is not stored.
        let evs: Vec<&NewEvent> = evs.iter().filter(|e| e.name != "heartbeat").collect();
        for e in &evs {
            tx.execute("INSERT INTO events(session,ts,name,props) VALUES(?1,?2,?3,?4)", params![m.session, now, e.name, e.props])?;
        }
        tx.execute("UPDATE sessions SET events = events + ?2 WHERE id = ?1", params![m.session, evs.len() as i64])?;
        tx.commit()
    }

    /// Deletes everything older than `cutoff`. Returns (events, sessions) removed.
    pub fn purge_before(&self, cutoff: i64) -> (usize, usize) {
        let c = self.c();
        let e = c.execute("DELETE FROM events WHERE ts < ?1", [cutoff]).unwrap_or(0);
        let s = c.execute("DELETE FROM sessions WHERE last_seen < ?1", [cutoff]).unwrap_or(0);
        (e, s)
    }

    pub fn delete_session(&self, id: &str) -> usize {
        let c = self.c();
        let e = c.execute("DELETE FROM events WHERE session = ?1", [id]).unwrap_or(0);
        let s = c.execute("DELETE FROM sessions WHERE id = ?1", [id]).unwrap_or(0);
        e + s
    }

    pub fn delete_event(&self, id: i64) -> usize {
        let c = self.c();
        let session: Option<String> = c.query_row("SELECT session FROM events WHERE id=?1", [id], |r| r.get(0)).ok();
        let n = c.execute("DELETE FROM events WHERE id = ?1", [id]).unwrap_or(0);
        if let Some(s) = session {
            let _ = c.execute("UPDATE sessions SET events = (SELECT COUNT(*) FROM events WHERE session=?1) WHERE id=?1", [s]);
        }
        n
    }

    pub fn delete_all(&self) -> (usize, usize) {
        let c = self.c();
        (c.execute("DELETE FROM events", []).unwrap_or(0), c.execute("DELETE FROM sessions", []).unwrap_or(0))
    }

    pub fn sessions(&self, q: &str, limit: i64, offset: i64) -> Vec<SessionRow> {
        let c = self.c();
        let like = format!("%{}%", q.replace(['%', '_'], ""));
        let mut st = match c.prepare(
            "SELECT id,first_seen,last_seen,platform,version,lang,events FROM sessions
             WHERE id LIKE ?1 OR platform LIKE ?1 OR lang LIKE ?1 ORDER BY last_seen DESC LIMIT ?2 OFFSET ?3",
        ) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map(params![like, limit, offset], |r| {
            Ok(SessionRow { id: r.get(0)?, first_seen: r.get(1)?, last_seen: r.get(2)?, platform: r.get(3)?, version: r.get(4)?, lang: r.get(5)?, events: r.get(6)? })
        })
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn events(&self, session: Option<&str>, name: Option<&str>, limit: i64) -> Vec<EventRow> {
        let c = self.c();
        let mut st = match c.prepare(
            "SELECT id,session,ts,name,props FROM events
             WHERE (?1 IS NULL OR session = ?1) AND (?2 IS NULL OR name = ?2) ORDER BY id DESC LIMIT ?3",
        ) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map(params![session, name, limit], |r| {
            let p: String = r.get(4)?;
            Ok(EventRow { id: r.get(0)?, session: r.get(1)?, ts: r.get(2)?, name: r.get(3)?, props: serde_json::from_str(&p).unwrap_or(Value::Null) })
        })
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    fn top(&self, sql: &str, now: i64, since: i64) -> Vec<Value> {
        let c = self.c();
        let mut st = match c.prepare(sql) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map(params![since, now], |r| {
            let k: Option<String> = r.get(0)?;
            let n: i64 = r.get(1)?;
            Ok(serde_json::json!({"key": k.unwrap_or_else(|| "(none)".into()), "n": n}))
        })
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// Visitors seen in the last 5 minutes (apps ping every minute while open) with a breakdown.
    pub fn live(&self, now: i64) -> Value {
        let since = now - 300;
        let c = self.c();
        let count = |sql: &str, p: i64| c.query_row(sql, [p], |r| r.get::<_, i64>(0)).unwrap_or(0);
        let now5 = count("SELECT COUNT(*) FROM sessions WHERE last_seen >= ?1", since);
        let m15 = count("SELECT COUNT(*) FROM sessions WHERE last_seen >= ?1", now - 900);
        let h1 = count("SELECT COUNT(*) FROM sessions WHERE last_seen >= ?1", now - 3600);
        let by = |col: &str| -> Vec<Value> {
            let sql = format!("SELECT {col}, COUNT(*) FROM sessions WHERE last_seen >= ?1 GROUP BY 1 ORDER BY 2 DESC LIMIT 8");
            c.prepare(&sql)
                .and_then(|mut st| {
                    st.query_map([since], |r| Ok(serde_json::json!({"key": r.get::<_, String>(0)?, "n": r.get::<_, i64>(1)?})))
                        .map(|it| it.filter_map(Result::ok).collect())
                })
                .unwrap_or_default()
        };
        serde_json::json!({ "now": now5, "last_15m": m15, "last_hour": h1, "platforms": by("platform"), "languages": by("lang") })
    }

    pub fn add_earning(&self, ts: i64, amount: i64, source: &str, note: &str) -> Option<i64> {
        let c = self.c();
        c.execute("INSERT INTO earnings(ts,amount,source,note) VALUES(?1,?2,?3,?4)", params![ts, amount, source, note]).ok()?;
        Some(c.last_insert_rowid())
    }

    pub fn delete_earning(&self, id: i64) -> usize {
        self.c().execute("DELETE FROM earnings WHERE id=?1", [id]).unwrap_or(0)
    }

    pub fn earnings(&self, limit: i64) -> Vec<Value> {
        let c = self.c();
        let mut st = match c.prepare("SELECT id,ts,amount,source,note FROM earnings ORDER BY ts DESC, id DESC LIMIT ?1") {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map([limit], |r| {
            Ok(serde_json::json!({"id": r.get::<_, i64>(0)?, "ts": r.get::<_, i64>(1)?, "amount": r.get::<_, i64>(2)?,
                "source": r.get::<_, String>(3)?, "note": r.get::<_, String>(4)?}))
        })
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// Amounts are stored in paise (1/100 rupee).
    pub fn earnings_summary(&self, now: i64) -> Value {
        let sum = |since: i64| -> i64 {
            self.c().query_row("SELECT COALESCE(SUM(amount),0) FROM earnings WHERE ts >= ?1", [since], |r| r.get(0)).unwrap_or(0)
        };
        let today = now - now.rem_euclid(86_400); // UTC midnight
        let by_source = self.top("SELECT source, SUM(amount) FROM earnings WHERE ts >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 2 DESC LIMIT 20", now, 0);
        let daily = self.top("SELECT strftime('%Y-%m-%d', ts,'unixepoch'), SUM(amount) FROM earnings WHERE ts >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 1", now, now - 30 * 86_400);
        let count: i64 = self.c().query_row("SELECT COUNT(*) FROM earnings", [], |r| r.get(0)).unwrap_or(0);
        serde_json::json!({
            "today": sum(today), "d7": sum(now - 7 * 86_400), "d30": sum(now - 30 * 86_400), "total": sum(0),
            "count": count, "by_source": by_source, "daily": daily,
        })
    }


    // ───────────── users, audit, key/value ─────────────

    pub fn create_user(&self, username: &str, pw: &str, role: &str, perms: &str, now: i64) -> Result<i64, String> {
        let c = self.c();
        c.execute("INSERT INTO users(username,pw,role,perms,created) VALUES(?1,?2,?3,?4,?5)", params![username, pw, role, perms, now])
            .map_err(|e| if e.to_string().contains("UNIQUE") { "that username is taken".to_string() } else { "storage error".to_string() })?;
        Ok(c.last_insert_rowid())
    }

    pub fn users(&self) -> Vec<Value> {
        let c = self.c();
        let mut st = match c.prepare("SELECT id,username,role,perms,disabled,created,last_login FROM users ORDER BY id") {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map([], |r| {
            Ok(serde_json::json!({"id": r.get::<_, i64>(0)?, "username": r.get::<_, String>(1)?, "role": r.get::<_, String>(2)?,
                "perms": r.get::<_, String>(3)?.split(',').filter(|p| !p.is_empty()).collect::<Vec<_>>(),
                "disabled": r.get::<_, i64>(4)? != 0, "created": r.get::<_, i64>(5)?, "last_login": r.get::<_, i64>(6)?}))
        })
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// (id, password hash, role, perms, disabled)
    pub fn user_by_name(&self, name: &str) -> Option<(i64, String, String, String, bool)> {
        self.c()
            .query_row("SELECT id,pw,role,perms,disabled FROM users WHERE username=?1", [name], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i64>(4)? != 0))
            })
            .ok()
    }

    pub fn touch_login(&self, id: i64, ts: i64) {
        let _ = self.c().execute("UPDATE users SET last_login=?2 WHERE id=?1", params![id, ts]);
    }

    pub fn update_user(&self, id: i64, role: Option<&str>, perms: Option<&str>, disabled: Option<bool>, pw: Option<&str>) -> usize {
        let c = self.c();
        let mut n = 0;
        if let Some(r) = role {
            n += c.execute("UPDATE users SET role=?2 WHERE id=?1", params![id, r]).unwrap_or(0);
        }
        if let Some(p) = perms {
            n += c.execute("UPDATE users SET perms=?2 WHERE id=?1", params![id, p]).unwrap_or(0);
        }
        if let Some(d) = disabled {
            n += c.execute("UPDATE users SET disabled=?2 WHERE id=?1", params![id, d as i64]).unwrap_or(0);
        }
        if let Some(p) = pw {
            n += c.execute("UPDATE users SET pw=?2 WHERE id=?1", params![id, p]).unwrap_or(0);
        }
        n
    }

    pub fn delete_user(&self, id: i64) -> usize {
        self.c().execute("DELETE FROM users WHERE id=?1", [id]).unwrap_or(0)
    }

    pub fn add_audit(&self, ts: i64, user: &str, action: &str, detail: &str) {
        let c = self.c();
        let _ = c.execute("INSERT INTO audit(ts,user,action,detail) VALUES(?1,?2,?3,?4)", params![ts, user, action, detail]);
        // keep the trail bounded
        let _ = c.execute("DELETE FROM audit WHERE id <= (SELECT MAX(id) FROM audit) - 5000", []);
    }

    pub fn audit(&self, limit: i64) -> Vec<Value> {
        let c = self.c();
        let mut st = match c.prepare("SELECT id,ts,user,action,detail FROM audit ORDER BY id DESC LIMIT ?1") {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map([limit], |r| {
            Ok(serde_json::json!({"id": r.get::<_, i64>(0)?, "ts": r.get::<_, i64>(1)?, "user": r.get::<_, String>(2)?,
                "action": r.get::<_, String>(3)?, "detail": r.get::<_, String>(4)?}))
        })
        .map(|it| it.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn kv_get(&self, key: &str) -> Option<String> {
        self.c().query_row("SELECT value FROM kv WHERE key=?1", [key], |r| r.get(0)).ok()
    }

    pub fn kv_set(&self, key: &str, value: &str) {
        let _ = self.c().execute("INSERT INTO kv(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2", params![key, value]);
    }

    // ───────────── website pages ─────────────

    fn page_from(r: &rusqlite::Row) -> rusqlite::Result<Value> {
        let m: String = r.get(7)?;
        Ok(serde_json::json!({
            "id": r.get::<_, i64>(0)?, "slug": r.get::<_, String>(1)?, "title": r.get::<_, String>(2)?, "description": r.get::<_, String>(3)?,
            "status": r.get::<_, String>(4)?, "in_nav": r.get::<_, i64>(5)? != 0, "nav_order": r.get::<_, i64>(6)?,
            "modules": serde_json::from_str::<Value>(&m).unwrap_or_else(|_| Value::Array(vec![])),
            "updated": r.get::<_, i64>(8)?, "updated_by": r.get::<_, String>(9)?,
        }))
    }

    const PAGE_COLS: &'static str = "id,slug,title,description,status,in_nav,nav_order,modules,updated,updated_by";

    pub fn pages(&self) -> Vec<Value> {
        let c = self.c();
        let sql = format!("SELECT {} FROM pages ORDER BY nav_order, id", Self::PAGE_COLS);
        let mut st = match c.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map([], Self::page_from).map(|it| it.filter_map(Result::ok).collect()).unwrap_or_default()
    }

    pub fn page(&self, id: i64) -> Option<Value> {
        let sql = format!("SELECT {} FROM pages WHERE id=?1", Self::PAGE_COLS);
        self.c().query_row(&sql, [id], Self::page_from).ok()
    }

    pub fn page_by_slug(&self, slug: &str) -> Option<Value> {
        let sql = format!("SELECT {} FROM pages WHERE slug=?1", Self::PAGE_COLS);
        self.c().query_row(&sql, [slug], Self::page_from).ok()
    }

    pub fn page_count(&self) -> i64 {
        self.c().query_row("SELECT COUNT(*) FROM pages", [], |r| r.get(0)).unwrap_or(0)
    }

    /// Insert (`id` = None) or update a page; the previous version is kept as a revision (last 25).
    #[allow(clippy::too_many_arguments)]
    pub fn save_page(&self, id: Option<i64>, slug: &str, title: &str, description: &str, status: &str, in_nav: bool, nav_order: i64, modules: &str, user: &str, now: i64) -> Result<i64, String> {
        let c = self.c();
        match id {
            None => {
                c.execute(
                    "INSERT INTO pages(slug,title,description,status,in_nav,nav_order,modules,updated,updated_by) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                    params![slug, title, description, status, in_nav as i64, nav_order, modules, now, user],
                )
                .map_err(|e| if e.to_string().contains("UNIQUE") { "that address (slug) is already used".to_string() } else { "storage error".to_string() })?;
                Ok(c.last_insert_rowid())
            }
            Some(id) => {
                let prev: Option<String> = c
                    .query_row("SELECT json_object('slug',slug,'title',title,'description',description,'status',status,'in_nav',in_nav,'nav_order',nav_order,'modules',json(modules)) FROM pages WHERE id=?1", [id], |r| r.get(0))
                    .ok();
                let n = c
                    .execute(
                        "UPDATE pages SET slug=?2,title=?3,description=?4,status=?5,in_nav=?6,nav_order=?7,modules=?8,updated=?9,updated_by=?10 WHERE id=?1",
                        params![id, slug, title, description, status, in_nav as i64, nav_order, modules, now, user],
                    )
                    .map_err(|e| if e.to_string().contains("UNIQUE") { "that address (slug) is already used".to_string() } else { "storage error".to_string() })?;
                if n == 0 {
                    return Err("page not found".into());
                }
                if let Some(p) = prev {
                    let _ = c.execute("INSERT INTO revisions(page_id,ts,user,snapshot) VALUES(?1,?2,?3,?4)", params![id, now, user, p]);
                    let _ = c.execute("DELETE FROM revisions WHERE page_id=?1 AND id NOT IN (SELECT id FROM revisions WHERE page_id=?1 ORDER BY id DESC LIMIT 25)", [id]);
                }
                Ok(id)
            }
        }
    }

    pub fn delete_page(&self, id: i64) -> usize {
        let c = self.c();
        let _ = c.execute("DELETE FROM revisions WHERE page_id=?1", [id]);
        c.execute("DELETE FROM pages WHERE id=?1", [id]).unwrap_or(0)
    }

    pub fn revisions(&self, page_id: i64) -> Vec<Value> {
        let c = self.c();
        let mut st = match c.prepare("SELECT id,ts,user FROM revisions WHERE page_id=?1 ORDER BY id DESC LIMIT 25") {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        st.query_map([page_id], |r| Ok(serde_json::json!({"id": r.get::<_, i64>(0)?, "ts": r.get::<_, i64>(1)?, "user": r.get::<_, String>(2)?})))
            .map(|it| it.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    pub fn revision(&self, id: i64) -> Option<(i64, Value)> {
        self.c()
            .query_row("SELECT page_id,snapshot FROM revisions WHERE id=?1", [id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .ok()
            .and_then(|(p, s)| serde_json::from_str(&s).ok().map(|v| (p, v)))
    }

    pub fn stats(&self, now: i64) -> Value {
        let day = now - 86_400;
        let (events, sessions, ev24, se24, active, oldest): (i64, i64, i64, i64, i64, Option<i64>) = {
            let c = self.c();
            let q = |sql: &str, p: i64| c.query_row(sql, [p], |r| r.get::<_, i64>(0)).unwrap_or(0);
            (
                q("SELECT COUNT(*) FROM events WHERE ?1 > -1", 0),
                q("SELECT COUNT(*) FROM sessions WHERE ?1 > -1", 0),
                q("SELECT COUNT(*) FROM events WHERE ts >= ?1", day),
                q("SELECT COUNT(*) FROM sessions WHERE last_seen >= ?1", day),
                q("SELECT COUNT(*) FROM sessions WHERE last_seen >= ?1", now - 300),
                c.query_row("SELECT MIN(ts) FROM events", [], |r| r.get(0)).ok().flatten(),
            )
        };
        let names = self.top("SELECT name, COUNT(*) FROM events WHERE ts >= ?1 AND ?2 > 0 GROUP BY name ORDER BY 2 DESC LIMIT 25", now, 0);
        let templates = self.top("SELECT json_extract(props,'$.id'), COUNT(*) FROM events WHERE name='template_selected' AND ts >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 2 DESC LIMIT 12", now, 0);
        let exports = self.top("SELECT json_extract(props,'$.kind'), COUNT(*) FROM events WHERE name='export' AND ts >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 2 DESC", now, 0);
        let langs = self.top("SELECT lang, COUNT(*) FROM sessions WHERE last_seen >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 2 DESC LIMIT 12", now, 0);
        let platforms = self.top("SELECT platform, COUNT(*) FROM sessions WHERE last_seen >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 2 DESC", now, 0);
        let daily = self.top("SELECT strftime('%Y-%m-%d', ts,'unixepoch'), COUNT(*) FROM events WHERE ts >= ?1 AND ?2 > 0 GROUP BY 1 ORDER BY 1", now, 0);
        serde_json::json!({
            "events": events, "sessions": sessions, "events_24h": ev24, "sessions_24h": se24,
            "active_now": active, "oldest_event": oldest,
            "live": self.live(now),
            "by_name": names, "templates": templates, "exports": exports, "languages": langs,
            "platforms": platforms, "daily": daily,
        })
    }
}
