// The big view for photos and videos, and the moving strip on the About page.
//
// Any button with data-full opens its picture. data-video marks a video,
// data-tall an upright one, and data-copy the strip's second set of photos.

const buttons = [...document.querySelectorAll('[data-full]:not([data-copy])')];
const viewer = document.createElement('dialog');
viewer.className = 'viewer';
viewer.innerHTML = '<img alt="" hidden><video controls muted playsinline hidden></video>'
    + '<div><button type="button" data-step="-1">Back</button><span aria-live="polite"></span><button type="button" data-step="1" autofocus>Next</button><button type="button">Close</button></div>';
const [image, video, bar] = viewer.children;
let at = 0;

function open(index) {
    at = (index + buttons.length) % buttons.length;
    const { full, caption, video: isVideo, tall } = buttons[at].dataset;
    video.pause();
    image.hidden = isVideo !== undefined;
    video.hidden = !image.hidden;
    viewer.classList.toggle('tall', tall !== undefined);
    viewer.setAttribute('aria-label', caption);
    bar.querySelector('span').textContent = caption;
    if (image.hidden) {
        video.src = full;
        video.setAttribute('aria-label', caption);
        video.play().catch(() => { /* The controls still work. */ });
    } else {
        image.src = full;
        image.alt = caption;
    }
    if (!viewer.open) {
        viewer.showModal();
        document.dispatchEvent(new CustomEvent('opened', { detail: viewer }));
    }
}

if (buttons.length) {
    document.body.append(viewer);
    document.addEventListener('click', (e) => {
        const button = e.target.closest('[data-full]');
        if (button) open(buttons.findIndex((b) => b.dataset.full === button.dataset.full));
    });
    // Close on a click outside, but not when a press only ends there.
    let outside = false;
    viewer.addEventListener('pointerdown', (e) => { outside = e.target === viewer; });
    viewer.addEventListener('click', (e) => {
        const button = e.target.closest('button');
        if (button?.dataset.step) open(at + Number(button.dataset.step));
        else if (button || (outside && e.target === viewer)) viewer.close();
    });
    viewer.addEventListener('keydown', (e) => {
        const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
        if (step && e.target !== video) open(at + step);
    });
    viewer.addEventListener('close', () => video.pause());
}

const hold = document.querySelector('.hold');
hold?.addEventListener('click', () => {
    const held = hold.closest('.strip').classList.toggle('held');
    hold.setAttribute('aria-pressed', held);
});
// Tabbing through the photos scrolls the window; put it back when focus leaves.
document.querySelector('.window')?.addEventListener('focusout', (e) => { e.currentTarget.scrollLeft = 0; });
