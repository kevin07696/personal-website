// The frame around every page: toolbar, hints, pointer position, colors.
const root = document.documentElement;
const hint = document.querySelector('.hint');
const position = document.querySelector('.position');
const sheet = document.querySelector('main');
const menu = document.querySelector('.menu');
const canHover = matchMedia('(hover: hover)').matches;

const keep = (store, key, value) => { try { store.setItem(key, value); } catch (e) { /* Private windows may refuse. */ } };

// Point at anything, or tab to it, and the bottom bar says what it does.
const show = (target) => {
    const el = target?.closest?.('[data-hint], a');
    hint.textContent = !el ? '' : el.dataset.hint ?? describe(el);
};
// Links written in Markdown don't carry a hint, so say where they go.
const describe = (link) => {
    if (link.hash && link.pathname === location.pathname) return 'Reference: jump to the source';
    return link.host === location.host ? 'Open the page' : 'Link: open ' + (link.host || link.pathname);
};
if (canHover) {
    document.addEventListener('pointerover', (e) => show(e.target));
    document.addEventListener('pointerleave', () => show(null));
    document.addEventListener('pointermove', (e) => {
        const box = sheet.getBoundingClientRect(), x = Math.round(e.clientX - box.left), y = Math.round(box.bottom - e.clientY);
        position.textContent = x < 0 || y < 0 ? '' : `X ${x}  Y ${y}`;
    });
}
document.addEventListener('focusin', (e) => { if (e.target.matches(':focus-visible')) show(e.target); });
document.addEventListener('focusout', () => show(null));
// On touch screens, sketch.js says which drawing is in view.
document.addEventListener('hint', (e) => { hint.textContent = e.detail; });

// Point at a page in the side list and its entry on this page lights up, and the
// other way round. sketch.js also builds the sketch of a card that lights up.
for (const row of document.querySelectorAll('.side a:not([aria-current])')) {
    const entry = [...sheet.querySelectorAll('.card, .entry')].find((a) => a.href === row.href);
    if (!entry || !canHover) continue;
    for (const [from, to] of [[row, entry], [entry, row]]) {
        const light = (on) => () => { to.classList.toggle('lit', on); to.dispatchEvent(new CustomEvent('lit', { detail: on })); };
        from.addEventListener('pointerenter', light(true));
        from.addEventListener('pointerleave', light(false));
        from.addEventListener('focus', light(true));
        from.addEventListener('blur', light(false));
    }
}

// The phone menu closes on Escape, a tap outside it, or a tap on a link.
const open = (on) => menu.setAttribute('aria-expanded', on);
menu.addEventListener('click', () => open(menu.getAttribute('aria-expanded') !== 'true'));
document.addEventListener('click', (e) => { if (!e.target.closest('.tools') || e.target.closest('.links a')) open(false); });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') open(false); });

// Light and dark follow the device until someone picks one.
document.querySelector('.theme').addEventListener('click', () => {
    const now = root.dataset.theme ?? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
    root.dataset.theme = now === 'dark' ? 'light' : 'dark';
    keep(localStorage, 'theme', root.dataset.theme);
});

// The server sets the real season. Picking another one lasts for the visit.
const SEASONS = ['spring', 'summer', 'fall', 'winter'];
const name = document.querySelector('.season-name');
const label = () => { name.textContent = root.dataset.season.replace(/^./, (c) => c.toUpperCase()); };
label();
document.querySelector('.season').addEventListener('click', () => {
    root.dataset.season = SEASONS[(SEASONS.indexOf(root.dataset.season) + 1) % SEASONS.length];
    keep(sessionStorage, 'season', root.dataset.season);
    label();
});

// Nothing to hover with: tap the name box to turn the photo into a drawing.
const intro = document.querySelector('.intro');
if (intro && !canHover) intro.addEventListener('click', (e) => { if (!e.target.closest('a')) intro.classList.toggle('drawn'); });
