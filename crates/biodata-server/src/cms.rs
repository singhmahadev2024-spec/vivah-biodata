//! Accounts, audit trail, the website editor API and the public marketing website.

use crate::{audit, auth, authed, err, now, rand_hex, site, AppState, Principal};
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

const SITE_SETTINGS: &str = "site_settings";

// ───────────────────────── accounts ─────────────────────────

pub async fn users_list(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false, "users");
    Json(json!({ "users": st.db.users(), "perms": auth::PERMS, "roles": auth::ROLES })).into_response()
}

/// An account may only hand out permissions it has itself.
fn may_grant(who: &Principal, role: &str, perms: &str) -> bool {
    auth::effective(role, perms).iter().all(|p| who.can(p))
}

fn perms_csv(v: &[String]) -> String {
    v.iter().filter(|p| auth::PERMS.contains(&p.as_str())).cloned().collect::<Vec<_>>().join(",")
}

#[derive(Deserialize)]
pub struct NewUser {
    username: String,
    password: String,
    role: String,
    #[serde(default)]
    perms: Vec<String>,
}

fn new_hash(pw: &str) -> String {
    auth::hash_password(pw, &rand_hex(12))
}

pub async fn users_add(State(st): State<AppState>, h: HeaderMap, Json(u): Json<NewUser>) -> Response {
    let who = guard!(st, h, true, "users");
    let Some(name) = auth::clean_username(&u.username) else {
        return err(StatusCode::BAD_REQUEST, "username: 3–32 letters, digits, . _ - (not “owner”)");
    };
    if u.password.chars().count() < 10 {
        return err(StatusCode::BAD_REQUEST, "password must have at least 10 characters");
    }
    if !auth::ROLES.contains(&u.role.as_str()) {
        return err(StatusCode::BAD_REQUEST, "unknown role");
    }
    let perms = if u.role == "custom" { perms_csv(&u.perms) } else { String::new() };
    if !may_grant(&who, &u.role, &perms) {
        return err(StatusCode::FORBIDDEN, "you cannot give permissions you do not have yourself");
    }
    match st.db.create_user(&name, &new_hash(&u.password), &u.role, &perms, now()) {
        Ok(id) => {
            audit(&st, &who.name, "user_create", &format!("{name} ({})", u.role));
            Json(json!({ "ok": true, "id": id })).into_response()
        }
        Err(e) => err(StatusCode::CONFLICT, &e),
    }
}

#[derive(Deserialize)]
pub struct EditUser {
    role: Option<String>,
    perms: Option<Vec<String>>,
    disabled: Option<bool>,
    password: Option<String>,
}

fn find_user(st: &AppState, id: i64) -> Option<Value> {
    st.db.users().into_iter().find(|u| u["id"] == id)
}

fn target_perms(u: &Value) -> String {
    u["perms"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(",")).unwrap_or_default()
}

/// Sign the person out everywhere (after their rights or password changed).
fn drop_sessions(st: &AppState, uid: i64) {
    st.guards.lock().unwrap_or_else(|e| e.into_inner()).tokens.retain(|_, s| s.who.uid != uid);
}

