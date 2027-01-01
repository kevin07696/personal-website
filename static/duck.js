// The small moving sketches beside each entry in the Microduck log. Each duck is
// a few 3D blocks drawn with the same overshooting lines as the big sketch.
//
// data-duck picks one: "look" turns its head and "walk" steps along on its tether.
// Both are functions of time in seconds. Points are [x, y, z], with y pointing down
// and z toward you.

const slow = matchMedia('(prefers-reduced-motion: reduce)');
const touch = matchMedia('(hover: none)').matches;
const PLAY_FOR = 4800;

// ── The ducks ──

const HEAD = [[210, 24], [268, 24], [278, 38], [278, 62], [210, 62]];
const BEAK = [[278, 42], [310, 52], [310, 58], [278, 60]];
const BODY = [[112, 104], [134, 84], [216, 84], [226, 104], [214, 138], [132, 138]];
const NECK_X = 232; // The head turns about this line.

// The duck sits still and sweeps its head, and the view from its camera, from side to side.
function look(t) {
    const view = -1.12, turn = 0.8 * Math.sin(t * 1.7);
    const pen = penFor(([x, y, z]) => {
        const across = (x - NECK_X) * Math.cos(view) + z * Math.sin(view), toward = z * Math.cos(view) - (x - NECK_X) * Math.sin(view);
        return [146 + 1.5 * across, 18 + 1.5 * ((y - 10) * 0.9 + toward * 0.44)];
    });
    const spin = ([x, y, z]) => [NECK_X + (x - NECK_X) * Math.cos(turn) - z * Math.sin(turn), y, (x - NECK_X) * Math.sin(turn) + z * Math.cos(turn)];

    pen.block([[198, 98], [266, 98], [266, 110], [198, 110]], -28, 56);
    pen.block([[222, 60], [242, 60], [242, 98], [222, 98]], -9, 18);
    pen.block(HEAD, -17, 34, spin);
    // An eye on each side, drawn only when that side faces us.
    const facing = Math.cos(turn) * Math.cos(view) + Math.sin(turn) * Math.sin(view);
    for (const z of [17, -17]) if (Math.sign(z) * facing > 0.08) pen.ring([252, 42, z], 8, spin);

    // What the camera sees: a slice of a circle in front of the beak.
    const ahead = (distance, angle) => spin([NECK_X + distance * Math.cos(angle), 45, distance * Math.sin(angle)]);
    const arc = Array.from({ length: 13 }, (_, i) => ahead(138, -0.42 + i * 0.07));
    const slice = [ahead(48, -0.3), ...arc, ahead(48, 0.3)];
    pen.path(slice, 'fill:color-mix(in srgb,var(--accent) 26%,transparent);stroke:none', true);
    pen.path(slice, 'stroke-dasharray:7 6');
    pen.block(BEAK, -11, 22, spin);
    return pen.svg();
}

const STRIDE = 44, LIFT = 15, ON_GROUND = 0.6; // The share of each step a foot spends on the ground.
const LEG = 45.3; // From hip to knee, and from knee to ankle.

// The duck walks on the spot while the ground slides under it. Its tether hangs from a rail.
function walk(t) {
    const pace = t * 2.6, bob = Math.cos(2 * pace) * 1.6;
    const pen = penFor(([x, y]) => [x - 46, y]);

    const slide = (pace / (2 * Math.PI) * 73) % 24;
    let ground = 'M34 219H266';
    for (let x = 52 - slide; x < 268; x += 24) if (x > 40) ground += `M${round(x)} 219L${round(x - 7)} 227`;
    pen.raw(ground);
    const slack = 16 + 13 * Math.sin(pace * 0.5 + 0.6);
    pen.raw(`M22 12H58M28 12l-6-8M40 12l-6-8M52 12l-6-8M40 12C34 ${round(52 + slack)} 66 ${round(58 + slack)} 92 ${round(88 + bob)}`);

    const sway = bob * 0.8, lower = (points) => points.map(([x, y]) => [x, y + sway]);
    leg(pen, -30, pace + Math.PI, bob);
    pen.block(lower(BODY), -18, 36);
    leg(pen, 18, pace, bob);
    pen.block(bar([208, 96 + sway], [232, 58 + sway], 18), -8, 16);
    pen.block(lower(HEAD), -17, 34);
    pen.ring([252, 42 + sway, 17], 8);
    pen.block(lower(BEAK), -11, 22);
    return pen.svg();
}

