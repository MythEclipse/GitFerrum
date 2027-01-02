import { defineConfig } from '@playwright/test';

export default defineConfig({
    testDir: '.',
    testMatch: '*.spec.ts',
    fullyParallel: true,
    use: {
        baseURL: 'http://127.0.0.1:5178',
        browserName: 'chromium',
        launchOptions: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH
            ? { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH }
            : {},
    },
    webServer: {
        command: 'npm run dev:vite -- --host 127.0.0.1 --port 5178 --strictPort',
        url: 'http://127.0.0.1:5178/tests/frontend/index.html',
        reuseExistingServer: !process.env.CI,
        cwd: '../..',
    },
});