pub async fn users_update(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>, Json(e): Json<EditUser>) -> Response {
    let who = guard!(st, h, true, "users");
    let Some(user) = find_user(&st, id) else { return err(StatusCode::NOT_FOUND, "no such account") };
    let uname = user["username"].as_str().unwrap_or("").to_string();
    let cur_role = user["role"].as_str().unwrap_or("viewer").to_string();
    let cur_perms = target_perms(&user);
    if !may_grant(&who, &cur_role, &cur_perms) {
        return err(StatusCode::FORBIDDEN, "this account has more rights than yours");
    }
    if id == who.uid && (e.role.is_some() || e.perms.is_some() || e.disabled == Some(true)) {
        return err(StatusCode::BAD_REQUEST, "you cannot change your own rights or switch yourself off");
    }
    let role = e.role.clone().unwrap_or_else(|| cur_role.clone());
    if !auth::ROLES.contains(&role.as_str()) {
        return err(StatusCode::BAD_REQUEST, "unknown role");
    }
    let perms = match (&e.perms, role.as_str()) {
        (_, r) if r != "custom" => String::new(),
        (Some(p), _) => perms_csv(p),
        (None, _) => cur_perms.clone(),
    };
    if (e.role.is_some() || e.perms.is_some()) && !may_grant(&who, &role, &perms) {
        return err(StatusCode::FORBIDDEN, "you cannot give permissions you do not have yourself");
    }
    let hash = match &e.password {
        Some(p) if p.chars().count() < 10 => return err(StatusCode::BAD_REQUEST, "password must have at least 10 characters"),
        Some(p) => Some(new_hash(p)),
        None => None,
    };
    let changed_rights = e.role.is_some() || e.perms.is_some();
    st.db.update_user(
        id,
        e.role.as_deref(),
        if changed_rights { Some(perms.as_str()) } else { None },
        e.disabled,
        hash.as_deref(),
    );
    if changed_rights || e.disabled.is_some() || hash.is_some() {
        drop_sessions(&st, id);
    }
    audit(&st, &who.name, "user_update", &format!("{uname}: {}", [e.role.as_ref().map(|r| format!("role {r}")), e.perms.as_ref().map(|_| "permissions".into()), e.disabled.map(|d| if d { "switched off".into() } else { "switched on".into() }), hash.as_ref().map(|_| "password".into())].into_iter().flatten().collect::<Vec<String>>().join(", ")));
    Json(json!({ "ok": true })).into_response()
}

pub async fn users_delete(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    let who = guard!(st, h, true, "users");
    if id == who.uid {
        return err(StatusCode::BAD_REQUEST, "you cannot delete your own account");
    }
    let Some(user) = find_user(&st, id) else { return err(StatusCode::NOT_FOUND, "no such account") };
    if !may_grant(&who, user["role"].as_str().unwrap_or(""), &target_perms(&user)) {
        return err(StatusCode::FORBIDDEN, "this account has more rights than yours");
    }
    st.db.delete_user(id);
    drop_sessions(&st, id);
    audit(&st, &who.name, "user_delete", user["username"].as_str().unwrap_or(""));
    Json(json!({ "ok": true })).into_response()
}

#[derive(Deserialize, Default)]
pub struct AuditQ {
    limit: Option<i64>,
}

pub async fn audit_list(State(st): State<AppState>, h: HeaderMap, Query(q): Query<AuditQ>) -> Response {
    guard!(st, h, false, "users");
    Json(st.db.audit(q.limit.unwrap_or(300).clamp(1, 1000))).into_response()
}

// ───────────────────────── website editor ─────────────────────────

fn settings(st: &AppState) -> Value {
    site::merge_settings(st.db.kv_get(SITE_SETTINGS).as_deref())
}

pub async fn site_schema(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false, "site_view");
    Json(json!({ "modules": site::schema_json(), "reserved": site::RESERVED, "anims": site::ANIMS })).into_response()
}

pub async fn pages_list(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false, "site_view");
    let rows: Vec<Value> = st
        .db
        .pages()
        .into_iter()
        .map(|mut p| {
            let n = p["modules"].as_array().map(|a| a.len()).unwrap_or(0);
            p["modules"] = json!(n);
            p
        })
        .collect();
    Json(rows).into_response()
}

pub async fn page_get(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    guard!(st, h, false, "site_view");
    match st.db.page(id) {
        Some(p) => Json(p).into_response(),
        None => err(StatusCode::NOT_FOUND, "no such page"),
    }
}

#[derive(Deserialize)]
pub struct PageBody {
    #[serde(default)]
    slug: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    in_nav: bool,
    #[serde(default)]
    nav_order: i64,
    #[serde(default)]
    modules: Value,
}

struct Clean {
    slug: String,
    title: String,
    description: String,
    status: String,
    in_nav: bool,
    nav_order: i64,
    modules: Value,
}

