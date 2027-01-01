// The small moving sketches beside each entry in the Microduck log. Each duck is
// a few 3D blocks drawn with the same overshooting lines as the big sketch.
//
// data-duck picks one: "look" turns its head and "walk" steps along on its tether.

const slow = matchMedia('(prefers-reduced-motion: reduce)');
const touch = matchMedia('(hover: none)').matches;
const PLAY_FOR = 4800;

for (const box of document.querySelectorAll('[data-duck]')) {
    const svg = box.querySelector('svg'), kind = box.dataset.duck;
    let t = 0, last = 0, until = 0, over = false, running = false;

    const frame = (now) => {
        t += Math.min(50, now - (last || now)) / 1000;
        last = now;
        svg.innerHTML = duck(kind, t);
        if (over || now < until) requestAnimationFrame(frame);
        else running = false;
    };
    const go = () => { if (!running && !slow.matches) { running = true; last = 0; requestAnimationFrame(frame); } };
    const playOnce = () => { until = performance.now() + PLAY_FOR; go(); };

    svg.innerHTML = duck(kind, 0);
    box.addEventListener('pointerenter', () => { over = true; go(); });
    box.addEventListener('pointerleave', () => { over = false; });
    box.addEventListener('pointerdown', playOnce);
    if (touch) new IntersectionObserver((seen) => { if (seen.at(-1).isIntersecting) playOnce(); else until = 0; }, { threshold: 0.6 }).observe(box);
}

