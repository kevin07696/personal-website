// The project sketches. Point at one and it squares up, swings round and gains
// depth, like a sketch turning into a part in CAD.
//
// Each card links to its model in data-sketch: a list of flat shapes with a
// depth. Until the model loads, the card shows the still drawing from the server.
//
// The fields of a shape:
//   t     type: s solid, f filled, l line, t text
//   b, a  its corners when built, and as first drawn by hand (a is left out if the same)
//   z, d  where its back face sits, and how deep it is
//   o     how far its lines overshoot the corners in the hand drawing
//   h, v  h is a note that fades in at the end, v a part that only shows in 3D
//   g, w  g fills it with color once built, w always fills it with the page color
//   s, x, y, an  the words of a text, where they go and how they are aligned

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
        s.svg.innerHTML = drawing(s.model, s.x, s.turn);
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

// ── Drawing ──

const clamp = (v) => Math.min(1, Math.max(0, v));
const spot = ([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`;
const line = (points) => 'M' + points.map(spot).join('L');
const loop = (points) => line(points) + 'Z';

// The SVG for a model, part way from a flat drawing (built = 0) to a 3D part (built = 1).
// First the drawing squares up, then the view swings round and it gains depth.
function drawing(model, built, turn) {
    const squared = clamp(built / 0.4);
    const swing = Math.max(0, (built - 0.3) / 0.7); // The spring may take this a little past 1.
    const depth = clamp(swing);
    const project = camera(swing, depth, turn);

    return model.map((shape) => {
        const shown = shape.h ? clamp((built - 0.6) / 0.4) : shape.v ? depth : 1;
        if (shown <= 0) return '';
        const fade = shown < 1 ? ` opacity="${shown.toFixed(2)}"` : '';
        if (shape.t === 't') return words(shape, project, fade);

        const drawn = shape.a || shape.b;
        const corners = shape.b.map(([x, y], i) => [drawn[i][0] + (x - drawn[i][0]) * squared, drawn[i][1] + (y - drawn[i][1]) * squared]);
        const at = (z) => corners.map(([x, y]) => project(x, y, z));
        if (shape.t === 'f') return `<path class="f" d="${loop(at(shape.z))}"${fade}></path>`;
        if (shape.t === 'l') return `<path class="${shape.h ? 'note' : ''}" d="${line(at(shape.z))}"${fade}></path>`;

        const front = at(shape.z + shape.d), back = at(shape.z);
        return (shape.d && depth > 0 ? sides(corners, front, back, fade) : '')
            + face(shape, front, squared, depth, fade)
            + (squared < 1 && shape.o ? overshoot(front, shape.o * (1 - squared)) : '');
    }).join('');
}

// Turns a point in the model into a spot in the 384 by 250 drawing.
function camera(swing, depth, turn) {
    const yaw = (0.62 + turn * 0.3) * swing, pitch = 0.46 * swing, scale = 1 - 0.1 * swing;
    return (x, y, z) => {
        const dx = x - 192, dy = y - 125, dz = (z - 20) * depth;
        const across = dx * Math.cos(yaw) + dz * Math.sin(yaw), toward = dz * Math.cos(yaw) - dx * Math.sin(yaw);
        return [192 + scale * across, 125 + scale * (dy * Math.cos(pitch) + toward * Math.sin(pitch))];
    };
}

// Words lie flat on the model, so they lean with it.
function words({ x, y, z, s, an }, project, fade) {
    const [left, top] = project(x, y, z), right = project(x + 1, y, z), below = project(x, y + 1, z);
    const matrix = [right[0] - left, right[1] - top, below[0] - left, below[1] - top, left, top].map((n) => n.toFixed(4)).join(' ');
    return `<text text-anchor="${an}" transform="matrix(${matrix})"${fade}>${s}</text>`;
}

// The sides you can see, from right to left. Faces that lie flat are lighter.
function sides(corners, front, back, fade) {
    const round = corners.length > 8, visible = [];
    corners.forEach(([x, y], i) => {
        const j = (i + 1) % corners.length, [nextX, nextY] = corners[j];
        const side = [front[j], front[i], back[i], back[j]];
        if (Math.hypot(nextX - x, nextY - y) < 0.01 || area(side) <= 0) return;
        visible.push({ side, right: x + nextX, flat: Math.abs(nextX - x) > Math.abs(nextY - y) });
    });
    visible.sort((a, b) => b.right - a.right);
    const faces = visible.map(({ side, flat }) => `<path class="side-face" d="${loop(side)}" style="fill:${tint(flat ? 45 : 100)}${round ? ';stroke:none' : ''}"${fade}></path>`);
    // A round part is many thin sides, so draw one line around them all.
    return faces.join('') + (round ? `<path class="side-face" d="${loop(hull([...front, ...back]))}"${fade}></path>` : '');
}

function face(shape, front, squared, depth, fade) {
    const fill = shape.g ? tint(Math.round(depth * 60)) : shape.w || squared > 0 ? 'var(--page)' : 'none';
    const byHand = squared < 1 && shape.o; // overshoot() draws the edges instead.
    return `<path d="${loop(front)}" style="fill:${fill}${byHand ? ';stroke:none' : ''}"${fade}></path>`;
}

const tint = (percent) => `color-mix(in srgb,var(--accent) ${percent}%,var(--page))`;

// Edges that run a little past each corner, the way a hand sketches them.
function overshoot(points, by) {
    return points.map((from, i) => {
        const to = points[(i + 1) % points.length], length = Math.hypot(to[0] - from[0], to[1] - from[1]);
        if (length < 0.5) return '';
        const past = length > 9 ? by / length : 0, dx = (to[0] - from[0]) * past, dy = (to[1] - from[1]) * past;
        return `<path d="${line([[from[0] - dx, from[1] - dy], [to[0] + dx, to[1] + dy]])}"></path>`;
    }).join('');
}

// Twice the area of a shape. It is negative when the shape faces away.
const area = (points) => points.reduce((sum, [x, y], i) => {
    const [nextX, nextY] = points[(i + 1) % points.length];
    return sum + x * nextY - nextX * y;
}, 0);

// The outline around a set of points (Andrew's monotone chain).
function hull(points) {
    const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    const turns = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    const half = (list) => {
        const chain = [];
        for (const point of list) {
            while (chain.length > 1 && turns(chain.at(-2), chain.at(-1), point) <= 0) chain.pop();
            chain.push(point);
        }
        return chain.slice(0, -1);
    };
    return [...half(sorted), ...half(sorted.reverse())];
}
