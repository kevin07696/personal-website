// The project sketches. Point at one and it squares up, swings round and gains
// depth, like a sketch turning into a part in CAD.
//
// Each card links to its model in data-sketch: a list of flat shapes with a
// depth. Until the model loads, the card shows the still drawing from the server.
//
// Shape fields: t is the type (s solid, f filled, l line, t text); b its corners
// and a the same corners as first drawn by hand; z and d its position and depth;
// o how far the lines overshoot; h and v mark parts that only appear in 3D.

const still = matchMedia('(prefers-reduced-motion: reduce)');
const touch = matchMedia('(hover: none)').matches;
const sketches = new Map();
let frame = 0;

const wake = () => { frame ||= requestAnimationFrame(tick); };

// Every sketch is a spring: x runs from 0, flat, to 1, built.
function tick() {
    let busy = false;
    for (const s of sketches.values()) {
        if (s.x === s.to && !s.v && s.turn === s.aim) continue;
        s.v = (s.v + (s.to - s.x) * 0.045) * 0.76;
        s.x += s.v;
        s.turn += (s.aim - s.turn) * 0.15;
        if (still.matches || Math.abs(s.to - s.x) + Math.abs(s.v) + Math.abs(s.aim - s.turn) < 0.002) { s.x = s.to; s.v = 0; s.turn = s.aim; }
        else busy = true;
        draw(s);
    }
    frame = 0;
    if (busy) wake();
}

function build(card, on) {
    card.classList.toggle('on', on);
    const s = sketches.get(card);
    if (!s) return;
    s.to = on ? 1 : 0;
    if (!on) s.aim = 0;
    wake();
}

const cards = [...document.querySelectorAll('.card')];
for (const card of cards) {
    if (!card.dataset.sketch) continue;
    fetch(card.dataset.sketch).then((r) => r.json()).then((model) => {
        sketches.set(card, { model, svg: card.querySelector('.sketch'), x: 0, v: 0, to: 0, turn: 0, aim: 0 });
        if (card.classList.contains('on')) build(card, true);
    }).catch(() => { /* The still drawing stays. */ });
}

if (touch) {
    // No pointer to hover with, so each sketch builds itself as it scrolls into view.
    const seen = new IntersectionObserver((entries) => {
        for (const { target, isIntersecting } of entries) {
            build(target, isIntersecting);
            if (isIntersecting) document.dispatchEvent(new CustomEvent('hint', { detail: target.dataset.hint }));
        }
    }, { threshold: 0.6 });
    cards.forEach((card) => seen.observe(card));
} else {
    for (const card of cards) {
        card.addEventListener('pointerenter', () => build(card, true));
        card.addEventListener('pointerleave', () => build(card, card.matches(':focus-visible')));
        card.addEventListener('focus', () => { if (card.matches(':focus-visible')) build(card, true); });
        card.addEventListener('blur', () => build(card, false));
        card.addEventListener('lit', (e) => build(card, e.detail));
        // Moving across the card turns the part a little.
        card.addEventListener('pointermove', (e) => {
            const s = sketches.get(card), box = card.getBoundingClientRect();
            if (s) { s.aim = (e.clientX - box.left) / box.width * 2 - 1; wake(); }
        });
    }
}

