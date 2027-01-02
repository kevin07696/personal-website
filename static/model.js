// The window that takes a model apart. It's solid, cut open or apart, and each
// has twelve pictures around it, so you can turn it. 36 frames go between solid
// and apart. Parts name themselves when you point at them, and every picture
// zooms in.
//
// The page has the parts list. Nothing else loads until the window opens, and
// then only what's in use: the angle on screen and the ones beside it, a file
// that outlines every part, and a sharper picture once you zoom in.

const FRAMES = 36, ACROSS = 6, SECONDS = 1.7;
const TURNS = 12, MAX_ZOOM = 5;
// The turn closest to the flat side view that it opens on.
const SIDE = 10;
const still = matchMedia('(prefers-reduced-motion: reduce)');
const SVG = 'http://www.w3.org/2000/svg';

for (const model of document.querySelectorAll('.model')) setUp(model, model.closest('.log-entry').querySelector('.open-model'));

function setUp(model, opener) {
    const all = (query) => [...model.querySelectorAll(query)];
    const canvas = model.querySelector('canvas'), paint = canvas.getContext('2d'), sheet = new Image();
    const file = (name) => model.dataset.files.replace('solid.json', name);
    let frame = 0, run = 0, mode = 'solid', angle = SIDE, zoom = 1, sharp = null, settled = 0;

    const stage = model.querySelector('.stage');

    // ── Parts ──
    const row = (part) => model.querySelector(`li[data-part="${part}"]`);

    // Light up a part in the picture and in the list, and name it beside the pointer.
    // A part you clicked stays lit whenever you aren't pointing at another one.
    let picked = 0;
    function light(pointed, pane, pointer) {
        const part = pointed || picked;
        for (const el of all('.lit')) el.classList.remove('lit');
        for (const el of all('.part-name')) el.hidden = true;
        if (!part) return;
        const group = row(part).closest('details');
        (group && !group.open ? group.querySelector('summary') : row(part)).classList.add('lit');
        for (const el of all(`.outline [data-part="${part}"]`)) el.classList.add('lit');
        borders();
        if (!pointed || !pane) return;
        const tag = pane.querySelector('.part-name'), box = pane.getBoundingClientRect(), edge = stage.getBoundingClientRect();
        tag.textContent = `${part}  ${row(part).querySelector('span span').textContent}`;
        tag.hidden = false;
        tag.style.left = Math.max(edge.left + 4, Math.min(edge.right - tag.offsetWidth - 4, pointer.clientX + 14)) - box.left + 'px';
        tag.style.top = Math.max(edge.top + 4, pointer.clientY - 40) - box.top + 'px';
    }

    // A border only helps on a part that's big enough on screen to see inside it.
    function borders() {
        const svg = model.querySelector('.outline.shown');
        if (!svg) return;
        const pixels = svg.getBoundingClientRect().width / svg.viewBox.baseVal.width;
        for (const zone of svg.querySelectorAll('.zone.lit')) {
            const sides = pieces(zone).map((box) => Math.min(box.right - box.left, box.bottom - box.top));
            zone.classList.toggle('bordered', Math.max(...sides) * pixels >= 24);
        }
    }

    // Bring a part's row to the middle of the list. Only the list scrolls, so the picture stays in view.
    const list = model.querySelector('.parts');
    function find(part) {
        const line = row(part), group = line.closest('details');
        if (group) group.open = true;
        list.scrollTo({ top: line.offsetTop - (list.clientHeight - line.offsetHeight) / 2, behavior: still.matches ? 'auto' : 'smooth' });
    }

    let dragged = false;
    // After a click the picture moves under a mouse that doesn't. That isn't pointing at something new.
    let rests = '';
    const spotOf = (e) => `${Math.round(e.clientX)} ${Math.round(e.clientY)}`;
    const zoneAt = (e) => e.target.closest('.outline [data-part]')?.dataset.part;
    for (const pane of all('.pane')) {
        pane.addEventListener('pointermove', (e) => { if (rests !== spotOf(e)) { rests = ''; light(zoneAt(e), pane, e); } });
        pane.addEventListener('pointerleave', (e) => { if (e.pointerType === 'mouse') light(); });
    }
    // Click a part to keep it lit, or empty paper to clear it.
    stage.addEventListener('click', (e) => {
        if (dragged) return;
        picked = zoneAt(e);
        rests = spotOf(e);
        if (picked) find(picked);
        light(picked, e.target.closest('.pane'), e);
        if (picked) approach(picked, e);
    });
    list.addEventListener('click', (e) => { const line = e.target.closest('li'); if (line) { picked = line.dataset.part; light(); approach(picked); } });
    list.addEventListener('pointerover', (e) => light(e.target.closest('li')?.dataset.part));
    list.addEventListener('pointerleave', () => light());

    // The outlines sit over each picture. Only the exploded view has numbers.
    const outlined = new Set();
    async function outline(of) {
        if (outlined.has(of)) return;
        outlined.add(of);
        const views = await (await fetch(file(`${of}.json`))).json();
        for (const [name, { size, zones, labels = [] }] of Object.entries(views)) {
            const svg = document.createElementNS(SVG, 'svg');
            svg.setAttribute('viewBox', `0 0 ${size.join(' ')}`);
            svg.setAttribute('aria-hidden', 'true');
            svg.setAttribute('class', 'outline');
            svg.dataset.view = name;
            svg.innerHTML = zones.map(([part, d, tiny]) => `<path class="zone${tiny ? ' tiny' : ''}" data-part="${part}" d="${d}"/>${tiny ? `<path class="reach" data-part="${part}" d="${d}"/>` : ''}`).join('')
                + labels.map(([part, x, y, u, v]) => `<g data-part="${part}"><path d="M${x} ${y}L${u} ${v}"/><circle cx="${x}" cy="${y}" r="4"/><circle class="number" cx="${u}" cy="${v}" r="28"/><text x="${u}" y="${v}">${part}</text></g>`).join('');
            image(name).after(svg);
        }
        show(model.dataset.view);
    }

    // ── Views ──
    const image = (name) => model.querySelector(`img[data-view="${name}"]`);
    const load = (name) => { const img = image(name); if (!img.src) img.src = file(`${name}.avif`); return img.decode().catch(() => { /* Show the description instead. */ }); };
    const show = (name) => {
        model.dataset.view = name;
        for (const el of all('.pane [data-view]')) el.classList.toggle('shown', el.dataset.view === name);
        sharpen();
    };
    const name = (of = mode, at = angle) => of === 'wire' ? of : of + at;
    // Load the outlines, and the angles one step to either side.
    function prepare(of) {
        if (of !== 'wire') for (const by of [0, 1, TURNS - 1]) load(name(of, (angle + by) % TURNS));
        outline(of).catch(() => { /* The pictures and the list still work. */ });
    }

    // Zoomed in, swap in a picture three times the size. Only one is kept, and
    // it waits until you stop turning or zooming.
    function sharpen() {
        clearTimeout(settled);
        if (sharp && sharp.dataset.view !== model.dataset.view) { sharp.remove(); sharp = null; }
        settled = setTimeout(async () => {
            const view = model.dataset.view, img = image(view);
            if (sharp || !img || img.offsetHeight * devicePixelRatio < img.getAttribute('height') * 1.1) return;
            const big = sharp = img.cloneNode();
            big.alt = '';
            big.src = file(`${view}-large.avif`);
            try { await big.decode(); } catch { if (sharp === big) sharp = null; return; }
            if (sharp === big && model.dataset.view === view) { big.classList.add('shown'); img.after(big); }
        }, 150);
    }

    function draw() {
        const i = Math.round(frame), w = sheet.width / ACROSS;
        paint.clearRect(0, 0, canvas.width, canvas.height);
        paint.drawImage(sheet, i % ACROSS * w, Math.floor(i / ACROSS) * w, w, w, 0, 0, canvas.width, canvas.height);
    }

    // Each change gets a number. A newer one stops the ones before it.
    async function change(steps) {
        const id = ++run;
        model.classList.remove('filling');
        light();
        for (const step of steps) {
            await step(() => id === run);
            if (id !== run) return;
        }
    }
    const see = (of, at) => async (current) => { await load(name(of, at)); if (current()) show(name(of, at)); };
    const wait = () => new Promise((done) => setTimeout(done, 45));
    // The steps from one angle to another, the short way around.
    function spin(of, from, to) {
        const far = (to - from + TURNS * 1.5) % TURNS - TURNS / 2, steps = [];
        for (let i = 1; i <= Math.abs(far); i++) steps.push((from + Math.sign(far) * i + TURNS) % TURNS);
        for (const at of steps) load(name(of, at));
        return steps.flatMap((at) => [see(of, at), wait]);
    }
    // Solid and apart are the two ends of the same movement.
    const play = (end) => (current) => new Promise((done) => {
        if (model.dataset.view !== 'moving') frame = FRAMES - 1 - end;
        draw();
        show('moving');
        let last = 0;
        const step = (now) => {
            if (!current()) return done();
            const by = last ? Math.min(60, now - last) / 1000 / SECONDS * (FRAMES - 1) : 0;
            last = now;
            frame = end ? Math.min(end, frame + by) : Math.max(0, frame - by);
            draw();
            if (frame === end) done(); else requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
    });

    function look(next) {
        if (mode === next) return;
        const was = mode, moving = model.dataset.view === 'moving';
        if (close || (was === 'wire') !== (next === 'wire')) fit();
        mode = next;
        press();
        prepare(next);
        // The movement is only drawn from the front, so turn there, play it, and turn back.
        const plays = !still.matches && sheet.complete && sheet.width && was !== 'wire' && (next === 'apart' || (was === 'apart' && next === 'solid'));
        if (!plays) return change([see(next, angle)]);
        const apart = next === 'apart';
        change([...(moving ? [] : spin(apart ? 'solid' : 'apart', angle, 0)), play(apart ? FRAMES - 1 : 0), see(next, 0), ...spin(next, 0, angle)]);
    }
    function turn(by) {
        if (mode === 'wire') return;
        angle = (angle + by + TURNS) % TURNS;
        prepare(mode);
        change([see(mode, angle), follow]);
    }
    // Zoomed in on a part, keep it in the middle as the model turns.
    const follow = async () => { if (close) { close = ''; approach(picked); } };
    const press = () => {
        for (const button of all('.views button')) button.setAttribute('aria-pressed', button.dataset.view === mode);
        for (const button of all('[data-turn]')) button.disabled = mode === 'wire';
    };
    model.querySelector('.views').addEventListener('click', (e) => { const button = e.target.closest('button'); if (button) look(button.dataset.view); });

    // ── Zoom ──
    // Moving the picture yourself, or changing it, stops any movement towards a part.
    const land = () => { flight++; close = ''; };
    // A bigger picture makes the stage scroll. The spot at x and y stays where it is.
    function zoomTo(to, x, y) {
        const pane = all('.pane').find((el) => el.offsetWidth), frame = stage.getBoundingClientRect(), before = pane.getBoundingClientRect();
        x ??= frame.left + frame.width / 2;
        y ??= frame.top + frame.height / 2;
        land();
        setZoom(to);
        const after = pane.getBoundingClientRect();
        stage.scrollLeft += after.left + (x - before.left) / before.width * after.width - x;
        stage.scrollTop += after.top + (y - before.top) / before.height * after.height - y;
        light();
        sharpen();
    }
    // Zoom in on a part you clicked. Many parts are in several places, so go to the one under
    // the pointer, else the one its number points at, else the biggest. Clicking the same one
    // again goes back to the whole picture.
    let close = '', flight = 0;
    function pieces(zone) {
        return zone.getAttribute('d').split('z').filter(Boolean).map((d) => {
            const n = d.match(/-?\d+/g).map(Number), box = { left: n[0], right: n[0], top: n[1], bottom: n[1] };
            for (let i = 2, [x, y] = n; i < n.length; i += 2) {
                x += n[i]; y += n[i + 1];
                box.left = Math.min(box.left, x); box.right = Math.max(box.right, x);
                box.top = Math.min(box.top, y); box.bottom = Math.max(box.bottom, y);
            }
            return box;
        });
    }
    function approach(part, e) {
        const svg = model.querySelector('.outline.shown'), zone = svg?.querySelector(`.zone[data-part="${part}"]`), boxes = zone ? pieces(zone) : [];
        if (!boxes.length) return;
        const on = svg.getBoundingClientRect(), { width, height } = svg.viewBox.baseVal, away = (b, x, y) => Math.hypot(Math.max(b.left - x, 0, x - b.right), Math.max(b.top - y, 0, y - b.bottom));
        const size = (b) => (b.right - b.left) * (b.bottom - b.top), dot = svg.querySelector(`g[data-part="${part}"] circle`);
        const at = e?.target.closest('path[data-part]') ? [(e.clientX - on.left) / on.width * width, (e.clientY - on.top) / on.height * height] : dot && [dot.cx.baseVal.value, dot.cy.baseVal.value];
        const box = boxes.reduce((a, b) => { const by = at ? away(a, ...at) - away(b, ...at) : 0; return by > 0 || (by === 0 && (at ? size(b) < size(a) : size(b) > size(a))) ? b : a; });
        const name = [model.dataset.view, part, box.left, box.top].join();
        if (close === name) { close = ''; return fly(1, .5, .5); }
        const room = .45 * Math.min(stage.offsetWidth / ((box.right - box.left) * on.width / zoom / width), stage.offsetHeight / ((box.bottom - box.top) * on.height / zoom / height));
        fly(Math.max(1, Math.min(MAX_ZOOM, room)), ((box.left + box.right) / 2) / width, (box.top + box.bottom) / 2 / height, svg);
        close = name;
    }
    // Move smoothly until that spot of the picture is in the middle of the stage.
    function fly(to, u, v, from) {
        const pane = all('.pane').find((el) => el.offsetWidth), id = flight + 1, began = zoom, frame = stage.getBoundingClientRect();
        const inner = (from ?? pane).getBoundingClientRect(), outer = pane.getBoundingClientRect();
        // The spot as a share of the pane, which the outline can be narrower than.
        u = (inner.left + u * inner.width - outer.left) / outer.width;
        v = (inner.top + v * inner.height - outer.top) / outer.height;
        const x = outer.left + u * outer.width, y = outer.top + v * outer.height, start = performance.now(), time = still.matches ? 0 : 420;
        flight = id;
        for (const el of all('.part-name')) el.hidden = true;
        const step = (now) => {
            if (id !== flight) return;
            const t = time ? Math.min(1, Math.max(0, now - start) / time) : 1, k = t * t * (3 - 2 * t);
            setZoom(began * (to / began) ** k);
            const box = pane.getBoundingClientRect();
            stage.scrollLeft += (box.left + u * box.width - (x + (frame.left + frame.width / 2 - x) * k));
            stage.scrollTop += (box.top + v * box.height - (y + (frame.top + frame.height / 2 - y) * k));
            if (t < 1) requestAnimationFrame(step); else { borders(); sharpen(); }
        };
        step(start);
    }
    function setZoom(to) {
        zoom = Math.max(1, Math.min(MAX_ZOOM, to));
        if (zoom < 1.02) zoom = 1;
        stage.style.setProperty('--zoom', zoom);
        // The numbers grow more slowly than the picture, so they don't cover it.
        stage.style.setProperty('--less', zoom ** -.7);
        stage.classList.toggle('zoomed', zoom > 1);
    }
    function fit() {
        land();
        zoom = 1;
        stage.style.removeProperty('--zoom');
        stage.style.removeProperty('--less');
        stage.classList.remove('zoomed');
        stage.scrollTo(0, 0);
    }
    function reset() {
        fit();
        turn(-angle);
    }
    // On a trackpad, pinch or scroll to zoom and swipe sideways to turn. A pinch arrives as a wheel with Ctrl held, and works anywhere in the window.
    let swiped = 0;
    const spot = (e) => stage.contains(e.target) ? [e.clientX, e.clientY] : [];
    model.addEventListener('wheel', (e) => {
        const pinch = e.ctrlKey;
        if (!pinch && !stage.contains(e.target)) return;
        e.preventDefault();
        if (!pinch && Math.abs(e.deltaX) > Math.abs(e.deltaY)) {
            if (mode === 'wire') { stage.scrollLeft += e.deltaX; return; }
            swiped += e.deltaX;
            if (Math.abs(swiped) >= 60) { turn(Math.sign(swiped)); swiped = 0; }
            return;
        }
        swiped = 0;
        zoomTo(zoom * Math.exp(-Math.max(-60, Math.min(60, e.deltaY)) / (pinch ? 60 : 240)), ...spot(e));
    }, { passive: false });
    // Safari on a Mac sends its own pinch events instead.
    if (matchMedia('(hover: hover)').matches) {
        let began = 1;
        model.addEventListener('gesturestart', (e) => { e.preventDefault(); began = zoom; });
        model.addEventListener('gesturechange', (e) => { e.preventDefault(); zoomTo(began * e.scale, ...spot(e)); });
        model.addEventListener('gestureend', (e) => { e.preventDefault(); });
    }
    // A mouse drags the picture. Fingers scroll it by themselves.
    stage.addEventListener('pointerdown', (e) => {
        dragged = false;
        flight++;
        if (e.pointerType !== 'mouse' || e.button || zoom === 1) return;
        const from = [e.clientX + stage.scrollLeft, e.clientY + stage.scrollTop], start = [e.clientX, e.clientY];
        const move = (e) => {
            if (!dragged && Math.hypot(e.clientX - start[0], e.clientY - start[1]) < 4) return;
            dragged = true;
            close = '';
            stage.classList.add('dragging');
            stage.scrollTo(from[0] - e.clientX, from[1] - e.clientY);
        };
        const drop = () => { removeEventListener('pointermove', move); stage.classList.remove('dragging'); };
        addEventListener('pointermove', move);
        addEventListener('pointerup', drop, { once: true });
        addEventListener('pointercancel', drop, { once: true });
    });
    stage.addEventListener('dragstart', (e) => e.preventDefault());

    model.querySelector('.handles').addEventListener('click', (e) => {
        const button = e.target.closest('button');
        if (button?.dataset.turn) turn(Number(button.dataset.turn));
        else if (button?.dataset.zoom) zoomTo(zoom * 1.5 ** Number(button.dataset.zoom));
        else if (button) reset();
    });
    model.addEventListener('keydown', (e) => {
        if (e.ctrlKey || e.metaKey || e.altKey) return;
        const act = { ArrowLeft: () => turn(1), ArrowRight: () => turn(-1), '+': () => zoomTo(zoom * 1.5), '=': () => zoomTo(zoom * 1.5), '-': () => zoomTo(zoom / 1.5), 0: reset }[e.key];
        if (act) { e.preventDefault(); act(); }
    });

    // ── Open and close ──
    // It opens on the side view the sketch shows, and the sketch fills in to become the real thing.
    opener.addEventListener('click', () => {
        if (!model.querySelector('.ghost')) {
            const ghost = opener.querySelector('.sketch').cloneNode(true);
            ghost.setAttribute('class', 'ghost');
            ghost.setAttribute('viewBox', '0 0 900 1640');
            model.querySelector('.solid').append(ghost);
            sheet.src = file('sheet.avif');
        }
        mode = 'solid';
        angle = SIDE;
        setTimeout(() => prepare('solid'), 400);
        run++;
        frame = 0;
        load('side');
        fit();
        press();
        show('side');
        picked = 0;
        light();
        list.scrollTop = 0;
        for (const group of all('details')) group.open = false;
        model.classList.add('filling');
        model.showModal();
        document.dispatchEvent(new CustomEvent('opened', { detail: model }));
    });
    model.querySelector('.close').addEventListener('click', () => model.close());
    // Close on a click outside, but not when a press only ends there.
    let outside = false;
    model.addEventListener('pointerdown', (e) => { outside = e.target === model; });
    model.addEventListener('click', (e) => { if (outside && e.target === model) model.close(); });
    model.addEventListener('close', () => { run++; light(); });
}
