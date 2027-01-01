import { expect, test } from './site.js';

test('the homepage fits the window on a computer', async ({ page }) => {
    for (const [width, height] of [[1280, 680], [1366, 650], [1440, 780], [1512, 860], [1920, 950], [1920, 1080]]) {
        await page.setViewportSize({ width, height });
        await page.goto('/');
        const over = () => page.evaluate(() => document.documentElement.scrollHeight - innerHeight);
        expect(await over(), `${width} by ${height}`).toBeLessThanOrEqual(0);
        // There is room for a third paper too.
        await page.evaluate(() => { const row = document.querySelector('.entry'); if (document.querySelectorAll('.entry').length < 3) row.after(row.cloneNode(true)); });
        expect(await over(), `${width} by ${height} with three papers`).toBeLessThanOrEqual(0);
    }
});

test('the side list and the page light each other up', async ({ page }) => {
    await page.goto('/');
    const row = page.locator('.side a[href="/projects/microduck"]'), card = page.locator('.card[href="/projects/microduck"]');
    const flat = await card.locator('.sketch').innerHTML();
    await row.hover();
    await expect(card).toHaveClass(/\bon\b/);
    await expect.poll(() => card.locator('.sketch').innerHTML()).not.toBe(flat);

    await page.locator('main .entry').first().hover();
    await expect(card).not.toHaveClass(/\bon\b/);
    await expect(page.locator('.side .lit')).toHaveCount(1);
});

test('the bottom bar says what things do', async ({ page }) => {
    await page.goto('/');
    await page.locator('.links a', { hasText: 'Papers' }).hover();
    await expect(page.locator('.hint')).toHaveText('Papers: research I have written');
});

test('a picked theme stays on the next page', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light' });
    await page.goto('/');
    const root = page.locator('html');
    await page.locator('.theme').click();
    await page.goto('/papers');
    await expect(root).toHaveAttribute('data-theme', 'dark');
});

test('the season is always the real one', async ({ page, request }) => {
    const season = (await (await request.get('/')).text()).match(/data-season="(\w+)"/)[1];
    await page.goto('/');
    // An earlier version of the site remembered a season picked by hand.
    await page.evaluate(() => sessionStorage.setItem('season', document.documentElement.dataset.season === 'summer' ? 'winter' : 'summer'));
    await page.goto('/papers');
    await expect(page.locator('html')).toHaveAttribute('data-season', season);
});

test('About opens with the same header as the homepage', async ({ page }) => {
    await page.goto('/');
    const home = await page.locator('.intro').innerText();
    await page.goto('/about');
    expect(await page.locator('.intro').innerText()).toBe(home);
    await expect(page.locator('.intro nav a')).toHaveCount(3);
    const top = async (query) => (await page.locator(query).boundingBox()).y;
    expect(await top('.bio')).toBeLessThan(await top('.strip'));
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await top('.strip')).toBeLessThan(await top('.bio'));
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });

    test('the menu opens and closes', async ({ page }) => {
        await page.goto('/');
        const about = page.locator('.links a', { hasText: 'About' });
        await expect(about).toBeHidden();
        await page.locator('.menu').tap();
        await expect(about).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(about).toBeHidden();
    });

    test.describe('without JavaScript', () => {
        test.use({ javaScriptEnabled: false });
        test('the menu is already open', async ({ page }) => {
            await page.goto('/');
            await expect(page.locator('.links a', { hasText: 'About' })).toBeVisible();
        });
    });
});
