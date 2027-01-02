// The frame around every page: toolbar, hints, pointer position, colors.
const root = document.documentElement;
const hint = document.querySelector('.hint');
const position = document.querySelector('.position');
const sheet = document.querySelector('main');
const menu = document.querySelector('.menu');
const canHover = matchMedia('(hover: hover)').matches;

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

// Current events, on the homepage. On smaller screens the bottom bar opens them,
// and Escape or a click anywhere else closes them.
const events = document.querySelector('.events');
if (events) {
    const latest = document.querySelector('.latest');
    const slide = (on) => { events.classList.toggle('open', on); latest.setAttribute('aria-expanded', on); };
    latest.addEventListener('click', () => slide(!events.classList.contains('open')));
    document.addEventListener('click', (e) => { if (!e.target.closest('.events, .latest')) slide(false); });
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape') slide(false); });
    // Events that don't fit are out of sight, so the keyboard and screen readers skip them.
    const fit = events.querySelector('.fit');
    const resized = new ResizeObserver(() => { for (const event of fit.children) event.inert = event.offsetLeft > fit.firstElementChild.offsetLeft; });
    for (const box of [fit, ...fit.children]) resized.observe(box);
}

// The Back button closes an open window instead of leaving the page. Whatever opens
// one sends 'opened' with it.
let shown = null;
document.addEventListener('opened', (e) => { shown = e.detail; history.pushState({ open: true }, ''); });
addEventListener('popstate', () => { const was = shown; shown = null; was?.close(); });
// Closed some other way, so Back's extra step goes too. 'close' doesn't bubble.
document.addEventListener('close', (e) => { if (e.target === shown) { shown = null; history.back(); } }, true);

// Light and dark follow the device until someone picks one.
document.querySelector('.theme').addEventListener('click', () => {
    const now = root.dataset.theme ?? (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
    root.dataset.theme = now === 'dark' ? 'light' : 'dark';
    try { localStorage.setItem('theme', root.dataset.theme); } catch (e) { /* Private windows may refuse. */ }
});

// Nothing to hover with: tap the name box to turn the photo into a drawing.
const intro = document.querySelector('.intro');
if (intro && !canHover) intro.addEventListener('click', (e) => { if (!e.target.closest('a')) intro.classList.toggle('drawn'); });