fn clean_page(b: &PageBody, existing_slug: Option<&str>) -> Result<Clean, Response> {
    let mut slug = site::clean_slug(&b.slug);
    if existing_slug == Some("home") {
        slug = "home".into();
    }
    if slug.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "the page address (slug) is required"));
    }
    if site::RESERVED.contains(&slug.as_str()) {
        return Err(err(StatusCode::BAD_REQUEST, "that address is reserved for the system – choose another"));
    }
    let title = site::text(&b.title, 80);
    if title.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "the page title is required"));
    }
    Ok(Clean {
        slug,
        title,
        description: site::text(&b.description, 200),
        status: if b.status == "published" { "published".into() } else { "draft".into() },
        in_nav: b.in_nav,
        nav_order: b.nav_order.clamp(0, 1000),
        modules: site::clean_modules(&b.modules),
    })
}

/// People without “publish” may only create and edit drafts.
fn publish_check(who: &Principal, new_status: &str, old_status: Option<&str>) -> Result<(), Response> {
    if who.can("site_publish") {
        return Ok(());
    }
    if new_status == "published" || old_status == Some("published") {
        return Err(err(StatusCode::FORBIDDEN, "you can edit drafts only – ask someone with the “publish website” permission"));
    }
    Ok(())
}

pub async fn page_create(State(st): State<AppState>, h: HeaderMap, Json(b): Json<PageBody>) -> Response {
    let who = guard!(st, h, true, "site_edit");
    let c = match clean_page(&b, None) {
        Ok(c) => c,
        Err(e) => return e,
    };
    if let Err(e) = publish_check(&who, &c.status, None) {
        return e;
    }
    match st.db.save_page(None, &c.slug, &c.title, &c.description, &c.status, c.in_nav, c.nav_order, &c.modules.to_string(), &who.name, now()) {
        Ok(id) => {
            audit(&st, &who.name, "page_create", &format!("/{} ({})", c.slug, c.status));
            Json(json!({ "ok": true, "id": id })).into_response()
        }
        Err(e) => err(StatusCode::CONFLICT, &e),
    }
}

pub async fn page_update(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>, Json(b): Json<PageBody>) -> Response {
    let who = guard!(st, h, true, "site_edit");
    let Some(old) = st.db.page(id) else { return err(StatusCode::NOT_FOUND, "no such page") };
    let old_slug = old["slug"].as_str().unwrap_or("");
    let c = match clean_page(&b, Some(old_slug)) {
        Ok(c) => c,
        Err(e) => return e,
    };
    if let Err(e) = publish_check(&who, &c.status, old["status"].as_str()) {
        return e;
    }
    match st.db.save_page(Some(id), &c.slug, &c.title, &c.description, &c.status, c.in_nav, c.nav_order, &c.modules.to_string(), &who.name, now()) {
        Ok(_) => {
            let what = if old["status"] != c.status.as_str() { format!("/{} → {}", c.slug, c.status) } else { format!("/{}", c.slug) };
            audit(&st, &who.name, "page_update", &what);
            Json(json!({ "ok": true, "id": id })).into_response()
        }
        Err(e) => err(StatusCode::CONFLICT, &e),
    }
}

pub async fn page_delete(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    let who = guard!(st, h, true, "site_edit");
    let Some(old) = st.db.page(id) else { return err(StatusCode::NOT_FOUND, "no such page") };
    if old["slug"] == "home" {
        return err(StatusCode::BAD_REQUEST, "the home page cannot be deleted (you can edit it or hide it as a draft)");
    }
    if let Err(e) = publish_check(&who, "draft", old["status"].as_str()) {
        return e;
    }
    st.db.delete_page(id);
    audit(&st, &who.name, "page_delete", &format!("/{}", old["slug"].as_str().unwrap_or("")));
    Json(json!({ "ok": true })).into_response()
}