// A leg at depth z. The foot follows its path, and the knee goes wherever that puts it.
function leg(pen, z, phase, bob) {
    const hip = [168, 128 + bob], ankle = footstep(((phase / (2 * Math.PI)) % 1 + 1) % 1);
    const dx = ankle[0] - hip[0], dy = ankle[1] - hip[1], reach = Math.min(90, Math.hypot(dx, dy));
    const bend = Math.sqrt(Math.max(0, LEG * LEG - reach * reach / 4));
    const knee = [hip[0] + dx / 2 + dy / reach * bend, hip[1] + dy / 2 - dx / reach * bend];

    const [x, y] = [ankle[0], ankle[1] + 2];
    pen.block([[x - 20, y], [x + 38, y], [x + 44, y + 12], [x - 20, y + 12]], z - 4, 24);
    pen.block(bar(knee, ankle, 17), z + 2, 12);
    pen.block(bar(hip, knee, 18), z, 14);
    for (const joint of [hip, knee, ankle]) pen.ring([...joint, z + 14], 7);
}

// Where the ankle is at each part of a step, from 0 to 1: back along the ground, then forward through the air.
function footstep(part) {
    if (part < ON_GROUND) return [200 - STRIDE * (part / ON_GROUND), 202];
    const swing = (part - ON_GROUND) / (1 - ON_GROUND) * Math.PI;
    return [156 + STRIDE * (1 - Math.cos(swing)) / 2, 202 - LIFT * Math.sin(swing)];
}

// The corners of a bar of some width between two points.
function bar(from, to, width) {
    const length = Math.hypot(to[0] - from[0], to[1] - from[1]);
    const x = -(to[1] - from[1]) / length * width / 2, y = (to[0] - from[0]) / length * width / 2;
    return [[from[0] - x, from[1] - y], [to[0] - x, to[1] - y], [to[0] + x, to[1] + y], [from[0] + x, from[1] + y]];
}

// ── The pen ──

// Draws blocks with lines that run past their corners. `project` turns a point into a spot
// on the page. Later shapes cover earlier ones, so draw the far ones first.
function penFor(project) {
    let svg = '';
    const line = (spots) => 'M' + spots.map(([x, y]) => `${round(x)} ${round(y)}`).join('L');
    const still = (point) => point;

    // One flat face. Faces that point away are skipped.
    const face = (corners) => {
        const spots = corners.map(project);
        const next = (i) => spots[(i + 1) % spots.length];
        if (spots.reduce((area, [x, y], i) => area + x * next(i)[1] - next(i)[0] * y, 0) <= 0.5) return;
        svg += `<path d="${line(spots)}Z" style="fill:var(--page);stroke:none"></path>`;
        spots.forEach(([x, y], i) => {
            const [toX, toY] = next(i), length = Math.hypot(toX - x, toY - y);
            if (length < 0.5) return;
            const past = length > 9 ? Math.min(3.5, length * 0.12) / length : 0, dx = (toX - x) * past, dy = (toY - y) * past;
            svg += `<path d="${line([[x - dx, y - dy], [toX + dx, toY + dy]])}"></path>`;
        });
    };
    return {
        // A flat shape from z, given some depth. `move` turns or shifts the whole block.
        block(shape, z, depth, move = still) {
            const front = shape.map(([x, y]) => move([x, y, z + depth])), back = shape.map(([x, y]) => move([x, y, z]));
            shape.forEach((_, i) => { const j = (i + 1) % shape.length; face([front[j], front[i], back[i], back[j]]); });
            face(front);
        },
        ring([x, y, z], radius, move = still) {
            const around = Array.from({ length: 20 }, (_, i) => project(move([x + radius * Math.cos(i * Math.PI / 10), y + radius * Math.sin(i * Math.PI / 10), z])));
            svg += `<path d="${line(around)}Z" style="fill:var(--page)"></path>`;
        },
        path(points, style, closed = false) { svg += `<path d="${line(points.map(project))}${closed ? 'Z' : ''}" style="${style}"></path>`; },
        raw(d) { svg += `<path d="${d}"></path>`; },
        svg: () => svg,
    };
}
function round(v) { return v.toFixed(1); }

// ── On the page ──

for (const box of document.querySelectorAll('[data-duck]')) {
    const svg = box.querySelector('svg'), duck = { look, walk }[box.dataset.duck];
    if (!duck) continue;
    let t = 0, last = 0, until = 0, over = false, running = false;

    const frame = (now) => {
        t += Math.min(50, now - (last || now)) / 1000;
        last = now;
        svg.innerHTML = duck(t);
        if (over || now < until) requestAnimationFrame(frame);
        else running = false;
    };
    const go = () => { if (!running && !slow.matches) { running = true; last = 0; requestAnimationFrame(frame); } };
    const playOnce = () => { until = performance.now() + PLAY_FOR; go(); };

    svg.innerHTML = duck(0);
    box.addEventListener('pointerenter', () => { over = true; go(); });
    box.addEventListener('pointerleave', () => { over = false; });
    box.addEventListener('pointerdown', playOnce);
    if (touch) new IntersectionObserver((seen) => { if (seen.at(-1).isIntersecting) playOnce(); else until = 0; }, { threshold: 0.6 }).observe(box);
}
