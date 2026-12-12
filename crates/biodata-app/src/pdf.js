// Builds a PDF (one JPEG per page) from the preview iframe, without the print dialog.
// __PAPER__ is replaced with "a4" or "letter". Sends a "data:application/pdf;base64,..." URL, or "".
try {
  var paper = "__PAPER__";
  var mm = paper === "letter" ? [215.9, 279.4] : [210, 297];
  var f = document.getElementById("preview");
  var d = f && f.contentDocument;
  if (!d) { dioxus.send(""); return; }
  var clone = d.documentElement.cloneNode(true);
  [].slice.call(clone.querySelectorAll("script")).forEach(function (s) { s.remove(); });
  var sheet = d.querySelector(".sheet");
  var r = sheet.getBoundingClientRect();
  var w = Math.round(r.width), h = Math.round(r.height);
  var pageH = w * mm[1] / mm[0];
  var pages = Math.max(1, Math.round(h / pageH));
  var xml = new XMLSerializer().serializeToString(clone);
  var svg = '<svg xmlns="http://www.w3.org/2000/svg" width="' + w + '" height="' + h + '"><foreignObject width="100%" height="100%">' + xml + '</foreignObject></svg>';
  var img = new Image();
  img.onload = function () {
    try {
      var scale = Math.max(1, Math.min(2, 16000 / h));
      var big = document.createElement("canvas");
      big.width = Math.round(w * scale); big.height = Math.round(h * scale);
      var g = big.getContext("2d"); g.fillStyle = "#fff"; g.fillRect(0, 0, big.width, big.height);
      g.scale(scale, scale); g.drawImage(img, 0, 0);
      var ph = Math.round(big.height / pages);
      var jpgs = [];
      for (var i = 0; i < pages; i++) {
        var c = document.createElement("canvas"); c.width = big.width; c.height = ph;
        c.getContext("2d").drawImage(big, 0, i * ph, big.width, ph, 0, 0, big.width, ph);
        var u = c.toDataURL("image/jpeg", 0.92);
        var b = atob(u.slice(u.indexOf(",") + 1)), a = new Uint8Array(b.length);
        for (var k = 0; k < b.length; k++) a[k] = b.charCodeAt(k);
        jpgs.push({ bytes: a, w: c.width, h: c.height });
      }
      var pw = (mm[0] / 25.4 * 72).toFixed(2), phh = (mm[1] / 25.4 * 72).toFixed(2);
      var parts = [], len = 0, offsets = [];
      function put(x) { var u8 = typeof x === "string" ? new TextEncoder().encode(x) : x; parts.push(u8); len += u8.length; }
      function obj(n) { offsets[n] = len; }
      // objects: 1 catalog, 2 pages, then per page: image, content, page
      put("%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
      var kids = [];
      for (i = 0; i < pages; i++) kids.push((6 + i * 3) + " 0 R");
      obj(1); put("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
      obj(2); put("2 0 obj\n<< /Type /Pages /Kids [" + kids.join(" ") + "] /Count " + pages + " >>\nendobj\n");
      obj(3); put("3 0 obj\n<< /Producer (Vivah Biodata Maker) /Title (Biodata) >>\nendobj\n");
      for (i = 0; i < pages; i++) {
        var J = jpgs[i], io = 4 + i * 3, co = io + 1, po = io + 2;
        obj(io); put(io + " 0 obj\n<< /Type /XObject /Subtype /Image /Width " + J.w + " /Height " + J.h +
          " /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length " + J.bytes.length + " >>\nstream\n");
        put(J.bytes); put("\nendstream\nendobj\n");
        var cs = "q " + pw + " 0 0 " + phh + " 0 0 cm /Im0 Do Q";
        obj(co); put(co + " 0 obj\n<< /Length " + cs.length + " >>\nstream\n" + cs + "\nendstream\nendobj\n");
        obj(po); put(po + " 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 " + pw + " " + phh + "] /Resources << /XObject << /Im0 " + io + " 0 R >> >> /Contents " + co + " 0 R >>\nendobj\n");
      }
      var total = 3 + pages * 3, xref = len;
      var x = "xref\n0 " + (total + 1) + "\n0000000000 65535 f \n";
      for (var n = 1; n <= total; n++) x += ("0000000000" + offsets[n]).slice(-10) + " 00000 n \n";
      put(x + "trailer\n<< /Size " + (total + 1) + " /Root 1 0 R /Info 3 0 R >>\nstartxref\n" + xref + "\n%%EOF\n");
      var all = new Uint8Array(len), p = 0;
      parts.forEach(function (u8) { all.set(u8, p); p += u8.length; });
      var s = "", CH = 0x8000;
      for (var o = 0; o < all.length; o += CH) s += String.fromCharCode.apply(null, all.subarray(o, o + CH));
      dioxus.send("data:application/pdf;base64," + btoa(s));
    } catch (e) { dioxus.send(""); }
  };
  img.onerror = function () { dioxus.send(""); };
  img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
} catch (e) { dioxus.send(""); }