pub async fn page_duplicate(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    let who = guard!(st, h, true, "site_edit");
    let Some(p) = st.db.page(id) else { return err(StatusCode::NOT_FOUND, "no such page") };
    let base = format!("{}-copy", p["slug"].as_str().unwrap_or("page"));
    let existing: Vec<String> = st.db.pages().iter().filter_map(|x| x["slug"].as_str().map(str::to_string)).collect();
    let mut slug = base.clone();
    let mut n = 2;
    while existing.contains(&slug) {
        slug = format!("{base}-{n}");
        n += 1;
    }
    let title = site::text(&format!("{} (copy)", p["title"].as_str().unwrap_or("Page")), 80);
    match st.db.save_page(None, &slug, &title, p["description"].as_str().unwrap_or(""), "draft", false, 500, &p["modules"].to_string(), &who.name, now()) {
        Ok(new_id) => {
            audit(&st, &who.name, "page_duplicate", &format!("/{} → /{slug}", p["slug"].as_str().unwrap_or("")));
            Json(json!({ "ok": true, "id": new_id })).into_response()
        }
        Err(e) => err(StatusCode::CONFLICT, &e),
    }
}

pub async fn revisions_list(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Response {
    guard!(st, h, false, "site_view");
    Json(st.db.revisions(id)).into_response()
}

pub async fn revision_restore(State(st): State<AppState>, h: HeaderMap, Path(rid): Path<i64>) -> Response {
    let who = guard!(st, h, true, "site_edit");
    let Some((page_id, snap)) = st.db.revision(rid) else { return err(StatusCode::NOT_FOUND, "no such version") };
    let Some(cur) = st.db.page(page_id) else { return err(StatusCode::NOT_FOUND, "the page no longer exists") };
    let body = PageBody {
        slug: snap["slug"].as_str().unwrap_or("").into(),
        title: snap["title"].as_str().unwrap_or("").into(),
        description: snap["description"].as_str().unwrap_or("").into(),
        // a restored version always comes back as a draft, so nothing goes live by accident
        status: "draft".into(),
        in_nav: snap["in_nav"].as_bool().unwrap_or_else(|| snap["in_nav"].as_i64().unwrap_or(0) != 0),
        nav_order: snap["nav_order"].as_i64().unwrap_or(100),
        modules: snap["modules"].clone(),
    };
    let c = match clean_page(&body, cur["slug"].as_str()) {
        Ok(c) => c,
        Err(e) => return e,
    };
    if let Err(e) = publish_check(&who, "draft", cur["status"].as_str()) {
        return e;
    }
    match st.db.save_page(Some(page_id), &c.slug, &c.title, &c.description, "draft", c.in_nav, c.nav_order, &c.modules.to_string(), &who.name, now()) {
        Ok(_) => {
            audit(&st, &who.name, "page_restore", &format!("/{}", c.slug));
            Json(json!({ "ok": true, "id": page_id })).into_response()
        }
        Err(e) => err(StatusCode::CONFLICT, &e),
    }
}

pub async fn settings_get(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false, "site_view");
    Json(settings(&st)).into_response()
}

pub async fn settings_put(State(st): State<AppState>, h: HeaderMap, Json(v): Json<Value>) -> Response {
    let who = guard!(st, h, true, "site_publish");
    let clean = site::clean_settings(&v);
    st.db.kv_set(SITE_SETTINGS, &clean.to_string());
    audit(&st, &who.name, "site_settings", "");
    Json(clean).into_response()
}

/// Stores an unsaved page for ten minutes and returns the address to open it at.
pub async fn preview_create(State(st): State<AppState>, h: HeaderMap, Json(b): Json<PageBody>) -> Response {
    guard!(st, h, true, "site_view");
    let slug = site::clean_slug(&b.slug);
    let page = json!({
        "slug": if slug.is_empty() { "preview".to_string() } else { slug },
        "title": site::text(&b.title, 80), "description": site::text(&b.description, 200),
        "status": "draft", "in_nav": b.in_nav, "nav_order": b.nav_order, "modules": site::clean_modules(&b.modules),
    });
    let tok = rand_hex(12);
    let t = now();
    let mut g = st.guards.lock().unwrap_or_else(|e| e.into_inner());
    g.previews.retain(|_, (exp, _)| *exp > t);
    if g.previews.len() >= 50 {
        return err(StatusCode::TOO_MANY_REQUESTS, "too many previews open – try again in a minute");
    }
    g.previews.insert(tok.clone(), (t + 600, page));
    Json(json!({ "url": format!("/preview/{tok}") })).into_response()
}

