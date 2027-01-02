// The windows that open over a page: photos and videos, and the next duck.
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from './site.js';

test('photos and videos open in a big view', async ({ page }) => {
    await page.goto('/projects/microduck');
    const first = page.locator('.picture[data-full]').first(), viewer = page.locator('.viewer');
    await first.click();
    const caption = viewer.locator('span');
    await expect(caption).toHaveText(await first.getAttribute('data-caption'));
    const before = await caption.textContent();
    await page.keyboard.press('ArrowRight');
    await expect(caption).not.toHaveText(before);
    await page.keyboard.press('Escape');
    await expect(viewer).toBeHidden();
    await expect(first).toBeFocused();
});

test('the big view shows one picture or video at a time', async ({ page }) => {
    await page.goto('/projects/microduck');
    const buttons = page.locator('.picture[data-full]'), viewer = page.locator('.viewer');
    await buttons.first().click();
    for (let i = 0; i < await buttons.count(); i++) {
        const isVideo = await buttons.nth(i).getAttribute('data-video') !== null;
        await expect(viewer.locator('span')).toHaveText(await buttons.nth(i).getAttribute('data-caption'));
        await expect(viewer.locator('video')).toBeVisible({ visible: isVideo });
        await expect(viewer.locator('img')).toBeVisible({ visible: !isVideo });
        await page.keyboard.press('ArrowRight');
    }
});

test('the moving ducks move', async ({ page }) => {
    await page.goto('/projects/microduck');
    for (const kind of ['look', 'walk']) {
        const duck = page.locator(`[data-duck="${kind}"]`), before = await duck.locator('svg').innerHTML();
        expect(before).toContain('<path');
        await duck.hover();
        await expect.poll(() => duck.locator('svg').innerHTML()).not.toBe(before);
    }
});

