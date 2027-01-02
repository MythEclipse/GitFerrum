import { expect, test } from '@playwright/test';

const components = ['Dashboard', 'Issues', 'ActionRun', 'Welcome', 'Profile', 'Tokens', 'Create', 'Login'];

test.beforeEach(async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' });
    for (const file of ['logo-mark.png', 'hero-forge.png']) {
        await page.route('**/' + file, (route) =>
            route.fulfill({ path: new URL('../../public/' + file, import.meta.url).pathname }),
        );
    }
});

for (const width of [360, 390, 768, 1440, 1920]) {
    test(`pages use the available width without overflow at ${width}px`, async ({ page }) => {
        await page.setViewportSize({ width, height: 1000 });
        const errors: string[] = [];
        page.on('pageerror', (error) => errors.push(error.message));

        for (const component of components) {
            await page.goto(`/tests/frontend/index.html?component=${component}`);
            await expect(page.locator('h1').first()).toBeVisible();
            await expect(page.locator('img').first()).toBeVisible();
            await page
                .locator('img')
                .evaluateAll((images) => Promise.all(images.map((image) => (image as HTMLImageElement).decode())));
            if ([390, 1920].includes(width)) {
                await page.screenshot({ path: test.info().outputPath(component + '.png'), fullPage: true });
            }
            const measurements = await page.evaluate(() => {
                const root = document.documentElement;
                const shells = [...document.querySelectorAll<HTMLElement>('.gf-shell')];
                return {
                    overflow: root.scrollWidth - root.clientWidth,
                    viewport: root.clientWidth,
                    shells: shells.map((shell) => ({
                        left: shell.getBoundingClientRect().left,
                        width: shell.getBoundingClientRect().width,
                        padding: parseFloat(getComputedStyle(shell).paddingLeft),
                    })),
                };
            });
            expect(measurements.overflow, component).toBeLessThanOrEqual(1);
            expect(measurements.shells.length, component).toBeGreaterThan(0);
            for (const shell of measurements.shells) {
                expect(shell.left, component).toBe(0);
                expect(shell.width, component).toBe(measurements.viewport);
                expect(shell.padding, component).toBeGreaterThanOrEqual(16);
                expect(shell.padding, component).toBeLessThanOrEqual(48);
            }
        }
        expect(errors).toEqual([]);
    });
}

test('desktop dashboard and account settings distribute content across columns', async ({ page }) => {
    await page.setViewportSize({ width: 1920, height: 1080 });
    await page.goto('/tests/frontend/index.html?component=Dashboard');
    const repositories = (await page.locator('[aria-labelledby="repositories-heading"]').boundingBox())!;
    const activity = (await page.locator('[aria-labelledby="activity-heading"]').boundingBox())!;
    expect(Math.abs(repositories.y - activity.y)).toBeLessThan(1);
    expect(activity.x).toBeGreaterThan(repositories.x + repositories.width);

    await page.goto('/tests/frontend/index.html?component=Profile');
    const cards = page.locator('.gf-settings-grid > .gf-card');
    const profile = (await cards.nth(0).boundingBox())!;
    const password = (await cards.nth(1).boundingBox())!;
    expect(Math.abs(profile.y - password.y)).toBeLessThan(1);
    expect(password.x).toBeGreaterThan(profile.x + profile.width);
});

test('login panels fill the desktop canvas and mobile navigation remains usable', async ({ page }) => {
    await page.setViewportSize({ width: 1920, height: 1080 });
    await page.goto('/tests/frontend/index.html?component=Login');
    const panel = (await page.locator('main section').boundingBox())!;
    expect(panel.x).toBe(0);
    expect(panel.width).toBe(960);
    expect(panel.y + panel.height).toBe(1080);

    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/tests/frontend/index.html?component=Dashboard');
    await page.getByRole('button', { name: 'Open menu' }).click();
    await expect(page.getByRole('navigation', { name: 'Mobile' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('navigation', { name: 'Mobile' })).toHaveCount(0);
});
