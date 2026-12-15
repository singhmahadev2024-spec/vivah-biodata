// Website behaviour: scroll animations (AOS) and animated numbers. Runs in <head>, so the class below is set before the page paints.
(function () {
  "use strict";
  var root = document.documentElement;
  root.classList.add("vb-js");
  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  function fmt(n) { try { return n.toLocaleString("en-IN"); } catch (e) { return String(n); } }

  function counters() {
    var nodes = document.querySelectorAll("[data-count]");
    if (!nodes.length) return;
    function run(n) {
      var end = parseFloat(n.getAttribute("data-count")) || 0, t0 = null, dur = 1400;
      if (reduce || !window.requestAnimationFrame) { n.textContent = fmt(end); return; }
      function step(t) {
        if (t0 === null) t0 = t;
        var p = Math.min(1, (t - t0) / dur), e = 1 - Math.pow(1 - p, 3);
        n.textContent = fmt(Math.round(end * e));
        if (p < 1) requestAnimationFrame(step);
      }
      requestAnimationFrame(step);
    }
    if (!("IntersectionObserver" in window)) { Array.prototype.forEach.call(nodes, function (n) { n.textContent = fmt(parseFloat(n.getAttribute("data-count")) || 0); }); return; }
    var io = new IntersectionObserver(function (es) {
      es.forEach(function (e) { if (e.isIntersecting) { io.unobserve(e.target); run(e.target); } });
    }, { threshold: 0.4 });
    Array.prototype.forEach.call(nodes, function (n) { io.observe(n); });
  }

  function start() {
    if (window.AOS) window.AOS.init({ duration: 700, easing: "ease-out-cubic", once: true, offset: 60, disable: reduce });
    counters();
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start); else start();
})();
