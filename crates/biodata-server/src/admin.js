(function () {
  "use strict";
  var $ = function (id) { return document.getElementById(id); };
  var HDR = { "x-requested-with": "admin", "content-type": "application/json" };
  var cfg = { retention_seconds: 604800 };
  var tab = "overview", timer = null;

  function api(method, url, body) {
    return fetch(url, { method: method, headers: HDR, credentials: "same-origin", body: body ? JSON.stringify(body) : undefined })
      .then(function (r) {
        if (r.status === 401) { showLogin(); throw new Error("login"); }
        return r.json().catch(function () { return {}; }).then(function (j) { if (!r.ok) throw new Error(j.error || r.status); return j; });
      });
  }

  function el(tag, attrs, kids) {
    var e = document.createElement(tag);
    Object.keys(attrs || {}).forEach(function (k) {
      if (k === "text") e.textContent = attrs[k];
      else if (k === "on") Object.keys(attrs.on).forEach(function (ev) { e.addEventListener(ev, attrs.on[ev]); });
      else e.setAttribute(k, attrs[k]);
    });
    (kids || []).forEach(function (c) { e.appendChild(typeof c === "string" ? document.createTextNode(c) : c); });
    return e;
  }

  function when(ts) { return ts ? new Date(ts * 1000).toLocaleString() : "–"; }
  function ago(ts) {
    var s = Math.max(0, Math.floor(Date.now() / 1000) - ts);
    if (s < 90) return s + "s ago"; if (s < 5400) return Math.round(s / 60) + " min ago";
    if (s < 172800) return Math.round(s / 3600) + " h ago"; return Math.round(s / 86400) + " d ago";
  }
  function left(ts) {
    var s = ts + cfg.retention_seconds - Math.floor(Date.now() / 1000);
    if (s <= 0) return "deleting soon";
    if (s < 3600) return Math.ceil(s / 60) + " min"; if (s < 172800) return Math.round(s / 3600) + " h";
    return Math.round(s / 86400 * 10) / 10 + " d";
  }
  function props(p) { return Object.keys(p || {}).map(function (k) { return k + "=" + p[k]; }).join("  "); }

  function showLogin() { $("app").classList.add("hide"); $("login").classList.remove("hide"); stop(); }
  function showApp() { $("login").classList.add("hide"); $("app").classList.remove("hide"); }
  function stop() { if (timer) { clearInterval(timer); timer = null; } }

  function bars(title, rows) {
    var max = Math.max.apply(null, rows.map(function (r) { return r.n; }).concat([1]));
    var c = el("div", { "class": "card" }, [el("h2", { text: title })]);
    if (!rows.length) c.appendChild(el("div", { "class": "l", text: "No data yet", style: "color:#7b6a5e" }));
    rows.forEach(function (r) {
      var i = el("i", { style: "width:" + Math.round(r.n / max * 100) + "%" });
      c.appendChild(el("div", { "class": "bar" }, [el("div", { "class": "k", text: String(r.key), title: String(r.key) }), el("div", { "class": "t" }, [i]), el("div", { "class": "v", text: String(r.n) })]));
    });
    return c;
  }

  function overview(v) {
    return api("GET", "/api/admin/stats").then(function (s) {
      v.textContent = "";
      v.appendChild(el("div", { "class": "note", text: "Data is deleted automatically " + Math.round(cfg.retention_seconds / 86400 * 10) / 10 + " days after it was recorded. Only activity events are stored – never the biodata content or any personal details typed by users." }));
      var cards = el("div", { "class": "cards" });
      [["Active now (5 min)", s.active_now], ["Sessions (24 h)", s.sessions_24h], ["Events (24 h)", s.events_24h], ["Sessions stored", s.sessions], ["Events stored", s.events]].forEach(function (x) {
        cards.appendChild(el("div", { "class": "card" }, [el("div", { "class": "n", text: String(x[1]) }), el("div", { "class": "l", text: x[0] })]));
      });
      v.appendChild(cards);
      var g = el("div", { "class": "grid2" });
      g.appendChild(bars("Events per day", s.daily.map(function (d) { return { key: d.key, n: d.n }; })));
      g.appendChild(bars("What users do", s.by_name));
      g.appendChild(bars("Templates chosen", s.templates));
      g.appendChild(bars("Exports", s.exports));
      g.appendChild(bars("Languages (sessions)", s.languages));
      g.appendChild(bars("Platforms (sessions)", s.platforms));
      v.appendChild(g);
    });
  }

  function eventsTable(rows, withSession) {
    var t = el("table");
    t.appendChild(el("tr", {}, [el("th", { text: "Time" }), el("th", { text: "Event" }), el("th", { text: "Details" })].concat(withSession ? [el("th", { text: "Session" })] : [], [el("th", { text: "" })])));
    rows.forEach(function (e) {
      var del = el("button", { "class": "danger", text: "Delete", on: { click: function () { api("DELETE", "/api/admin/events/" + e.id).then(render); } } });
      t.appendChild(el("tr", {}, [el("td", { text: when(e.ts), title: ago(e.ts) }), el("td", {}, [el("span", { "class": "pill", text: e.name })]), el("td", { "class": "mono", text: props(e.props) })]
        .concat(withSession ? [el("td", { "class": "mono", text: e.session.slice(0, 10) + "…" })] : [], [el("td", {}, [del])])));
    });
    return el("div", { "class": "scroll" }, [t]);
  }

  var evFilter = "";
  function live(v) {
    var q = "/api/admin/events?limit=200" + (evFilter ? "&name=" + encodeURIComponent(evFilter) : "");
    return api("GET", q).then(function (rows) {
      v.textContent = "";
      var f = el("input", { placeholder: "Filter by event name, e.g. export", value: evFilter });
      f.addEventListener("change", function () { evFilter = f.value.trim(); render(); });
      v.appendChild(el("div", { "class": "tools" }, [f, el("span", { "class": "l", text: rows.length + " latest events – refreshes every 10 s" }), el("a", { "class": "btn", href: "/api/admin/export.csv", text: "Export CSV" })]));
      v.appendChild(eventsTable(rows, true));
    });
  }

  var sq = "", openSession = null;
  function sessions(v) {
    if (openSession) return sessionDetail(v);
    return api("GET", "/api/admin/sessions?limit=100&q=" + encodeURIComponent(sq)).then(function (rows) {
      v.textContent = "";
      var f = el("input", { placeholder: "Search session id, platform, language", value: sq });
      f.addEventListener("change", function () { sq = f.value.trim(); render(); });
      v.appendChild(el("div", { "class": "tools" }, [f]));
      var t = el("table");
      t.appendChild(el("tr", {}, ["Session", "Platform", "Lang", "App", "First seen", "Last seen", "Events", "Auto-delete in", ""].map(function (h) { return el("th", { text: h }); })));
      rows.forEach(function (s) {
        var open = el("button", { text: "View", on: { click: function () { openSession = s.id; render(); } } });
        var del = el("button", { "class": "danger", text: "Delete", on: { click: function () { if (confirm("Delete this session and all its events?")) api("DELETE", "/api/admin/sessions/" + encodeURIComponent(s.id)).then(render); } } });
        t.appendChild(el("tr", {}, [el("td", { "class": "mono", text: s.id.slice(0, 12) + "…" }), el("td", { text: s.platform }), el("td", { text: s.lang }), el("td", { text: s.version }),
          el("td", { text: when(s.first_seen) }), el("td", { text: when(s.last_seen), title: ago(s.last_seen) }), el("td", { text: String(s.events) }), el("td", { text: left(s.last_seen) }), el("td", {}, [open, " ", del])]));
      });
      v.appendChild(el("div", { "class": "scroll" }, [t]));
    });
  }

  function sessionDetail(v) {
    return api("GET", "/api/admin/events?limit=1000&session=" + encodeURIComponent(openSession)).then(function (rows) {
      v.textContent = "";
      var back = el("button", { text: "← All sessions", on: { click: function () { openSession = null; render(); } } });
      var del = el("button", { "class": "danger", text: "Delete whole session", on: { click: function () { if (confirm("Delete this session and all its events?")) api("DELETE", "/api/admin/sessions/" + encodeURIComponent(openSession)).then(function () { openSession = null; render(); }); } } });
      v.appendChild(el("div", { "class": "tools" }, [back, del, el("span", { "class": "mono", text: openSession })]));
      v.appendChild(eventsTable(rows, false));
    });
  }

  function data(v) {
    return api("GET", "/api/admin/config").then(function (c) {
      cfg = c; v.textContent = "";
      v.appendChild(el("div", { "class": "card" }, [
        el("h2", { text: "Automatic deletion" }),
        el("p", { text: "Retention: " + Math.round(c.retention_seconds / 86400 * 10) / 10 + " days. The server checks every 10 minutes and deletes older sessions and events." }),
        el("p", { text: "Last clean-up: " + when(c.last_purge) + " – removed " + c.last_purge_removed.events + " events, " + c.last_purge_removed.sessions + " sessions." })]));
      v.appendChild(el("p"));
      var hrs = el("input", { type: "number", value: "24", min: "0", style: "width:90px" });
      v.appendChild(el("div", { "class": "card" }, [
        el("h2", { text: "Manage data" }),
        el("div", { "class": "tools" }, [el("span", { text: "Delete everything older than" }), hrs, el("span", { text: "hours" }),
          el("button", { "class": "danger", text: "Delete older data", on: { click: function () { if (confirm("Delete data older than " + hrs.value + " hours?")) api("POST", "/api/admin/purge", { mode: "older_than_hours", hours: Number(hrs.value) }).then(function (r) { alert("Deleted " + r.events + " events and " + r.sessions + " sessions."); render(); }); } } })]),
        el("div", { "class": "tools" }, [el("button", { "class": "danger", text: "Delete ALL data now", on: { click: function () { if (confirm("Delete ALL stored activity data? This cannot be undone.")) api("POST", "/api/admin/purge", { mode: "all" }).then(function (r) { alert("Deleted " + r.events + " events and " + r.sessions + " sessions."); render(); }); } } }),
          el("a", { "class": "btn", href: "/api/admin/export.csv", text: "Export latest 1000 events (CSV)" })])]));
    });
  }

  var TABS = [["overview", "Overview", overview], ["live", "Live events", live], ["sessions", "Sessions", sessions], ["data", "Data & retention", data]];
  function render() {
    var v = $("view"), t = $("tabs");
    t.textContent = "";
    TABS.forEach(function (x) { t.appendChild(el("button", { text: x[1], "class": x[0] === tab ? "on" : "", on: { click: function () { tab = x[0]; openSession = null; render(); } } })); });
    stop();
    var fn = TABS.filter(function (x) { return x[0] === tab; })[0][2];
    fn(v).catch(function (e) { if (e.message !== "login") v.textContent = "Error: " + e.message; });
    if (tab === "overview" || tab === "live") timer = setInterval(function () { fn(v).catch(function () {}); }, 10000);
  }

  function login() {
    $("lerr").textContent = "";
    fetch("/api/admin/login", { method: "POST", headers: HDR, credentials: "same-origin", body: JSON.stringify({ password: $("pw").value }) })
      .then(function (r) { return r.json().then(function (j) { if (!r.ok) throw new Error(j.error || r.status); }); })
      .then(function () { $("pw").value = ""; showApp(); return api("GET", "/api/admin/config").then(function (c) { cfg = c; render(); }); })
      .catch(function (e) { $("lerr").textContent = e.message; });
  }

  $("go").addEventListener("click", login);
  $("pw").addEventListener("keydown", function (e) { if (e.key === "Enter") login(); });
  $("out").addEventListener("click", function () { api("POST", "/api/admin/logout").catch(function () {}).then(showLogin); });
  api("GET", "/api/admin/config").then(function (c) { cfg = c; showApp(); render(); }).catch(function () { showLogin(); });
})();