/// Finished page as a standalone file for GitHub Pages (or any static host).
pub async fn export_page(State(st): State<AppState>, h: HeaderMap, Json(b): Json<PageBody>) -> Response {
    guard!(st, h, true, "site_view");
    let slug = site::clean_slug(&b.slug);
    let slug = if slug.is_empty() { "home".to_string() } else { slug };
    let page = json!({
        "slug": slug, "title": site::text(&b.title, 80), "description": site::text(&b.description, 200),
        "status": "published", "in_nav": false, "nav_order": 0, "modules": site::clean_modules(&b.modules),
    });
    let stg = settings(&st);
    let cx = site::Ctx { settings: &stg, nav: Vec::new(), base: String::new(), preview: false };
    let html = site::render_page(&page, &cx)
        .replace("href=\"/assets/aos.css\"", "href=\"landing/aos.css\"")
        .replace("src=\"/assets/aos.js\"", "src=\"landing/aos.js\"")
        .replace("src=\"/assets/site.js\"", "src=\"landing/site.js\"");
    let name = if slug == "home" { "index.html".to_string() } else { format!("{slug}.html") };
    Json(json!({ "filename": name, "html": html })).into_response()
}

pub async fn preview_show(State(st): State<AppState>, h: HeaderMap, Path(tok): Path<String>) -> Response {
    if let Err(e) = authed(&st, &h, false, "site_view") {
        return e;
    }
    let page = st.guards.lock().unwrap_or_else(|e| e.into_inner()).previews.get(&tok).filter(|(exp, _)| *exp > now()).map(|(_, p)| p.clone());
    let Some(page) = page else { return html_response(StatusCode::NOT_FOUND, "<p style=\"font:16px system-ui;padding:2rem\">This preview has expired – open it again from the editor.</p>".into(), false) };
    let stg = settings(&st);
    let nav = nav_items(&st);
    let cx = site::Ctx { settings: &stg, nav, base: String::new(), preview: true };
    html_response(StatusCode::OK, site::render_page(&page, &cx), false)
}

// ───────────────────────── route catalogue ─────────────────────────

