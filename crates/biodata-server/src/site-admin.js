// Website editor, accounts, audit trail and route list for the admin panel.
// Needs admin.js (window.VB). No external libraries; everything the editor shows is built with textContent.
(function () {
  "use strict";
  var VB = window.VB;
  if (!VB) return;
  var api = VB.api, el = VB.el, can = VB.can, when = VB.when;

  function field(label, input, help) {
    return el("label", { "class": "f" }, [el("span", { text: label }), input].concat(help ? [el("div", { "class": "help", text: help })] : []));
  }
  function txt(value, attrs) { var i = el("input", Object.assign({ type: "text" }, attrs || {})); i.value = value || ""; return i; }
  function check(label, on) {
    var c = el("input", { type: "checkbox" }); c.checked = !!on;
    return { box: c, node: el("label", { "class": "chk" }, [c, el("span", { text: label })]) };
  }
  function slugify(s) { return s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 60); }
  function note(msg, cls) { return el("div", { "class": cls || "note", text: msg }); }
  function fail(e) { if (e && e.message !== "login") alert(e.message); }

  // ───────────────────────── website: pages ─────────────────────────

  var schema = null;
  function loadSchema() {
    return schema ? Promise.resolve(schema) : api("GET", "/api/admin/site/schema").then(function (s) { schema = s; return s; });
  }

  var editing = null;       // { id|null, page, dirty }
  var BLANK = { slug: "", title: "", description: "", status: "draft", in_nav: false, nav_order: 100, modules: [] };

  function pagesTab(v) {
    if (editing) return editor(v);
    return api("GET", "/api/admin/site/pages").then(function (rows) {
      v.textContent = "";
      var top = el("div", { "class": "tools" }, [
        can("site_edit") ? el("button", { "class": "primary", text: "+ New page", on: { click: function () { editing = { id: null, page: JSON.parse(JSON.stringify(BLANK)), dirty: false }; VB.render(); } } }) : el("span"),
        el("a", { "class": "btn", href: "/", target: "_blank", rel: "noopener", text: "Open the website ↗" }),
        el("span", { "class": "help", text: "Pages are built from modules (hero, features, pricing, FAQ…). Published pages are live at once." })
      ]);
      v.appendChild(top);
      var t = el("table");
      t.appendChild(el("tr", {}, ["Page", "Address", "Status", "In menu", "Modules", "Last change", ""].map(function (h) { return el("th", { text: h }); })));
      rows.forEach(function (p) {
        var path = p.slug === "home" ? "/" : "/" + p.slug;
        var acts = [el("button", { text: can("site_edit") ? "Edit" : "View", on: { click: function () { open(p.id); } } })];
        if (p.status === "published") acts.push(" ", el("a", { "class": "btn", href: path, target: "_blank", rel: "noopener", text: "View ↗" }));
        if (can("site_edit")) {
          acts.push(" ", el("button", { text: "Copy", on: { click: function () { api("POST", "/api/admin/site/pages/" + p.id + "/duplicate", {}).then(function (r) { open(r.id); }).catch(fail); } } }));
          if (p.slug !== "home") acts.push(" ", el("button", { "class": "danger", text: "Delete", on: { click: function () { if (confirm("Delete the page “" + p.title + "”? Its earlier versions are deleted too.")) api("DELETE", "/api/admin/site/pages/" + p.id).then(VB.render).catch(fail); } } }));
        }
        t.appendChild(el("tr", {}, [
          el("td", {}, [el("b", { text: p.title })]), el("td", { "class": "mono", text: path }),
          el("td", {}, [el("span", { "class": "pill " + (p.status === "published" ? "pub" : "dft"), text: p.status === "published" ? "Published" : "Draft" })]),
          el("td", { text: p.in_nav ? "Yes (#" + p.nav_order + ")" : "–" }), el("td", { text: String(p.modules) }),
          el("td", { text: when(p.updated) + " · " + p.updated_by }), el("td", {}, acts)
        ]));
      });
      v.appendChild(el("div", { "class": "scroll" }, [t]));
    });
  }

  function open(id) {
    return api("GET", "/api/admin/site/pages/" + id).then(function (p) { editing = { id: id, page: p, dirty: false }; VB.render(); }).catch(fail);
  }

  window.addEventListener("beforeunload", function (e) { if (editing && editing.dirty) { e.preventDefault(); e.returnValue = ""; } });

  // ───────────────────────── website: module editor ─────────────────────────

  function mark() { if (editing) { editing.dirty = true; var b = document.getElementById("vb-dirty"); if (b) b.textContent = "● unsaved changes"; } }

  function shrinkImage(file, done) {
    var img = new Image(), url = URL.createObjectURL(file);
    img.onload = function () {
      var max = 900, k = Math.min(1, max / Math.max(img.width, img.height));
      var c = document.createElement("canvas"); c.width = Math.round(img.width * k); c.height = Math.round(img.height * k);
      c.getContext("2d").drawImage(img, 0, 0, c.width, c.height);
      var q = 0.85, out = c.toDataURL("image/jpeg", q);
      while (out.length > 240000 && q > 0.3) { q -= 0.1; out = c.toDataURL("image/jpeg", q); }
      URL.revokeObjectURL(url);
      if (out.length > 240000) alert("That picture is too detailed – use a smaller one or paste an https:// address."); else done(out);
    };
    img.onerror = function () { alert("Could not read that picture."); };
    img.src = url;
  }

  // renders the inputs of a set of fields into `box`, reading/writing the plain object `obj`
  function fieldsUI(defs, obj, box) {
    defs.forEach(function (d) {
      if (d.kind === "list") { box.appendChild(listUI(d, obj)); return; }
      if (d.kind === "bool") {
        var c = check(d.label, obj[d.k]); c.box.addEventListener("change", function () { obj[d.k] = c.box.checked; mark(); });
        box.appendChild(el("div", { style: "margin:8px 0" }, [c.node])); return;
      }
      var input;
      if (d.kind === "long") { input = el("textarea", { rows: "4" }); input.value = obj[d.k] || ""; }
      else { input = txt(obj[d.k], d.kind === "url" ? { placeholder: "https://…  or  /download  or  #features" } : d.kind === "image" ? { placeholder: "https://…/picture.png  (or upload)" } : {}); }
      input.addEventListener("input", function () { obj[d.k] = input.value; mark(); });
      var extra = [];
      if (d.kind === "image") {
        var prev = el("img", { "class": "thumb", alt: "" }); if (obj[d.k]) prev.src = obj[d.k]; else prev.style.display = "none";
        var f = el("input", { type: "file", accept: "image/*", style: "margin-top:4px" });
        f.addEventListener("change", function () { if (f.files[0]) shrinkImage(f.files[0], function (data) { obj[d.k] = data; input.value = data.length > 80 ? "(uploaded picture)" : data; prev.src = data; prev.style.display = ""; mark(); }); });
        input.addEventListener("change", function () { if (input.value === "(uploaded picture)") return; prev.src = input.value; prev.style.display = input.value ? "" : "none"; });
        if (obj[d.k] && obj[d.k].indexOf("data:") === 0) input.value = "(uploaded picture)";
        input.addEventListener("focus", function () { if (input.value === "(uploaded picture)") input.select(); });
        input.addEventListener("input", function () { if (input.value !== "(uploaded picture)") obj[d.k] = input.value; });
        extra = [f, prev];
      }
      box.appendChild(el("label", { "class": "f" }, [el("span", { text: d.label }), input].concat(extra)));
    });
  }

  function listUI(d, obj) {
    if (!Array.isArray(obj[d.k])) obj[d.k] = [];
    var wrap = el("div", {}, [el("h3", { text: d.label })]);
    var holder = el("div");
    var max = 24;
    function draw() {
      holder.textContent = "";
      obj[d.k].forEach(function (item, i) {
        var box = el("div", { "class": "li" });
        var arr = obj[d.k];
        box.appendChild(el("div", { "class": "lh" }, [
          el("b", { text: "Item " + (i + 1) }),
          el("button", { "class": "sm", text: "▲", title: "Move up", on: { click: function () { if (i > 0) { arr.splice(i - 1, 0, arr.splice(i, 1)[0]); mark(); draw(); } } } }),
          el("button", { "class": "sm", text: "▼", title: "Move down", on: { click: function () { if (i < arr.length - 1) { arr.splice(i + 1, 0, arr.splice(i, 1)[0]); mark(); draw(); } } } }),
          el("button", { "class": "sm danger", text: "Remove", on: { click: function () { arr.splice(i, 1); mark(); draw(); } } })
        ]));
        fieldsUI(d.of, item, box);
        holder.appendChild(box);
      });
    }
    draw();
    wrap.appendChild(holder);
    wrap.appendChild(el("button", { "class": "sm", text: "+ Add item", on: { click: function () { if (obj[d.k].length >= max) return alert("Up to " + max + " items."); obj[d.k].push({}); mark(); draw(); } } }));
    return wrap;
  }

  function moduleUI(m, defs, state, redraw) {
    var def = schema.modules.filter(function (x) { return x.t === m.type; })[0];
    var card = el("div", { "class": "mod" + (m.hidden ? " off" : "") + (m.shut ? " shut" : "") });
    var arr = state.page.modules, i = arr.indexOf(m);
    var title = (m.title || "").trim();
    card.appendChild(el("div", { "class": "mh" }, [
      el("b", { text: (def ? def.name : m.type) + (title ? " – " + title.slice(0, 40) : "") + (m.hidden ? "  (hidden)" : "") }),
      el("button", { "class": "sm", text: m.shut ? "Open" : "Fold", on: { click: function () { m.shut = !m.shut; redraw(); } } }),
      el("button", { "class": "sm", text: "▲", title: "Move up", on: { click: function () { if (i > 0) { arr.splice(i - 1, 0, arr.splice(i, 1)[0]); mark(); redraw(); } } } }),
      el("button", { "class": "sm", text: "▼", title: "Move down", on: { click: function () { if (i < arr.length - 1) { arr.splice(i + 1, 0, arr.splice(i, 1)[0]); mark(); redraw(); } } } }),
      el("button", { "class": "sm", text: m.hidden ? "Show" : "Hide", title: "Hidden modules stay in the page but are not shown on the website", on: { click: function () { m.hidden = !m.hidden; mark(); redraw(); } } }),
      el("button", { "class": "sm", text: "Copy", on: { click: function () { arr.splice(i + 1, 0, JSON.parse(JSON.stringify(m))); mark(); redraw(); } } }),
      el("button", { "class": "sm danger", text: "Delete", on: { click: function () { if (confirm("Delete this module?")) { arr.splice(i, 1); mark(); redraw(); } } } })
    ]));
    var body = el("div", { "class": "mb" });
    if (def && def.help) body.appendChild(el("div", { "class": "help", text: def.help }));
    fieldsUI(defs, m, body);
    var an = el("select", {}, [el("option", { value: "", text: "Site default" }), el("option", { value: "none", text: "No animation" })].concat((schema.anims || []).map(function (o) { return el("option", { value: o, text: o }); })));
    an.value = m.anim || "";
    an.addEventListener("change", function () { m.anim = an.value; mark(); });
    body.appendChild(field("Scroll animation", an));
    card.appendChild(body);
    return card;
  }

  function cleanForSave(page) {
    var out = JSON.parse(JSON.stringify(page));
    out.modules = (out.modules || []).map(function (m) { delete m.shut; return m; });
    return out;
  }

  function editor(v) {
    var st = editing, p = st.page;
    var readOnly = !can("site_edit");
    return loadSchema().then(function () {
      v.textContent = "";
      var isHome = p.slug === "home";
      var title = txt(p.title, { maxlength: "80" }), slug = txt(p.slug, { maxlength: "60", placeholder: "e.g. about-us" });
      var desc = txt(p.description, { maxlength: "200", placeholder: "One or two sentences shown by Google" });
      var navBox = check("Show in the top menu", p.in_nav), order = txt(String(p.nav_order), { type: "number" });
      order.type = "number";
      var status = el("select", {}, [el("option", { value: "draft", text: "Draft (hidden)" }), el("option", { value: "published", text: "Published (live)" })]);
      status.value = p.status;
      if (!can("site_publish")) status.disabled = true;
      var slugTouched = !!p.slug;
      title.addEventListener("input", function () { p.title = title.value; if (!slugTouched && !isHome) { p.slug = slugify(title.value); slug.value = p.slug; } mark(); });
      slug.addEventListener("input", function () { slugTouched = true; p.slug = slug.value; mark(); });
      if (isHome) { slug.disabled = true; }
      desc.addEventListener("input", function () { p.description = desc.value; mark(); });
      navBox.box.addEventListener("change", function () { p.in_nav = navBox.box.checked; mark(); });
      order.addEventListener("input", function () { p.nav_order = Number(order.value) || 0; mark(); });
      status.addEventListener("change", function () { p.status = status.value; mark(); });

      function back() { if (st.dirty && !confirm("Leave without saving your changes?")) return; editing = null; VB.render(); }
      function save() {
        var body = cleanForSave(p);
        var call = st.id ? api("PUT", "/api/admin/site/pages/" + st.id, body) : api("POST", "/api/admin/site/pages", body);
        return call.then(function (r) { st.id = r.id; st.dirty = false; return open(r.id); }).catch(fail);
      }
      function preview() {
        var w = window.open("about:blank", "_blank");
        api("POST", "/api/admin/site/preview", cleanForSave(p)).then(function (r) { if (w) w.location.href = r.url; else location.href = r.url; }).catch(function (e) { if (w) w.close(); fail(e); });
      }

      function exportPage() {
        api("POST", "/api/admin/site/export", cleanForSave(p)).then(function (r) {
          var url = URL.createObjectURL(new Blob([r.html], { type: "text/html" }));
          var a = el("a", { href: url, download: r.filename }); document.body.appendChild(a); a.click(); a.remove();
          setTimeout(function () { URL.revokeObjectURL(url); }, 4000);
        }).catch(fail);
      }

      var bar = el("div", { "class": "tools sticky" }, [
        el("button", { text: "← All pages", on: { click: back } }),
        readOnly ? el("span", { "class": "pill off", text: "read only" }) : el("button", { "class": "primary", text: "Save", on: { click: save } }),
        el("button", { text: "Preview ↗", on: { click: preview } }),
        el("button", { text: "Export for GitHub Pages", title: "Download this page as a standalone file", on: { click: exportPage } }),
        el("span", { id: "vb-dirty", "class": "help", text: st.dirty ? "● unsaved changes" : "" })
      ]);
      if (st.id && !readOnly) bar.appendChild(el("button", { text: "Earlier versions", on: { click: function () { versions(st.id); } } }));
      if (st.id && p.status === "published") bar.appendChild(el("a", { "class": "btn", href: isHome ? "/" : "/" + p.slug, target: "_blank", rel: "noopener", text: "View live ↗" }));
      v.appendChild(bar);
      if (!can("site_publish")) v.appendChild(note("Your account can save drafts only. Someone with the “Publish website” permission makes pages live."));

      var meta = el("div", { "class": "card" }, [el("h2", { text: "Page settings" }),
        el("div", { "class": "row2" }, [field("Title", title), field("Address (slug)", slug, isHome ? "The home page always lives at “/”." : "The page will be at /your-address"), field("Status", status)]),
        field("Search description (SEO)", desc),
        el("div", { "class": "row2" }, [el("div", {}, [navBox.node]), field("Menu position (small number = first)", order)])]);
      if (readOnly) [title, slug, desc, order, status, navBox.box].forEach(function (x) { x.disabled = true; });
      v.appendChild(meta);

      var list = el("div");
      function draw() {
        list.textContent = "";
        if (!p.modules.length) list.appendChild(note("This page has no modules yet. Add one below – for example a Hero or Text block."));
        p.modules.forEach(function (m) {
          list.appendChild(moduleUI(m, schema.modules.filter(function (x) { return x.t === m.type; })[0].fields, st, draw));
        });
      }
      draw();
      v.appendChild(el("h3", { text: "Modules" }));
      v.appendChild(list);
      if (!readOnly) {
        var pick = el("select", {}, schema.modules.map(function (m) { return el("option", { value: m.t, text: m.name }); }));
        var helpTxt = el("span", { "class": "help" });
        function showHelp() { var d = schema.modules.filter(function (x) { return x.t === pick.value; })[0]; helpTxt.textContent = d ? d.help : ""; }
        pick.addEventListener("change", showHelp); showHelp();
        v.appendChild(el("div", { "class": "card tools" }, [el("b", { text: "Add a module:" }), pick,
          el("button", { "class": "primary", text: "+ Add", on: { click: function () { if (p.modules.length >= 40) return alert("Up to 40 modules per page."); p.modules.push({ type: pick.value, hidden: false }); mark(); draw(); } } }), helpTxt]));
      }
    });
  }

  function versions(id) {
    api("GET", "/api/admin/site/pages/" + id + "/revisions").then(function (rows) {
      var v = document.getElementById("view");
      var box = el("div", { "class": "card" }, [el("h2", { text: "Earlier versions" }),
        el("div", { "class": "help", text: "Every save keeps the version before it (last 25). Restoring brings it back as a draft; nothing goes live until you publish." })]);
      if (!rows.length) box.appendChild(el("p", { text: "No earlier versions yet." }));
      rows.forEach(function (r) {
        box.appendChild(el("div", { "class": "tools" }, [el("span", { text: when(r.ts) + " · " + r.user }),
          el("button", { text: "Restore as draft", on: { click: function () { if (confirm("Replace the current page with this version?")) api("POST", "/api/admin/site/revisions/" + r.id + "/restore", {}).then(function () { editing.dirty = false; open(id); }).catch(fail); } } })]));
      });
      box.appendChild(el("button", { text: "Close", on: { click: function () { box.remove(); } } }));
      v.insertBefore(box, v.children[1] || null);
      box.scrollIntoView();
    }).catch(fail);
  }

  // ───────────────────────── site settings ─────────────────────────

  var SETTINGS = [
    ["Brand", [["site_name", "Site name", "text"], ["tagline", "Tagline", "text"], ["logo", "Logo (an emoji)", "text"], ["primary", "Main colour", "color"], ["accent", "Accent colour", "color"], ["font", "Font", ["sans", "serif"]], ["style", "Design", ["blush", "classic"]], ["soft", "Soft section background", "color"], ["tint", "Hero glow colour", "color"]]],
    ["Animations (AOS)", [["animations", "Animate sections as visitors scroll", "bool"], ["animation", "Default animation", ["fade-up", "fade-down", "fade-left", "fade-right", "fade-in", "zoom-in", "zoom-out", "flip-up", "slide-up"]]]],
    ["Header & announcement", [["header_cta_label", "Header button text", "text"], ["header_cta_url", "Header button link (empty = the app)", "text"], ["announcement_on", "Show an announcement bar", "bool"], ["announcement_text", "Announcement text", "text"], ["announcement_url", "Announcement link", "text"]]],
    ["Links used by the download buttons", [["app_url", "Web app address", "text"], ["download_url", "Download page", "text"], ["apk_url", "Android APK", "text"], ["releases_url", "All downloads (GitHub releases)", "text"], ["github_url", "Source code (GitHub)", "text"], ["site_url", "This website's own address (for SEO), e.g. https://example.com", "text"]]],
    ["Contact", [["email", "Contact e-mail", "text"], ["whatsapp", "WhatsApp number (digits with country code)", "text"]]],
    ["Footer", [["footer_text", "Footer text", "text"]]],
    ["Search engines (SEO)", [["seo_title_suffix", "Added after page titles", "text"], ["seo_og_image", "Sharing picture (https://…)", "text"], ["seo_favicon", "Favicon (https://… , empty = the logo emoji)", "text"], ["seo_robots_index", "Let search engines list the website", "bool"]]]
  ];

  function settingsTab(v) {
    return api("GET", "/api/admin/site/settings").then(function (s) {
      v.textContent = "";
      var ro = !can("site_publish");
      v.appendChild(note(ro ? "You can look at the site settings but not change them (needs the “Publish website” permission)." : "Changes here go live immediately on every page."));
      var inputs = {};
      SETTINGS.forEach(function (g) {
        var card = el("div", { "class": "card", style: "margin-bottom:12px" }, [el("h2", { text: g[0] })]);
        var grid = el("div", { "class": "row2" });
        g[1].forEach(function (f) {
          var k = f[0], kind = f[2], inp;
          if (kind === "bool") { var c = check(f[1], s[k]); inputs[k] = function () { return c.box.checked; }; c.box.disabled = ro; grid.appendChild(el("div", { style: "margin:8px 0" }, [c.node])); return; }
          if (Array.isArray(kind)) { inp = el("select", {}, kind.map(function (o) { return el("option", { value: o, text: o === "sans" ? "Modern (sans-serif)" : o === "serif" ? "Classic (serif)" : o === "blush" ? "Blush (centred hero, flowers)" : o === "classic" ? "Classic (split hero)" : o }); })); inp.value = s[k]; }
          else if (kind === "color") { inp = el("input", { type: "color" }); inp.value = s[k]; }
          else { inp = txt(s[k]); }
          inp.disabled = ro; inputs[k] = function () { return inp.value; };
          grid.appendChild(field(f[1], inp));
        });
        card.appendChild(grid); v.appendChild(card);
      });
      [["nav_links", "Extra menu links"], ["socials", "Social links (footer)"]].forEach(function (g) {
        var items = (s[g[0]] || []).map(function (x) { return { label: x.label, url: x.url }; });
        var card = el("div", { "class": "card", style: "margin-bottom:12px" }, [el("h2", { text: g[1] })]);
        var box = el("div");
        function draw() {
          box.textContent = "";
          items.forEach(function (it, i) {
            var l = txt(it.label, { placeholder: "Label" }), u = txt(it.url, { placeholder: "https://…" });
            l.addEventListener("input", function () { it.label = l.value; }); u.addEventListener("input", function () { it.url = u.value; });
            l.disabled = u.disabled = ro;
            box.appendChild(el("div", { "class": "tools" }, [l, u, ro ? el("span") : el("button", { "class": "sm danger", text: "Remove", on: { click: function () { items.splice(i, 1); draw(); } } })]));
          });
        }
        draw(); card.appendChild(box);
        if (!ro) card.appendChild(el("button", { "class": "sm", text: "+ Add link", on: { click: function () { if (items.length < 12) { items.push({ label: "", url: "" }); draw(); } } } }));
        inputs[g[0]] = function () { return items; };
        v.appendChild(card);
      });
      if (!ro) v.appendChild(el("button", { "class": "primary", text: "Save site settings", on: { click: function () {
        var body = {}; Object.keys(inputs).forEach(function (k) { body[k] = inputs[k](); });
        api("PUT", "/api/admin/site/settings", body).then(function () { alert("Saved – the website now uses these settings."); VB.render(); }).catch(fail);
      } } }));
    });
  }

  // ───────────────────────── routes ─────────────────────────

  function routesTab(v) {
    return api("GET", "/api/admin/routes").then(function (r) {
      v.textContent = "";
      v.appendChild(note("Every address this server answers: the public website, the app's collector, and the admin API. Permission shows what an account needs; green = you have it."));
      v.appendChild(el("h3", { text: "Website pages (" + r.pages.length + ")" }));
      var t = el("table");
      t.appendChild(el("tr", {}, ["Address", "Page", "Status", "In menu", ""].map(function (h) { return el("th", { text: h }); })));
      r.pages.forEach(function (p) {
        var acts = [];
        if (p.status === "published") acts.push(el("a", { "class": "btn", href: p.path, target: "_blank", rel: "noopener", text: "Open ↗" }), " ");
        if (can("site_view")) acts.push(el("button", { text: can("site_edit") ? "Edit" : "View", on: { click: function () { VB.go("pages"); open(p.id); } } }));
        t.appendChild(el("tr", {}, [el("td", { "class": "mono", text: p.path }), el("td", { text: p.title }),
          el("td", {}, [el("span", { "class": "pill " + (p.status === "published" ? "pub" : "dft"), text: p.status === "published" ? "Published" : "Draft" })]),
          el("td", { text: p.in_nav ? "Yes" : "–" }), el("td", {}, acts)]));
      });
      v.appendChild(el("div", { "class": "scroll" }, [t]));
      v.appendChild(el("h3", { text: "System routes (" + r.system.length + ")" }));
      var s = el("table");
      s.appendChild(el("tr", {}, ["Method", "Address", "Area", "Permission", "What it does"].map(function (h) { return el("th", { text: h }); })));
      r.system.forEach(function (x) {
        var ok = x.perm === "public" || x.perm === "any" || can(x.perm);
        s.appendChild(el("tr", {}, [el("td", { "class": "mono", text: x.method }), el("td", { "class": "mono", text: x.path }), el("td", { text: x.area }),
          el("td", { "class": ok ? "ok" : "no", text: x.perm }), el("td", { text: x.desc })]));
      });
      v.appendChild(el("div", { "class": "scroll" }, [s]));
    });
  }

  // ───────────────────────── accounts ─────────────────────────

  var PERM_LABEL = { view: "View activity", edit: "Edit (earnings…)", "delete": "Delete data", site_view: "View website", site_edit: "Edit website", site_publish: "Publish website", users: "Manage accounts" };
  var ROLE_HELP = { admin: "Everything", publisher: "Activity + edit and publish the website", editor: "View activity, edit website drafts (cannot publish)", viewer: "View only", custom: "Choose permissions yourself" };

  function permBoxes(sel, disabled) {
    var wrap = el("span"), boxes = {};
    Object.keys(PERM_LABEL).forEach(function (p) {
      var c = check(PERM_LABEL[p], sel.indexOf(p) >= 0); c.box.disabled = !!disabled; boxes[p] = c.box; wrap.appendChild(c.node);
    });
    wrap.value = function () { return Object.keys(boxes).filter(function (p) { return boxes[p].checked; }); };
    return wrap;
  }

  function usersTab(v) {
    return api("GET", "/api/admin/users").then(function (r) {
      v.textContent = "";
      v.appendChild(note("The owner account (password set on the server) always exists. Create accounts for your team and choose what each person may do. People can only hand out rights they have themselves."));
      var role = el("select", {}, r.roles.map(function (x) { return el("option", { value: x, text: x }); }));
      role.value = "viewer";
      var un = txt("", { placeholder: "username", autocapitalize: "off" }), pw = txt("", { placeholder: "password (10+ characters)" });
      pw.type = "password"; pw.autocomplete = "new-password";
      var perms = permBoxes([]), permsRow = el("div", { "class": "hide" }, [perms]);
      var rh = el("span", { "class": "help", text: ROLE_HELP.viewer });
      role.addEventListener("change", function () { rh.textContent = ROLE_HELP[role.value] || ""; permsRow.className = role.value === "custom" ? "" : "hide"; });
      v.appendChild(el("div", { "class": "card" }, [el("h2", { text: "Add an account" }), el("div", { "class": "tools" }, [un, pw, role, rh]), permsRow,
        el("button", { "class": "primary", text: "Create account", on: { click: function () {
          api("POST", "/api/admin/users", { username: un.value, password: pw.value, role: role.value, perms: perms.value() }).then(VB.render).catch(fail);
        } } })]));
      var t = el("table", { style: "margin-top:12px" });
      t.appendChild(el("tr", {}, ["Account", "Role", "Allowed", "Status", "Last sign-in", ""].map(function (h) { return el("th", { text: h }); })));
      var self = VB.me().uid;
      r.users.forEach(function (u) {
        var eff = u.role === "custom" ? u.perms : null;
        var allowed = el("td", {}, (eff || ["role: " + (ROLE_HELP[u.role] || "")]).map(function (p) { return el("span", { "class": "pill perm", text: PERM_LABEL[p] || p }); }));
        var acts = [el("button", { text: "Edit", on: { click: function () { editUser(v, u, r); } } })];
        if (u.id !== self) {
          acts.push(" ", el("button", { text: u.disabled ? "Switch on" : "Switch off", on: { click: function () { api("PUT", "/api/admin/users/" + u.id, { disabled: !u.disabled }).then(VB.render).catch(fail); } } }));
          acts.push(" ", el("button", { "class": "danger", text: "Delete", on: { click: function () { if (confirm("Delete the account “" + u.username + "”?")) api("DELETE", "/api/admin/users/" + u.id).then(VB.render).catch(fail); } } }));
        }
        t.appendChild(el("tr", {}, [el("td", {}, [el("b", { text: u.username })]), el("td", { text: u.role }), allowed,
          el("td", {}, [el("span", { "class": "pill " + (u.disabled ? "off" : "pub"), text: u.disabled ? "Off" : "Active" })]), el("td", { text: u.last_login ? when(u.last_login) : "never" }), el("td", {}, acts)]));
      });
      if (!r.users.length) t.appendChild(el("tr", {}, [el("td", { colspan: "6", text: "No team accounts yet – only the owner can sign in." })]));
      v.appendChild(el("div", { "class": "scroll" }, [t]));
    });
  }

  function editUser(v, u, r) {
    var role = el("select", {}, r.roles.map(function (x) { return el("option", { value: x, text: x }); }));
    role.value = u.role;
    var perms = permBoxes(u.perms), permsRow = el("div", { "class": u.role === "custom" ? "" : "hide" }, [perms]);
    var rh = el("span", { "class": "help", text: ROLE_HELP[u.role] || "" });
    role.addEventListener("change", function () { rh.textContent = ROLE_HELP[role.value] || ""; permsRow.className = role.value === "custom" ? "" : "hide"; });
    var pw = txt("", { placeholder: "new password (leave empty to keep)" }); pw.type = "password"; pw.autocomplete = "new-password";
    var mine = u.id === VB.me().uid;
    if (mine) role.disabled = true;
    var box = el("div", { "class": "card" }, [el("h2", { text: "Edit “" + u.username + "”" }), mine ? note("You cannot change your own rights – ask another account manager. You can change your password.") : el("div", { "class": "tools" }, [role, rh]),
      mine ? el("span") : permsRow, el("div", { "class": "tools" }, [pw]),
      el("button", { "class": "primary", text: "Save", on: { click: function () {
        var body = {}; if (!mine) { body.role = role.value; if (role.value === "custom") body.perms = perms.value(); }
        if (pw.value) body.password = pw.value;
        api("PUT", "/api/admin/users/" + u.id, body).then(VB.render).catch(fail);
      } } }), " ", el("button", { text: "Cancel", on: { click: VB.render } })]);
    v.textContent = ""; v.appendChild(box);
  }

  // ───────────────────────── audit trail ─────────────────────────

  var AUDIT_LABEL = { login: "Signed in", login_failed: "Failed sign-in", delete_session: "Deleted a session", delete_event: "Deleted an event", purge: "Deleted activity data", earning_add: "Added an earning", earning_delete: "Deleted an earning",
    user_create: "Created an account", user_update: "Changed an account", user_delete: "Deleted an account", page_create: "Created a page", page_update: "Saved a page", page_delete: "Deleted a page", page_duplicate: "Copied a page", page_restore: "Restored a page version", site_settings: "Changed site settings" };

  function auditTab(v) {
    return api("GET", "/api/admin/audit?limit=500").then(function (rows) {
      v.textContent = "";
      v.appendChild(note("Who did what in this admin panel (the latest 5000 actions are kept). Visitor activity is under “Live events” and “Sessions”."));
      var t = el("table");
      t.appendChild(el("tr", {}, ["When", "Account", "Action", "Details"].map(function (h) { return el("th", { text: h }); })));
      rows.forEach(function (a) {
        t.appendChild(el("tr", {}, [el("td", { text: when(a.ts), title: VB.ago(a.ts) }), el("td", { text: a.user }), el("td", {}, [el("span", { "class": "pill", text: AUDIT_LABEL[a.action] || a.action })]), el("td", { "class": "mono", text: a.detail })]));
      });
      if (!rows.length) t.appendChild(el("tr", {}, [el("td", { colspan: "4", text: "Nothing recorded yet." })]));
      v.appendChild(el("div", { "class": "scroll" }, [t]));
    });
  }

  VB.addTab("pages", "Website", pagesTab, "site_view");
  VB.addTab("settings", "Site settings", settingsTab, "site_view");
  VB.addTab("routes", "Routes", routesTab, "");
  VB.addTab("users", "Accounts", usersTab, "users");
  VB.addTab("audit", "Audit log", auditTab, "users");
})();