// First the sketch squares up, then the view swings round and it gains thickness.
function draw(s) {
  const c = (v) => Math.min(1, Math.max(0, v)), sq = c(s.x / 0.4), d3 = Math.max(0, (s.x - 0.3) / 0.7), up = c(d3);
  const yaw = (0.62 + s.turn * 0.3) * d3, pit = 0.46 * d3, k = 1 - 0.1 * d3, cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pit), sp = Math.sin(pit);
  const P = (x, y, z) => { const X = x - 192, Y = y - 125, Z = (z - 20) * up, a = X * cy + Z * sy, b = Z * cy - X * sy; return [192 + k * a, 125 + k * (Y * cp + b * sp)]; };
  const f = (p) => p[0].toFixed(1) + ' ' + p[1].toFixed(1), poly = (ps) => 'M' + ps.map(f).join('L') + 'Z';
  const area = (ps) => ps.reduce((t, p, i) => { const q = ps[(i + 1) % ps.length]; return t + p[0] * q[1] - q[0] * p[1]; }, 0);
  let o = '';
  for (const e of s.model) {
    const op = e.h ? c((s.x - 0.6) / 0.4) : e.v ? up : 1; if (op <= 0) continue;
    const at = op < 1 ? ` opacity="${op.toFixed(2)}"` : '';
    if (e.t === 't') {
      const [x, y] = P(e.x, e.y, e.z), u = P(e.x + 1, e.y, e.z), v = P(e.x, e.y + 1, e.z);
      o += `<text text-anchor="${e.an}" transform="matrix(${[u[0] - x, u[1] - y, v[0] - x, v[1] - y, x, y].map((n) => n.toFixed(4)).join(' ')})"${at}>${e.s}</text>`; continue;
    }
    const a = e.a || e.b, ps = e.b.map((b, i) => [a[i][0] + (b[0] - a[i][0]) * sq, a[i][1] + (b[1] - a[i][1]) * sq]);
    if (e.t === 'f') { o += `<path class="f" d="${poly(ps.map((p) => P(p[0], p[1], e.z)))}"${at}></path>`; continue; }
    if (e.t === 'l') { o += `<path class="${e.h ? 'note' : ''}" d="M${ps.map((p) => f(P(p[0], p[1], e.z))).join('L')}"${at}></path>`; continue; }
    const F = ps.map((p) => P(p[0], p[1], e.z + e.d)), B = ps.map((p) => P(p[0], p[1], e.z)), n = ps.length;
    if (e.d && up > 0) {
      const sides = [];
      for (let i = 0; i < n; i++) {
        const j = (i + 1) % n, q = [F[j], F[i], B[i], B[j]]; if (Math.hypot(ps[j][0] - ps[i][0], ps[j][1] - ps[i][1]) < 0.01 || area(q) <= 0) continue;
        const top = Math.abs(ps[j][0] - ps[i][0]) > Math.abs(ps[j][1] - ps[i][1]);
        sides.push([ps[i][0] + ps[j][0], q, top]);
      }
      sides.sort((x, y) => y[0] - x[0]);
      const round = n > 8;
      for (const [, q, top] of sides) o += `<path class="side-face" d="${poly(q)}" style="fill:color-mix(in srgb,var(--accent) ${top ? 45 : 100}%,var(--page))${round ? ';stroke:none' : ''}"${at}></path>`;
      if (round) o += `<path class="side-face" d="${hull(F.concat(B))}"${at}></path>`;
    }
    const fill = e.g ? `color-mix(in srgb,var(--accent) ${Math.round(up * 60)}%,var(--page))` : e.w || sq > 0 ? 'var(--page)' : 'none', w = 1 - sq;
    o += `<path d="${poly(F)}" style="fill:${fill}${w > 0 && e.o ? ';stroke:none' : ''}"${at}></path>`;
    if (w > 0 && e.o) for (let i = 0; i < n; i++) {
      const p = F[i], q = F[(i + 1) % n], L = Math.hypot(q[0] - p[0], q[1] - p[1]); if (L < 0.5) continue;
      const m = L > 9 ? e.o * w / L : 0, dx = (q[0] - p[0]) * m, dy = (q[1] - p[1]) * m; o += `<path d="M${f([p[0] - dx, p[1] - dy])}L${f([q[0] + dx, q[1] + dy])}"></path>`;
    }
  }
  s.svg.innerHTML = o;
}
function hull(ps) {
  const a = [...ps].sort((p, q) => p[0] - q[0] || p[1] - q[1]), x = (o, p, q) => (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0]);
  const half = (l) => { const h = []; for (const p of l) { while (h.length > 1 && x(h[h.length - 2], h[h.length - 1], p) <= 0) h.pop(); h.push(p); } h.pop(); return h; };
  return 'M' + half(a).concat(half(a.reverse())).map((p) => p[0].toFixed(1) + ' ' + p[1].toFixed(1)).join('L') + 'Z';
}
