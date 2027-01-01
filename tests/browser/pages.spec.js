// Every page, in every season, light and dark, on a computer and a phone.
import AxeBuilder from '@axe-core/playwright';
import { everyPage, expect, test } from './site.js';

const SEASONS = ['spring', 'summer', 'fall', 'winter'];

for (const colorScheme of ['light', 'dark']) {
    for (const [device, viewport] of [['computer', { width: 1440, height: 900 }], ['phone', { width: 360, height: 760 }]]) {
        test.describe(`${device}, ${colorScheme}`, () => {
            test.use({ colorScheme, viewport, reducedMotion: 'reduce' });

            test('every page fits and is accessible', async ({ page, request }) => {
                test.setTimeout(300_000);
                for (const path of [...await everyPage(request), '/no-such-page']) {
                    await page.goto(path);
                    await page.addStyleTag({ content: '*, ::before, ::after { transition: none !important; }' });
                    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), `${path} scrolls sideways`).toBeLessThanOrEqual(0);

                    // Only the colors change between seasons, so check everything once and contrast for each.
                    for (const season of SEASONS) {
                        await page.evaluate((name) => { document.documentElement.dataset.season = name; }, season);
                        const axe = new AxeBuilder({ page });
                        if (season !== SEASONS[0]) axe.withRules(['color-contrast']);
                        const { violations } = await axe.analyze();
                        expect(violations.flatMap(({ id, nodes }) => nodes.map((node) => `${id}: ${node.html}`)), `${path} in ${season}`).toEqual([]);
                    }
                }
            });
        });
    }
}
