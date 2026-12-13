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
             CREATE INDEX IF NOT EXISTS ea_ts ON earnings(ts);",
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
