#!/usr/bin/env node
// Draws the pictures people see when someone shares a page, one for each season.
//
//   cd tests/browser && npm ci && cd ../..   once
//   node scripts/previews.mjs                draws them all
//
// Every project or paper sketch in content/sketches/ gets one, in the colors of site.css.
// `home` is my cartoon portrait, for every page without a picture of its own.
// They go in static/images/previews/<season>/<name>.png, 1200 by 630.
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, readdirSync } from 'node:fs';

const at = (path) => new URL(`../${path}`, import.meta.url);
const read = (path) => readFileSync(at(path), 'utf8');
const { chromium } = createRequire(at('tests/browser/package.json'))('@playwright/test');

const SEASONS = ['spring', 'summer', 'fall', 'winter'];
// Sketches that belong to an update, not to a page.
const SKIP = ['next-duck'];

const sketches = readdirSync(at('content/sketches')).map((file) => file.replace('.svg', '')).filter((name) => !SKIP.includes(name));
const pictures = { home: `<div class="drawing">${read('templates/_portrait.svg')}</div>` };
for (const name of sketches) pictures[name] = read(`content/sketches/${name}.svg`);

const font = readFileSync(at('static/fonts/hanken-grotesk.woff2')).toString('base64');
const css = read('static/site.css').replace('/static/fonts/hanken-grotesk.woff2', `data:font/woff2;base64,${font}`);
const layout = `
    body { display: grid; place-items: center; width: 1200px; height: 630px; min-height: 0; overflow: hidden; background: linear-gradient(var(--grid) 2px, transparent 2px), linear-gradient(90deg, var(--grid) 2px, transparent 2px), var(--page); background-size: 48px 48px; background-position: -1px 2px; }
    .sketch { width: auto; }
    .drawing { position: static; align-self: end; width: 648px; height: 648px; margin-bottom: -22px; overflow: visible; background: none; opacity: 1; }
    .drawing::after { content: none; }`;

const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, colorScheme: 'light' });
for (const season of SEASONS) {
    mkdirSync(at(`static/images/previews/${season}`), { recursive: true });
    for (const [name, picture] of Object.entries(pictures)) {
        await page.setContent(`<!DOCTYPE html><html data-season="${season}"><style>${css}${layout}</style><body>${picture}</body></html>`);
        // Crop a sketch to what's drawn, and make it as big as fits.
        await page.evaluate(async () => {
            await document.fonts.ready;
            const svg = document.querySelector('.sketch');
            if (!svg) return;
            const box = svg.getBBox(), width = box.width + 6, height = box.height + 6;
            const scale = Math.min(900 / width, 440 / height);
            svg.setAttribute('viewBox', `${box.x - 3} ${box.y - 3} ${width} ${height}`);
            Object.assign(svg.style, { width: `${width * scale}px`, height: `${height * scale}px` });
        });
        await page.screenshot({ path: at(`static/images/previews/${season}/${name}.png`).pathname });
    }
}
await browser.close();