// One frame of a duck at time t, in seconds.
function duck(kind, t) {
  const look = kind === 'look', view = look ? -1.12 : 0, pan = look ? 0.8 * Math.sin(t * 1.7) : 0, ph = t * 2.6, gap = kind === 'apart' ? (1 - Math.cos(t * 2.6)) / 2 : 0;
  const bob = kind === 'walk' ? Math.cos(2 * ph) * 1.6 : 0, cv = Math.cos(view), sv = Math.sin(view), n = (v) => v.toFixed(1); let o = '';
  const P = ([x, y, z]) => look ? [146 + 1.5 * ((x - 232) * cv + z * sv), 18 + 1.5 * ((y - 10) * 0.9 + (z * cv - (x - 232) * sv) * 0.44)] : [150 + x - 196, y];
  const face = (q) => { const p = q.map(P), a = p.reduce((s, c, i) => { const d = p[(i + 1) % p.length]; return s + c[0] * d[1] - d[0] * c[1]; }, 0); if (a <= 0.5) return;
    o += `<path d="M${p.map((c) => n(c[0]) + ' ' + n(c[1])).join('L')}Z" style="fill:var(--page);stroke:none"></path>`;
    p.forEach((c, i) => { const d = p[(i + 1) % p.length], L = Math.hypot(d[0] - c[0], d[1] - c[1]); if (L < 0.5) return; const m = L > 9 ? Math.min(3.5, L * 0.12) / L : 0, x = (d[0] - c[0]) * m, y = (d[1] - c[1]) * m; o += `<path d="M${n(c[0] - x)} ${n(c[1] - y)}L${n(d[0] + x)} ${n(d[1] + y)}"></path>`; }); };
  const block = (b, z, d, turn) => { const r = turn || ((p) => p), F = b.map((c) => r([c[0], c[1], z + d])), B = b.map((c) => r([c[0], c[1], z]));
    b.forEach((c, i) => { const j = (i + 1) % b.length; face([F[j], F[i], B[i], B[j]]); }); face(F); };
  const ring = (x, y, z, r, turn) => { const f = turn || ((p) => p), q = Array.from({ length: 20 }, (_, i) => P(f([x + r * Math.cos(i * Math.PI / 10), y + r * Math.sin(i * Math.PI / 10), z]))); o += `<path d="M${q.map((c) => n(c[0]) + ' ' + n(c[1])).join('L')}Z" style="fill:var(--page)"></path>`; };
  const bar = (p, q, w) => { const L = Math.hypot(q[0] - p[0], q[1] - p[1]), x = -(q[1] - p[1]) / L * w / 2, y = (q[0] - p[0]) / L * w / 2; return [[p[0] - x, p[1] - y], [q[0] - x, q[1] - y], [q[0] + x, q[1] + y], [p[0] + x, p[1] + y]]; };
  const leg = (z, a) => { const H = [168, 128 + bob + gap * 6], walk = kind === 'walk'; let A = [172, 202 + gap * 13], K = [196, 164 + gap * 9];
    if (walk) { const s = ((a / (2 * Math.PI)) % 1 + 1) % 1, st = s < 0.6; A = [st ? 200 - 44 * (s / 0.6) : 156 + 44 * (1 - Math.cos((s - 0.6) / 0.4 * Math.PI)) / 2, 202 - (st ? 0 : 15 * Math.sin((s - 0.6) / 0.4 * Math.PI))];
      const dx = A[0] - H[0], dy = A[1] - H[1], D = Math.min(90, Math.hypot(dx, dy)), h = Math.sqrt(Math.max(0, 45.3 * 45.3 - D * D / 4)); K = [H[0] + dx / 2 + dy / D * h, H[1] + dy / 2 - dx / D * h]; }
    const e = gap * 5, f = A[1] + 2 + gap * 5; block([[A[0] - 20, f], [A[0] + 38, f], [A[0] + 44, f + 12], [A[0] - 20, f + 12]], z - 4, 24); block(bar([K[0], K[1] + e], [A[0], A[1] - e], 17), z + 2, 12); block(bar([H[0], H[1] + e], [K[0], K[1] - e], 18), z, 14);
    for (const c of [H, K, A]) ring(c[0], c[1], z + 14, 7); };
  if (look) { // Only the head moves: it sits on its neck and sweeps its view from side to side.
    const c = Math.cos(pan), w = Math.sin(pan), spin = ([x, y, z]) => [232 + (x - 232) * c - z * w, y, (x - 232) * w + z * c], at = (r, a) => P(spin([232 + r * Math.cos(a), 45, r * Math.sin(a)]));
    block([[198, 98], [266, 98], [266, 110], [198, 110]], -28, 56); block([[222, 60], [242, 60], [242, 98], [222, 98]], -9, 18); block([[210, 24], [268, 24], [278, 38], [278, 62], [210, 62]], -17, 34, spin);
    for (const z of [17, -17]) if (Math.sign(z) * (c * cv + w * sv) > 0.08) ring(252, 42, z, 8, spin);
    const arc = Array.from({ length: 13 }, (_, i) => at(138, -0.42 + i * 0.07)).map((q) => n(q[0]) + ' ' + n(q[1])).join('L'), a = at(48, -0.3), b = at(48, 0.3);
    o += `<path d="M${n(a[0])} ${n(a[1])}L${arc}L${n(b[0])} ${n(b[1])}Z" style="fill:color-mix(in srgb,var(--accent) 26%,transparent);stroke:none"></path><path d="M${n(a[0])} ${n(a[1])}L${arc}L${n(b[0])} ${n(b[1])}" style="stroke-dasharray:7 6"></path>`;
    block([[278, 42], [310, 52], [310, 58], [278, 60]], -11, 22, spin); return o; }
  if (kind === 'walk') { const off = (ph / (2 * Math.PI) * 73) % 24; let g = 'M34 219H266'; for (let x = 52 - off; x < 268; x += 24) if (x > 40) g += `M${n(x)} 219L${n(x - 7)} 227`; o += `<path d="${g}"></path>`; }
  if (kind === 'walk') { const s = 16 + 13 * Math.sin(ph * 0.5 + 0.6); o += `<path d="M22 12H58M28 12l-6-8M40 12l-6-8M52 12l-6-8M40 12C34 ${n(52 + s)} 66 ${n(58 + s)} 92 ${n(88 + bob)}"></path>`; }
  const up = gap * 16, dn = bob * 0.8; leg(-30, ph + Math.PI);
  block([[112, 104], [134, 84], [216, 84], [226, 104], [214, 138], [132, 138]].map(([x, y]) => [x - gap * 8, y + dn - up * 0.2]), -18, 36); leg(18, ph);
  block(bar([208 + gap * 6, 96 + dn - up * 0.7], [232 + gap * 6, 58 + dn - up], 18), -8, 16);
  const c = Math.cos(pan), w = Math.sin(pan), hy = dn - up * 1.1, spin = ([x, y, z]) => [232 + (x - 232) * c - z * w, y + hy, (x - 232) * w + z * c], sh = (a, k) => a.map(([x, y]) => [x + k, y]);
  block(sh([[210, 24], [268, 24], [278, 38], [278, 62], [210, 62]], gap * 6), -17, 34, spin);
  if (c * cv + w * sv > 0.05) ring(252 + gap * 10, 42, 17, 8, spin);
  block(sh([[278, 42], [310, 52], [310, 58], [278, 60]], gap * 16), -11, 22, spin);
  return o;
}
