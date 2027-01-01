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

test.describe('the next duck', () => {
    test.beforeEach(async ({ page }) => {
        await page.goto('/projects/microduck');
        await page.locator('.open-model').click();
        await expect(page.locator('.outline')).toHaveCount(7);
    });

    test('shows every view', async ({ page }) => {
        const model = page.locator('.model');
        for (const view of ['iso', 'front', 'side', 'back', 'cut', 'apart', 'wire']) {
            await model.locator(`.views [data-view="${view}"]`).click();
            await expect(model).toHaveAttribute('data-view', view);
            await expect(model.locator(`img[data-view="${view}"]`)).toBeVisible();
            await expect(model.locator('.views [aria-pressed="true"]')).toHaveCount(1);
        }
        const { violations } = await new AxeBuilder({ page }).include('.model').analyze();
        expect(violations).toEqual([]);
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