/// Every route of the server: (method, path, area, permission, what it does).
const ROUTES: &[(&str, &str, &str, &str, &str)] = &[
    ("GET", "/", "Website", "public", "Home page (the page with address “home”)"),
    ("GET", "/{page}", "Website", "public", "Any published website page"),
    ("GET", "/assets/{name}", "Website", "public", "Bundled animation library (AOS) and site script"),
    ("GET", "/sitemap.xml", "Website", "public", "Sitemap listing published pages"),
    ("GET", "/robots.txt", "Website", "public", "Search-engine rules (follows the “allow indexing” setting)"),
    ("POST", "/api/admin/site/export", "Website", "site_view", "Export a page as a standalone file for GitHub Pages / static hosting"),
    ("GET", "/preview/{token}", "Website", "site_view", "Preview of an unsaved page (expires after 10 minutes)"),
    ("GET", "/healthz", "System", "public", "Health check for the host"),
    ("POST", "/api/events", "Collector", "public", "Receives anonymous usage events from the apps"),
    ("GET", "/admin", "Admin", "public", "The admin panel page"),
    ("GET", "/admin.js", "Admin", "public", "Admin panel script"),
    ("GET", "/site-admin.js", "Admin", "public", "Website editor script"),
    ("POST", "/api/admin/login", "Accounts", "public", "Sign in"),
    ("POST", "/api/admin/logout", "Accounts", "any", "Sign out"),
    ("GET", "/api/admin/config", "Accounts", "any", "Who am I, my permissions, retention info"),
    ("GET", "/api/admin/users", "Accounts", "users", "List accounts"),
    ("POST", "/api/admin/users", "Accounts", "users", "Create an account"),
    ("PUT", "/api/admin/users/{id}", "Accounts", "users", "Change role, permissions, password or switch off"),
    ("DELETE", "/api/admin/users/{id}", "Accounts", "users", "Delete an account"),
    ("GET", "/api/admin/audit", "Accounts", "users", "Audit trail of admin actions"),
    ("GET", "/api/admin/stats", "Activity", "view", "Overview numbers and charts"),
    ("GET", "/api/admin/live", "Activity", "view", "Live visitors"),
    ("GET", "/api/admin/sessions", "Activity", "view", "List sessions"),
    ("DELETE", "/api/admin/sessions/{id}", "Activity", "delete", "Delete a session and its events"),
    ("GET", "/api/admin/events", "Activity", "view", "List events"),
    ("DELETE", "/api/admin/events/{id}", "Activity", "delete", "Delete one event"),
    ("POST", "/api/admin/purge", "Activity", "delete", "Delete older or all activity data"),
    ("GET", "/api/admin/export.csv", "Activity", "view", "Download events as CSV"),
    ("GET", "/api/admin/earnings", "Earnings", "view", "List earnings and totals"),
    ("POST", "/api/admin/earnings", "Earnings", "edit", "Add an earning"),
    ("DELETE", "/api/admin/earnings/{id}", "Earnings", "delete", "Delete an earning"),
    ("GET", "/api/admin/earnings.csv", "Earnings", "view", "Download earnings as CSV"),
    ("GET", "/api/admin/site/schema", "Website editor", "site_view", "Module catalogue for the editor"),
    ("GET", "/api/admin/site/pages", "Website editor", "site_view", "List pages"),
    ("POST", "/api/admin/site/pages", "Website editor", "site_edit", "Create a page"),
    ("GET", "/api/admin/site/pages/{id}", "Website editor", "site_view", "Read a page with its modules"),
    ("PUT", "/api/admin/site/pages/{id}", "Website editor", "site_edit", "Save a page (publishing needs site_publish)"),
    ("DELETE", "/api/admin/site/pages/{id}", "Website editor", "site_edit", "Delete a page"),
    ("POST", "/api/admin/site/pages/{id}/duplicate", "Website editor", "site_edit", "Copy a page as a draft"),
    ("GET", "/api/admin/site/pages/{id}/revisions", "Website editor", "site_view", "Earlier versions of a page"),
    ("POST", "/api/admin/site/revisions/{id}/restore", "Website editor", "site_edit", "Bring back an earlier version (as a draft)"),
    ("GET", "/api/admin/site/settings", "Website editor", "site_view", "Site-wide settings"),
    ("PUT", "/api/admin/site/settings", "Website editor", "site_publish", "Change site-wide settings (branding, links, SEO)"),
    ("POST", "/api/admin/site/preview", "Website editor", "site_view", "Create a preview of an unsaved page"),
    ("GET", "/api/admin/routes", "Website editor", "any", "This list"),
];

pub async fn routes_list(State(st): State<AppState>, h: HeaderMap) -> Response {
    guard!(st, h, false, "");
    let system: Vec<Value> = ROUTES.iter().map(|(m, p, a, perm, d)| json!({ "method": m, "path": p, "area": a, "perm": perm, "desc": d })).collect();
    let pages: Vec<Value> = st
        .db
        .pages()
        .into_iter()
        .map(|p| {
            let slug = p["slug"].as_str().unwrap_or("");
            json!({ "path": if slug == "home" { "/".to_string() } else { format!("/{slug}") }, "title": p["title"], "status": p["status"], "in_nav": p["in_nav"], "id": p["id"] })
        })
        .collect();
    Json(json!({ "system": system, "pages": pages })).into_response()
}

// ───────────────────────── public website ─────────────────────────

