// Shared by the tests: every page on the site, and a page that fails on any error.
import { test as base, expect } from '@playwright/test';

export { expect };

export const test = base.extend({
    // Videos aren't in the repo, so hand out an empty answer for them.
    page: async ({ page }, use) => {
        const problems = [];
        page.on('pageerror', (error) => problems.push(error.message));
        page.on('response', (response) => { if (response.status() >= 400 && response.request().resourceType() !== 'document') problems.push(`${response.status()} ${response.url()}`); });
        await page.route(/\.mp4$/, (route) => route.fulfill({ status: 200, contentType: 'video/mp4', body: '' }));
        await use(page);
        expect(problems).toEqual([]);
    },
});

export async function everyPage(request) {
    const sitemap = await (await request.get('/sitemap.xml')).text();
    return [...sitemap.matchAll(/<loc>https:\/\/[^/]+(.*?)<\/loc>/g)].map(([, path]) => path);
}
