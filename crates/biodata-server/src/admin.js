(function () {
  "use strict";
  var $ = function (id) { return document.getElementById(id); };
  var HDR = { "x-requested-with": "admin", "content-type": "application/json" };
  var cfg = { retention_seconds: 604800 };
  var me = { name: "", perms: [] };
  function can(p) { return !p || me.perms.indexOf(p) >= 0; }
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

  function showLogin() { $("app").classList.add("hide"); $("login").classList.remove("hide"); stop(); if (liveTimer) { clearInterval(liveTimer); liveTimer = null; } }
  var liveTimer = null;
  function showApp() { $("login").classList.add("hide"); $("app").classList.remove("hide"); pollLive(); if (!liveTimer) liveTimer = setInterval(pollLive, 5000); }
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
      cards.appendChild(el("div", { "class": "card live" }, [el("div", { "class": "n", text: String(s.live.now) }), el("div", { "class": "l", text: "Live visitors now (last 5 min)" }),
        el("div", { "class": "l", text: s.live.last_15m + " in 15 min · " + s.live.last_hour + " in 1 h" })]));
      [["Sessions (24 h)", s.sessions_24h], ["Events (24 h)", s.events_24h], ["Sessions stored", s.sessions], ["Events stored", s.events]].forEach(function (x) {
        cards.appendChild(el("div", { "class": "card" }, [el("div", { "class": "n", text: String(x[1]) }), el("div", { "class": "l", text: x[0] })]));
      });
      v.appendChild(cards);
      var g = el("div", { "class": "grid2" });
      g.appendChild(bars("Live visitors by device", s.live.platforms));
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
      var del = can("delete") ? el("button", { "class": "danger", text: "Delete", on: { click: function () { api("DELETE", "/api/admin/events/" + e.id).then(render); } } }) : el("span");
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
        var del = can("delete") ? el("button", { "class": "danger", text: "Delete", on: { click: function () { if (confirm("Delete this session and all its events?")) api("DELETE", "/api/admin/sessions/" + encodeURIComponent(s.id)).then(render); } } }) : el("span");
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
      var del = !can("delete") ? el("span") : el("button", { "class": "danger", text: "Delete whole session", on: { click: function () { if (confirm("Delete this session and all its events?")) api("DELETE", "/api/admin/sessions/" + encodeURIComponent(openSession)).then(function () { openSession = null; render(); }); } } });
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
      if (!can("delete")) return;
      var hrs = el("input", { type: "number", value: "24", min: "0", style: "width:90px" });
      v.appendChild(el("div", { "class": "card" }, [
        el("h2", { text: "Manage data" }),
        el("div", { "class": "tools" }, [el("span", { text: "Delete everything older than" }), hrs, el("span", { text: "hours" }),
          el("button", { "class": "danger", text: "Delete older data", on: { click: function () { if (confirm("Delete data older than " + hrs.value + " hours?")) api("POST", "/api/admin/purge", { mode: "older_than_hours", hours: Number(hrs.value) }).then(function (r) { alert("Deleted " + r.events + " events and " + r.sessions + " sessions."); render(); }); } } })]),
        el("div", { "class": "tools" }, [el("button", { "class": "danger", text: "Delete ALL data now", on: { click: function () { if (confirm("Delete ALL stored activity data? This cannot be undone.")) api("POST", "/api/admin/purge", { mode: "all" }).then(function (r) { alert("Deleted " + r.events + " events and " + r.sessions + " sessions."); render(); }); } } }),
          el("a", { "class": "btn", href: "/api/admin/export.csv", text: "Export latest 1000 events (CSV)" })])]));
    });
  }

  function inr(paise) { return (paise < 0 ? "-" : "") + "₹" + (Math.abs(paise) / 100).toLocaleString("en-IN", { minimumFractionDigits: 2, maximumFractionDigits: 2 }); }

  function earnings(v) {
    return api("GET", "/api/admin/earnings").then(function (r) {
      var m = r.summary;
      v.textContent = "";
      v.appendChild(el("div", { "class": "note", text: "Earnings are records you enter here (ads, donations, premium sales…). Unlike activity data they are kept until you delete them – the 7-day cleanup does not touch them. Amounts in Indian rupees; days are UTC." }));
      var cards = el("div", { "class": "cards" });
      [["Today", m.today], ["Last 7 days", m.d7], ["Last 30 days", m.d30], ["All time", m.total]].forEach(function (x) {
        cards.appendChild(el("div", { "class": "card" }, [el("div", { "class": "n", text: inr(x[1]) }), el("div", { "class": "l", text: x[0] })]));
      });
      v.appendChild(cards);
      var amount = el("input", { type: "number", step: "0.01", placeholder: "Amount ₹", required: "required", style: "width:130px" });
      var source = el("input", { type: "text", placeholder: "Source (e.g. AdSense, UPI, Premium)", maxlength: "40", required: "required", list: "srcs" });
      var note = el("input", { type: "text", placeholder: "Note (optional)", maxlength: "200", style: "min-width:200px" });
      var dl = el("datalist", { id: "srcs" }, ["Ads", "Donation", "Premium", "Sponsorship", "Other"].map(function (x) { return el("option", { value: x }); }));
      var f = el("form", { "class": "add" }, [amount, source, note, dl, el("button", { type: "submit", text: "Add earning" })]);
      f.addEventListener("submit", function (e) {
        e.preventDefault();
        api("POST", "/api/admin/earnings", { amount: Number(amount.value), source: source.value, note: note.value }).then(function () { render(); }).catch(function (er) { alert("Could not add: " + er.message); });
      });
      if (can("edit")) v.appendChild(el("div", { "class": "card" }, [el("h2", { text: "Add an earning (use a negative amount for a refund)" }), f]));
      var g = el("div", { "class": "grid2", style: "margin-top:12px" });
      g.appendChild(bars("By source (₹)", m.by_source.map(function (x) { return { key: x.key, n: Math.round(x.n / 100) }; })));
      g.appendChild(bars("Per day, last 30 days (₹)", m.daily.map(function (x) { return { key: x.key, n: Math.round(x.n / 100) }; })));
      v.appendChild(g);
      var t = el("table", { style: "margin-top:12px" }, [el("tr", {}, ["When", "Amount", "Source", "Note", ""].map(function (h) { return el("th", { text: h }); }))]);
      r.items.forEach(function (it) {
        t.appendChild(el("tr", {}, [el("td", { text: when(it.ts) }), el("td", { "class": it.amount < 0 ? "neg" : "pos", text: inr(it.amount) }), el("td", { text: it.source }), el("td", { text: it.note }),
          el("td", {}, [!can("delete") ? el("span") : el("button", { "class": "danger", text: "Delete", on: { click: function () { if (confirm("Delete this earning entry?")) api("DELETE", "/api/admin/earnings/" + it.id).then(render); } } })])]));
      });
      if (!r.items.length) t.appendChild(el("tr", {}, [el("td", { colspan: "5", text: "No earnings recorded yet." })]));
      v.appendChild(el("div", { "class": "scroll" }, [t]));
      v.appendChild(el("div", { "class": "tools", style: "margin-top:12px" }, [el("a", { "class": "btn", href: "/api/admin/earnings.csv", text: "Export earnings (CSV)" })]));
    });
  }

  function pollLive() {
    api("GET", "/api/admin/live").then(function (l) { $("livepill").textContent = "● " + l.now + " live"; }).catch(function () {});
  }

  var TABS = [["overview", "Overview", overview, "view"], ["live", "Live events", live, "view"], ["sessions", "Sessions", sessions, "view"], ["earnings", "Earnings", earnings, "view"], ["data", "Data & retention", data, "view"]];
  // other scripts (the website editor, accounts…) add their own tabs before the data tab
  function addTab(id, label, fn, perm) { TABS.splice(TABS.length - 1, 0, [id, label, fn, perm]); }
  function render() {
    var v = $("view"), t = $("tabs");
    t.textContent = "";
    var shown = TABS.filter(function (x) { return can(x[3]); });
    if (!shown.length) { v.textContent = "Your account has no permissions yet – ask the owner."; return; }
    if (!shown.some(function (x) { return x[0] === tab; })) tab = shown[0][0];
    shown.forEach(function (x) { t.appendChild(el("button", { text: x[1], "class": x[0] === tab ? "on" : "", on: { click: function () { tab = x[0]; openSession = null; render(); } } })); });
    stop();
    var fn = shown.filter(function (x) { return x[0] === tab; })[0][2];
    fn(v).catch(function (e) { if (e.message !== "login") v.textContent = "Error: " + e.message; });
    if (tab === "overview" || tab === "live") timer = setInterval(function () { fn(v).catch(function () {}); }, 10000);
  }

  function start(c) { cfg = c; me = c.me || me; $("who").textContent = me.name; showApp(); render(); }

  function login() {
    $("lerr").textContent = "";
    fetch("/api/admin/login", { method: "POST", headers: HDR, credentials: "same-origin", body: JSON.stringify({ username: $("un").value, password: $("pw").value }) })
      .then(function (r) { return r.json().then(function (j) { if (!r.ok) throw new Error(j.error || r.status); }); })
      .then(function () { $("pw").value = ""; return api("GET", "/api/admin/config").then(start); })
      .catch(function (e) { $("lerr").textContent = e.message; });
  }

  $("go").addEventListener("click", login);
  $("pw").addEventListener("keydown", function (e) { if (e.key === "Enter") login(); });
  $("un").addEventListener("keydown", function (e) { if (e.key === "Enter") $("pw").focus(); });
  $("out").addEventListener("click", function () { api("POST", "/api/admin/logout").catch(function () {}).then(showLogin); });

  window.VB = {
    api: api, el: el, when: when, ago: ago, can: can, bars: bars, render: render, addTab: addTab,
    me: function () { return me; },
    go: function (id) { tab = id; openSession = null; render(); }
  };
  // start once every script (including the website editor) has registered its tabs
  document.addEventListener("DOMContentLoaded", function () {
    api("GET", "/api/admin/config").then(start).catch(function () { showLogin(); });
  });
})();