fn nav_items(st: &AppState) -> Vec<(String, String)> {
    st.db
        .pages()
        .into_iter()
        .filter(|p| p["status"] == "published" && p["in_nav"] == true)
        .map(|p| (p["slug"].as_str().unwrap_or("").to_string(), p["title"].as_str().unwrap_or("").to_string()))
        .collect()
}

fn html_response(code: StatusCode, body: String, cacheable: bool) -> Response {
    let mut r = (code, [(header::CONTENT_TYPE, "text/html; charset=utf-8")], body).into_response();
    let h = r.headers_mut();
    h.insert(
        "content-security-policy",
        "default-src 'none'; script-src 'self'; img-src https: data: 'self'; style-src 'self' 'unsafe-inline'; frame-src https://www.youtube-nocookie.com; base-uri 'none'; form-action 'none'; frame-ancestors 'self'"
            .parse()
            .unwrap(),
    );
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.insert("referrer-policy", "strict-origin-when-cross-origin".parse().unwrap());
    h.insert("cache-control", if cacheable { "public, max-age=60" } else { "no-store" }.parse().unwrap());
    if !cacheable {
        h.insert("x-robots-tag", "noindex".parse().unwrap());
    }
    r
}

fn origin(h: &HeaderMap, stg: &Value) -> String {
    let host = h.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    let local = host.starts_with("localhost") || host.starts_with("127.") || host.starts_with("[::1]");
    let proto = h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).unwrap_or(if local { "http" } else { "https" });
    let host: String = host.chars().filter(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(*c)).collect();
    site::base_url(stg, &host, if proto == "http" { "http" } else { "https" })
}

fn serve(st: &AppState, h: &HeaderMap, slug: &str) -> Response {
    let stg = settings(st);
    let cx = site::Ctx { settings: &stg, nav: nav_items(st), base: origin(h, &stg), preview: false };
    match st.db.page_by_slug(slug).filter(|p| p["status"] == "published") {
        Some(p) => html_response(StatusCode::OK, site::render_page(&p, &cx), true),
        None => html_response(StatusCode::NOT_FOUND, site::render_404(&cx), false),
    }
}

pub async fn public_home(State(st): State<AppState>, h: HeaderMap) -> Response {
    serve(&st, &h, "home")
}

pub async fn public_page(State(st): State<AppState>, h: HeaderMap, Path(slug): Path<String>) -> Response {
    if slug == "home" {
        return (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, "/")]).into_response();
    }
    serve(&st, &h, &slug)
}

pub async fn not_found(State(st): State<AppState>, h: HeaderMap) -> Response {
    let stg = settings(&st);
    let cx = site::Ctx { settings: &stg, nav: nav_items(&st), base: origin(&h, &stg), preview: false };
    html_response(StatusCode::NOT_FOUND, site::render_404(&cx), false)
}

pub async fn sitemap_xml(State(st): State<AppState>, h: HeaderMap) -> Response {
    let stg = settings(&st);
    let body = site::sitemap(&st.db.pages(), &origin(&h, &stg));
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=300")], body).into_response()
}

pub async fn robots_txt(State(st): State<AppState>, h: HeaderMap) -> Response {
    let stg = settings(&st);
    let index = stg["seo_robots_index"].as_bool().unwrap_or(true);
    let base = origin(&h, &stg);
    let mut body = String::from("User-agent: *\n");
    body.push_str(if index { "Allow: /\n" } else { "Disallow: /\n" });
    body.push_str("Disallow: /admin\nDisallow: /api/\nDisallow: /preview/\n");
    if index && !base.is_empty() {
        body.push_str(&format!("Sitemap: {base}/sitemap.xml\n"));
    }
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=300")], body).into_response()
}

/// First start: fill the website with the default pages so it is live immediately.
pub fn seed(st: &AppState) {
    if st.db.page_count() > 0 {
        return;
    }
    for (slug, title, desc, in_nav, order, modules) in site::default_pages() {
        let _ = st.db.save_page(None, slug, title, desc, "published", in_nav, order, &modules.to_string(), "system", now());
    }
}

