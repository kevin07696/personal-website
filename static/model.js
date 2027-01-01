// The window that takes a model apart: one picture for each view, 36 frames
// between solid and apart, and parts that name themselves when you point at them.
//
// The page has the parts list. Everything heavy loads when the window opens:
// the pictures, and zones.json, which outlines every part in every view.

const FRAMES = 36, ACROSS = 6, SECONDS = 1.7;
const still = matchMedia('(prefers-reduced-motion: reduce)');
const SVG = 'http://www.w3.org/2000/svg';

for (const model of document.querySelectorAll('.model')) setUp(model, model.closest('.log-entry').querySelector('.open-model'));

function setUp(model, opener) {
    const all = (query) => [...model.querySelectorAll(query)];
    const canvas = model.querySelector('canvas'), paint = canvas.getContext('2d'), sheet = new Image();
    const picture = (name) => `${model.dataset.files}/${name}.webp${new URL(model.dataset.zones, location).search}`;
    let frame = 0, run = 0;

    // ── Parts ──
    const row = (part) => model.querySelector(`li[data-part="${part}"]`);

    // Light up a part in the picture and in the list, and name it beside the pointer.
    function light(part, pane, pointer) {
        for (const el of all('.lit')) el.classList.remove('lit');
        for (const el of all('.part-name')) el.hidden = true;
        if (!part) return;
        const group = row(part).closest('details');
        (group && !group.open ? group.querySelector('summary') : row(part)).classList.add('lit');
        for (const zone of all(`.zone[data-part="${part}"]`)) zone.classList.add('lit');
        if (!pane) return;
        const name = pane.querySelector('.part-name'), box = pane.getBoundingClientRect();
        name.textContent = `${part}  ${row(part).querySelector('span span').textContent}`;
        name.hidden = false;
        name.style.left = Math.max(4, Math.min(pane.clientWidth - name.offsetWidth - 4, pointer.clientX - box.left + 14)) + 'px';
        name.style.top = Math.max(4, pointer.clientY - box.top - 40) + 'px';
    }

    function find(part) {
        const group = row(part).closest('details');
        if (group) group.open = true;
        row(part).scrollIntoView({ block: 'nearest', behavior: still.matches ? 'auto' : 'smooth' });
    }

    const zoneAt = (e) => e.target.closest('.zone')?.dataset.part;
    for (const pane of all('.pane')) {
        pane.addEventListener('pointermove', (e) => light(zoneAt(e), pane, e));
        pane.addEventListener('pointerleave', (e) => { if (e.pointerType === 'mouse') light(); });
        pane.addEventListener('click', (e) => { const part = zoneAt(e); if (part) { find(part); light(part, pane, e); } });
    }
    const list = model.querySelector('.parts');
    list.addEventListener('pointerover', (e) => light(e.target.closest('li')?.dataset.part));
    list.addEventListener('pointerleave', () => light());

    // The outlines sit over each picture. Only the exploded view has numbers.
    async function outline() {
        const views = await (await fetch(model.dataset.zones)).json();
        for (const [view, { size, zones, labels = [] }] of Object.entries(views)) {
            const svg = document.createElementNS(SVG, 'svg');
            svg.setAttribute('viewBox', `0 0 ${size.join(' ')}`);
            svg.setAttribute('aria-hidden', 'true');
            svg.setAttribute('class', 'outline');
            svg.dataset.view = view;
            svg.innerHTML = zones.map(([part, d]) => `<path class="zone" data-part="${part}" d="${d}"/>`).join('')
                + labels.map(([part, x, y, u, v]) => `<g><path d="M${x} ${y}L${u} ${v}"/><circle cx="${x}" cy="${y}" r="4"/><circle class="number" cx="${u}" cy="${v}" r="28"/><text x="${u}" y="${v + 11}">${part}</text></g>`).join('');
            model.querySelector(`img[data-view="${view}"]`).after(svg);
        }
        show(model.dataset.view);
    }

    // ── Views ──
    const load = (view) => {
        for (const img of all('img')) if (!img.src && (!view || img.dataset.view === view)) img.src = picture(img.dataset.view);
    };
    const show = (view) => {
        model.dataset.view = view;
        for (const el of all('.pane [data-view]')) el.classList.toggle('shown', el.dataset.view === view);
    };
    const press = (view) => { for (const button of all('.views button')) button.setAttribute('aria-pressed', button.dataset.view === view); };

    function draw() {
        const i = Math.round(frame), w = sheet.width / ACROSS;
        paint.clearRect(0, 0, canvas.width, canvas.height);
        paint.drawImage(sheet, i % ACROSS * w, Math.floor(i / ACROSS) * w, w, w, 0, 0, canvas.width, canvas.height);
    }

    // Isometric and apart are the two ends of the same movement, so play it between them.
    function look(view) {
        const was = model.dataset.view;
        if (was === view) return;
        const id = ++run, end = view === 'apart' ? FRAMES - 1 : 0;
        model.classList.remove('filling');
        light();
        press(view);
        load(view);
        const plays = view === 'apart' || (view === 'iso' && (was === 'apart' || was === 'moving'));
        if (still.matches || !sheet.complete || !sheet.width || !plays) { frame = end; show(view); return; }
        if (was !== 'moving') frame = FRAMES - 1 - end;
        draw();
        show('moving');
        let last = 0;
        const step = (now) => {
            if (id !== run) return;
            const by = last ? Math.min(60, now - last) / 1000 / SECONDS * (FRAMES - 1) : 0;
            last = now;
            frame = end ? Math.min(end, frame + by) : Math.max(0, frame - by);
            draw();
            if (frame === end) show(view); else requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
    }
    model.querySelector('.views').addEventListener('click', (e) => { const button = e.target.closest('button'); if (button) look(button.dataset.view); });

    // ── Open and close ──
    // It opens on the side view the sketch shows, and the sketch fills in to become the real thing.
    opener.addEventListener('click', () => {
        if (!model.querySelector('.ghost')) {
            const ghost = opener.querySelector('.sketch').cloneNode(true);
            ghost.setAttribute('class', 'ghost');
            ghost.setAttribute('viewBox', '0 0 900 1640');
            model.querySelector('.solid').append(ghost);
            outline().catch(() => { /* The pictures and the list still work. */ });
            sheet.src = picture('sheet');
            setTimeout(load, 400);
        }
        load('side');
        run++;
        frame = 0;
        press('side');
        show('side');
        for (const group of all('details')) group.open = false;
        model.classList.add('filling');
        model.showModal();
    });
    model.querySelector('.close').addEventListener('click', () => model.close());
    model.addEventListener('click', (e) => { if (e.target === model) model.close(); });
    model.addEventListener('close', () => { run++; light(); });
}