test('offers the print files', async ({ page }) => {
    await page.goto('/projects/microduck');
    const links = page.locator('.prints a');
    await expect(links).toHaveCount(12);
    await expect(page.locator('.prints')).toContainText('3.0 MB');
    const [download] = await Promise.all([page.waitForEvent('download'), page.locator('.prints td:last-child').nth(1).click({ force: true })]);
    expect(download.suggestedFilename()).toBe('1a_cream_PLA_head_top.3mf');
});
test('Back closes an open window before it leaves the page', async ({ page }) => {
    await page.goto('/about');
    await page.goto('/projects/microduck');
    for (const [opener, dialog] of [['.picture[data-full]', '.viewer'], ['.open-model', '.model']]) {
        await page.locator(opener).first().click();
        await expect(page.locator(dialog)).toBeVisible();
        await page.goBack();
        await expect(page.locator(dialog)).toBeHidden();
        await expect(page).toHaveURL(/microduck/);
        // Closing it any other way leaves nothing extra for Back to undo.
        await page.locator(opener).first().click();
        await page.keyboard.press('Escape');
        await expect(page.locator(dialog)).toBeHidden();
        await page.waitForFunction(() => history.state === null);
    }
    await page.goBack();
    await expect(page).toHaveURL(/about/);
});
test('a photo stays open when a press ends outside it, and closes on a click outside', async ({ page }) => {
    await page.goto('/projects/soft-gripper');
    await page.locator('[data-full]').first().click();
    const viewer = page.locator('.viewer'), next = await viewer.getByRole('button', { name: 'Next' }).boundingBox();
    await page.mouse.move(next.x + 10, next.y + 10);
    await page.mouse.down();
    await page.mouse.move(10, 400);
    await page.mouse.up();
    await expect(viewer).toBeVisible();
    await page.mouse.click(10, 400);
    await expect(viewer).toBeHidden();
});
test('print files only take clicks on their own row, even where rows cannot hold them', async ({ page }) => {
    await page.goto('/projects/microduck');
    // Some browsers ignore this on table rows.
    await page.addStyleTag({ content: '.prints tr { position: static !important; }' });
    const wrong = await page.locator('.prints tbody tr').evaluateAll((rows) => rows.filter((row) => {
        row.scrollIntoView({ block: 'center' });
        const box = row.getBoundingClientRect();
        return ![.03, .5, .97].every((at) => document.elementFromPoint(box.left + box.width * at, box.top + box.height / 2).closest('a') === row.querySelector('a'));
    }).length);
    expect(wrong).toBe(0);
    await page.locator('.open-model').click();
    await expect(page.locator('.model')).toBeVisible();
});
test.describe('the next duck', () => {
    test.beforeEach(async ({ page }) => {
        await page.goto('/projects/microduck');
        await page.locator('.open-model').click();
        await expect(page.locator('.outline')).toHaveCount(13);
    });

    test('shows every view', async ({ page }) => {
        const model = page.locator('.model');
        for (const [view, shown] of [['cut', 'cut10'], ['apart', 'apart10'], ['solid', 'solid10'], ['wire', 'wire']]) {
            await model.locator(`.views [data-view="${view}"]`).click();
            await expect(model).toHaveAttribute('data-view', shown);
            await expect(model.locator(`img[data-view="${shown}"]`)).toBeVisible();
            await expect(model.locator('.views [aria-pressed="true"]')).toHaveCount(1);
        }
        await expect(model.getByRole('button', { name: 'Turn right' })).toBeDisabled();
        const { violations } = await new AxeBuilder({ page }).include('.model').analyze();
        expect(violations).toEqual([]);
    });

    test('turns in every view, and keeps its angle', async ({ page }) => {
        const model = page.locator('.model');
        await page.keyboard.press('ArrowLeft');
        await expect(model).toHaveAttribute('data-view', 'solid11');
        for (const view of ['cut', 'apart', 'solid']) {
            await model.locator(`.views [data-view="${view}"]`).click();
            await expect(model).toHaveAttribute('data-view', `${view}11`);
            // All the way around, and back where it was.
            for (let i = 0; i < 12; i++) {
                await page.keyboard.press('ArrowLeft');
                await expect(model).toHaveAttribute('data-view', `${view}${i}`);
                await expect(model.locator(`img[data-view="${view}${i}"]`)).toBeVisible();
            }
        }
        await model.getByRole('button', { name: 'Turn right' }).click();
        await expect(model).toHaveAttribute('data-view', 'solid10');
        await model.getByRole('button', { name: 'Reset' }).click();
        await expect(model).toHaveAttribute('data-view', 'solid0');
    });

    test('stops taking apart when something else is pressed', async ({ page }) => {
        const model = page.locator('.model');
        await model.getByRole('button', { name: 'Reset' }).click();
        await model.locator('.views [data-view="apart"]').click();
        await expect(model).toHaveAttribute('data-view', 'moving');
        await model.locator('.views [data-view="solid"]').click();
        await expect(model).toHaveAttribute('data-view', 'solid0');
        await model.locator('.views [data-view="apart"]').click();
        await expect(model).toHaveAttribute('data-view', 'moving');
        await model.locator('.views [data-view="cut"]').click();
        await expect(model).toHaveAttribute('data-view', 'cut0');
    });

    test('zooms, drags and resets', async ({ page }) => {
        const model = page.locator('.model'), stage = model.locator('.stage');
        const width = () => model.locator('.solid').evaluate((el) => el.offsetWidth), before = await width();
        await model.getByRole('button', { name: 'Zoom in' }).click();
        expect(await width()).toBeGreaterThan(before * 1.4);
        // Scrolling zooms in on the spot under the pointer.
        const box = await stage.boundingBox(), x = box.x + box.width / 2 + 30, y = box.y + box.height * .7;
        const spot = () => model.locator('.solid').evaluate((el, [x, y]) => { const b = el.getBoundingClientRect(); return [(x - b.left) / b.width, (y - b.top) / b.height]; }, [x, y]);
        const was = await spot();
        await page.mouse.move(x, y);
        await page.mouse.wheel(0, -100);
        await page.mouse.wheel(0, -100);
        await page.mouse.wheel(0, -100);
        await expect.poll(width).toBeGreaterThan(before * 2.5);
        const is = await spot();
        expect(Math.abs(is[0] - was[0]) + Math.abs(is[1] - was[1])).toBeLessThan(.02);
        // Dragging moves it, and doesn't count as clicking a part.
        const top = () => stage.evaluate((el) => el.scrollTop), from = await top();
        await page.mouse.down();
        await page.mouse.move(x, y + 60, { steps: 4 });
        await page.mouse.up();
        expect(Math.abs(from - await top() - 60)).toBeLessThan(2);
        await expect(model.locator('details[open]')).toHaveCount(0);
        await page.keyboard.press('0');
        expect(await width()).toBe(before);
    });

    test('works from a trackpad, and from the keys after a click on the picture', async ({ page }) => {
        const model = page.locator('.model'), stage = model.locator('.stage');
        const width = () => model.locator('.solid').evaluate((el) => el.offsetWidth), before = await width();
        const box = await stage.boundingBox();
        await page.mouse.click(box.x + 20, box.y + 20);
        await page.keyboard.press('ArrowLeft');
        await expect(model).toHaveAttribute('data-view', 'solid11');
        // A sideways swipe turns it, without zooming.
        await page.mouse.wheel(70, 0);
        await expect(model).toHaveAttribute('data-view', 'solid0');
        expect(await width()).toBe(before);
        // A pinch zooms, even over the parts list.
        await model.locator('.parts').dispatchEvent('wheel', { deltaY: -40, ctrlKey: true, bubbles: true, cancelable: true });
        expect(await width()).toBeGreaterThan(before * 1.4);
    });

    test('gets a sharper picture once you zoom in, and only then', async ({ page }) => {
        const model = page.locator('.model'), large = [];
        page.on('request', (request) => { if (request.url().includes('-large')) large.push(request.url().match(/([a-z0-9]+)-large/)[1]); });
        await page.keyboard.press('ArrowLeft');
        await page.waitForTimeout(400);
        expect(large).toEqual([]);
        for (let i = 0; i < 3; i++) await page.keyboard.press('+');
        const sharp = model.locator('img.shown[src*="-large"]');
        await expect(sharp).toHaveAttribute('data-view', 'solid11');
        expect(await sharp.evaluate((img) => img.naturalHeight)).toBe(4920);
        // Each angle gets its own, and the parts still answer on top of it.
        await page.keyboard.press('ArrowLeft');
        await expect(sharp).toHaveAttribute('data-view', 'solid0');
        await expect(model.locator('img[src*="-large"]')).toHaveCount(1);
        const box = await model.locator('.stage').boundingBox();
        expect(await page.evaluate(([x, y]) => Boolean(document.elementFromPoint(x, y).closest('.outline')), [box.x + box.width / 2, box.y + box.height / 2])).toBe(true);
        expect(large).toEqual(['solid11', 'solid0']);
    });

    test('names the part you point at, and finds it in the list', async ({ page }) => {
        // Look for a spot where a part isn't covered by another one.
        const spot = await page.waitForFunction(() => {
            for (const zone of document.querySelectorAll('.outline.shown .zone')) {
                const box = zone.getBoundingClientRect(), x = box.left + box.width / 2, y = box.top + box.height / 2;
                if (document.elementFromPoint(x, y) === zone && Number(zone.dataset.part) > 1 && Number(zone.dataset.part) < 22) return { x, y, part: zone.dataset.part };
            }
        });
        const { x, y, part } = await spot.jsonValue();
        const row = page.locator(`.model li[data-part="${part}"]`);
        await expect(row).toBeHidden();
        await page.mouse.move(x, y);
        await expect(page.locator('.solid .part-name')).toContainText(part);
        await page.mouse.click(x, y);
        await expect(row).toBeVisible();
        await expect(row).toHaveClass(/\blit\b/);
    });

    test('keeps a part lit after you click its number, and a row lights its part', async ({ page }) => {
        const model = page.locator('.model');
        await model.getByRole('button', { name: 'Apart' }).click();
        await expect(model).toHaveAttribute('data-view', 'apart10', { timeout: 10_000 });
        const number = model.locator('.outline.shown g[data-part="23"] text'), row = model.locator('li[data-part="23"]');
        await number.click();
        await expect(row).toBeInViewport();
        await model.locator('h2').hover();
        await expect(row).toHaveClass(/\blit\b/);
        await expect(model.locator('.outline.shown g[data-part="23"]')).toHaveClass(/\blit\b/);
        // Another row takes over, and a click on empty paper clears it.
        await page.keyboard.press('0');
        await model.locator('li[data-part="1"]').click();
        await page.keyboard.press('0');
        await model.locator('h2').hover();
        await expect(row).not.toHaveClass(/\blit\b/);
        await expect(model.locator('.outline.shown .zone[data-part="1"]').first()).toHaveClass(/\blit\b/);
        const box = await model.locator('.stage').boundingBox();
        await page.mouse.click(box.x + 20, box.y + 20);
        await expect(model.locator('.lit')).toHaveCount(0);
    });

    test('zooms in on the part you click, and back out when you click it again', async ({ page }) => {
        const model = page.locator('.model'), stage = model.locator('.stage');
        const width = () => model.locator('.solid').evaluate((el) => el.offsetWidth), before = await width();
        await page.keyboard.press('0');
        await model.getByRole('button', { name: 'Apart' }).click();
        await expect(model).toHaveAttribute('data-view', 'apart0', { timeout: 10_000 });
        // A screw is only a few pixels wide, so a near miss still counts.
        const screw = await page.waitForFunction(() => {
            const zone = document.querySelector('.outline.shown .zone[data-part="23"]');
            if (!zone) return false;
            const on = zone.ownerSVGElement.getBoundingClientRect();
            for (const outline of zone.getAttribute('d').split('z').filter(Boolean)) {
                const n = outline.match(/-?\d+/g).map(Number), xs = [n[0]], ys = [n[1]];
                for (let i = 2; i < n.length; i += 2) { xs.push(xs.at(-1) + n[i]); ys.push(ys.at(-1) + n[i + 1]); }
                const middle = (all) => (Math.min(...all) + Math.max(...all)) / 2;
                const x = on.left + middle(xs) / 1640 * on.width + 3, y = on.top + middle(ys) / 1640 * on.height - 3;
                // One near an edge can't move to the middle.
                const inside = Math.abs(x - on.left - on.width / 2) < on.width * .3 && Math.abs(y - on.top - on.height / 2) < on.height * .3;
                if (inside && document.elementFromPoint(x, y).dataset.part === '23') return { x, y };
            }
        });
        const { x, y } = await screw.jsonValue();
        await page.mouse.click(x, y);
        await expect(model.locator('li[data-part="23"]')).toHaveClass(/\blit\b/);
        await expect.poll(width).toBeGreaterThan(before * 4);
        await page.waitForTimeout(600);
        // It's in the middle now.
        const box = await stage.boundingBox(), middle = [box.x + box.width / 2, box.y + box.height / 2];
        expect(await page.evaluate(([x, y]) => document.elementFromPoint(x, y).dataset.part, middle)).toBe('23');
        // Too small for a border, it only gets a color. A servo is big enough for both.
        const border = (part) => model.locator(`.outline.shown .zone.lit[data-part="${part}"]`).evaluate((el) => getComputedStyle(el).stroke);
        expect(await border(23)).toBe('none');
        await page.mouse.click(...middle);
        await expect.poll(width).toBe(before);
        await model.locator('li[data-part="1"]').click();
        await expect.poll(width).toBeGreaterThan(before);
        await expect.poll(() => border(1)).not.toBe('none');
    });

    for (const [name, width, height] of [['a phone', 390, 844], ['a small phone', 320, 568], ['a phone on its side', 844, 390]]) {
        test(`keeps the picture in view on ${name} while the list scrolls`, async ({ page }) => {
            await page.setViewportSize({ width, height });
            const model = page.locator('.model'), stage = model.locator('.stage'), list = model.locator('.parts');
            await model.locator('summary').last().click();
            const before = await stage.boundingBox(), row = model.locator('li[data-part]').last();
            await list.hover();
            await page.mouse.wheel(0, 2000);
            await expect(row).toBeInViewport({ ratio: 0.98 });
            expect(await stage.boundingBox()).toEqual(before);
            await expect(stage).toBeInViewport({ ratio: 0.98 });
            expect(await list.evaluate((el) => el.clientHeight)).toBeGreaterThan(130);
            // The window itself has nothing to scroll, so the picture can't leave.
            expect(await model.evaluate((el) => el.scrollHeight - el.clientHeight)).toBeLessThanOrEqual(1);
            await expect(model.getByRole('button', { name: 'Reset' })).toBeInViewport({ ratio: 0.98 });
        });
    }

    test('stays open when a press ends somewhere else, and closes on a click outside', async ({ page }) => {
        const model = page.locator('.model'), zoom = await model.getByRole('button', { name: 'Zoom in' }).boundingBox();
        await page.mouse.move(zoom.x + 10, zoom.y + 10);
        await page.mouse.down();
        await page.mouse.move(600, 300);
        await page.mouse.up();
        await expect(model).toBeVisible();
        await page.mouse.click(5, 400);
        await expect(model).toBeHidden();
    });

    test('keeps the page still, and gives the focus back', async ({ page }) => {
        const before = await page.evaluate(() => scrollY);
        await page.mouse.move(500, 500);
        await page.mouse.wheel(0, 600);
        await page.waitForTimeout(300);
        expect(await page.evaluate(() => scrollY)).toBe(before);
        await page.keyboard.press('Escape');
        await expect(page.locator('.model')).toBeHidden();
        await expect(page.locator('.open-model')).toBeFocused();
    });
});