/// Static files for the public site (AOS 2.3.4, MIT, plus our small starter script).
pub async fn asset(State(st): State<AppState>, h: HeaderMap, Path(name): Path<String>) -> Response {
    let (ct, body) = match name.as_str() {
        "aos.js" => ("text/javascript; charset=utf-8", include_str!("assets/aos.js")),
        "aos.css" => ("text/css; charset=utf-8", include_str!("assets/aos.css")),
        "site.js" => ("text/javascript; charset=utf-8", include_str!("assets/site.js")),
        "AOS-LICENSE.txt" => ("text/plain; charset=utf-8", include_str!("assets/AOS-LICENSE.txt")),
        _ => return not_found(State(st), h).await,
    };
    (
        [(header::CONTENT_TYPE, ct), (header::CACHE_CONTROL, "public, max-age=86400"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")],
        body,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{new_state, Config};

    fn who(perms: &[&str]) -> Principal {
        Principal { uid: 5, name: "t".into(), perms: perms.iter().map(|p| p.to_string()).collect() }
    }

    fn state() -> AppState {
        new_state(crate::db::Db::open(":memory:").unwrap(), Config { password: "correct-horse-battery".into(), retention_secs: 60, cookie_secure: false, max_events: 10 })
    }

    #[test]
    fn nobody_can_hand_out_rights_they_lack() {
        let editor = who(&["view", "site_view", "site_edit"]);
        assert!(may_grant(&editor, "viewer", ""));
        assert!(!may_grant(&editor, "admin", ""));
        assert!(!may_grant(&editor, "custom", "view,delete"));
        assert!(may_grant(&who(&["view", "delete"]), "custom", "delete,view,bogus"));
    }

    #[test]
    fn only_publishers_make_pages_live() {
        let editor = who(&["site_edit"]);
        assert!(publish_check(&editor, "draft", Some("draft")).is_ok());
        assert!(publish_check(&editor, "published", None).is_err());
        assert!(publish_check(&editor, "draft", Some("published")).is_err(), "cannot touch a live page");
        assert!(publish_check(&who(&["site_edit", "site_publish"]), "published", Some("published")).is_ok());
    }

    #[test]
    fn page_input_is_checked() {
        let body = |slug: &str, title: &str| PageBody { slug: slug.into(), title: title.into(), description: String::new(), status: "published".into(), in_nav: true, nav_order: 5000, modules: json!([{"type":"text","title":"x"},{"type":"nope"}]) };
        assert!(clean_page(&body("admin", "A"), None).is_err(), "reserved address");
        assert!(clean_page(&body("", "A"), None).is_err());
        assert!(clean_page(&body("ok", " "), None).is_err());
        let c = clean_page(&body("About Us!", "About"), None).ok().unwrap();
        assert_eq!((c.slug.as_str(), c.nav_order, c.modules.as_array().unwrap().len()), ("about-us", 1000, 1));
        assert_eq!(clean_page(&body("renamed", "Home"), Some("home")).ok().unwrap().slug, "home", "home keeps its address");
    }

    #[test]
    fn first_start_publishes_the_default_site_once() {
        let st = state();
        seed(&st);
        let n = st.db.page_count();
        assert!(n >= 4);
        assert!(st.db.page_by_slug("home").unwrap()["status"] == "published");
        seed(&st);
        assert_eq!(st.db.page_count(), n, "seeding never overwrites an edited site");
        assert!(!nav_items(&st).is_empty());
    }

    #[test]
    fn revisions_keep_earlier_versions() {
        let st = state();
        let id = st.db.save_page(None, "a", "A", "", "published", true, 1, "[]", "t", 1).unwrap();
        st.db.save_page(Some(id), "a", "A2", "", "published", true, 1, "[{\"type\":\"text\"}]", "t", 2).unwrap();
        let revs = st.db.revisions(id);
        assert_eq!(revs.len(), 1);
        let (pid, snap) = st.db.revision(revs[0]["id"].as_i64().unwrap()).unwrap();
        assert_eq!((pid, snap["title"].as_str()), (id, Some("A")));
    }
}
