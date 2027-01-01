// Opens the real site in a browser and uses it. Run with `npm test` in this folder.
import { defineConfig } from '@playwright/test';

const PORT = 3999;

export default defineConfig({
    testDir: '.',
    fullyParallel: true,
    forbidOnly: !!process.env.CI,
    use: {
        baseURL: `http://localhost:${PORT}`,
        viewport: { width: 1440, height: 900 },
        launchOptions: { executablePath: process.env.CHROMIUM || undefined },
    },
    webServer: {
        command: `cargo run --locked -- -p ${PORT}`,
        cwd: '../..',
        url: `http://localhost:${PORT}`,
        timeout: 600_000,
    },
});
