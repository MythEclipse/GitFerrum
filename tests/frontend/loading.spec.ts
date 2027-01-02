import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { pageData } from './fixtures';

test('initial workspace skeleton hides when the app mounts', async ({ page }) => {
    const template = readFileSync(new URL('../../resources/views/app.html', import.meta.url), 'utf8');
    const boot = template.slice(template.indexOf('<div class="gf-boot"'), template.indexOf('<noscript>'));
    await page.goto('/tests/frontend/index.html');
    await page.locator('body').evaluate((body, markup) => body.insertAdjacentHTML('beforeend', markup), boot);
    await expect(page.locator('.gf-boot')).toBeHidden();
    await page.evaluate(() => document.getElementById('app')!.replaceChildren());
    await expect(page.locator('.gf-boot')).toBeVisible();
    await expect(page.getByText('Loading your workspace…')).toBeVisible();
    await page.evaluate(() => {
        document.getElementById('app')!.textContent = 'Loaded';
    });
    await expect(page.locator('.gf-boot')).toBeHidden();
});

test('actions prevent duplicate requests and recover after success', async ({ page }) => {
    let requests = 0;
    let release!: () => void;
    const held = new Promise<void>((resolve) => {
        release = resolve;
    });
    await page.route('**/testing/action', async (route) => {
        requests++;
        await held;
        await route.fulfill({ json: pageData('Fixture', {}, '/testing/action'), headers: { 'X-Inertia': 'true' } });
    });
    await page.goto('/tests/frontend/index.html');
    const save = page.getByRole('button', { name: 'Save action' });
    await save.click();
    await expect(save).toBeDisabled();
    await expect(save).toHaveAttribute('aria-busy', 'true');
    await expect(page.getByRole('button', { name: 'Cancel request' })).toBeEnabled();
    await save.evaluate((button: HTMLButtonElement) => button.click());
    expect(requests).toBe(1);
    await expect(page.getByRole('status', { name: 'Navigation status' })).toContainText('Processing request…');
    release();
    await expect(page.getByText('Saved', { exact: true })).toBeVisible();
    await expect(save).toBeEnabled();
    await expect(save).not.toHaveAttribute('aria-busy');
    await expect(page.getByRole('status', { name: 'Navigation status' })).toHaveText('');
});

test('cancellation and before-event rejection leave actions usable', async ({ page }) => {
    await page.route('**/testing/action', () => {});
    await page.goto('/tests/frontend/index.html');
    const decline = page.getByRole('button', { name: 'Decline confirmation' });
    await decline.click();
    await expect(decline).toBeEnabled();
    await page.evaluate(() =>
        document.addEventListener('inertia:before', (event) => event.preventDefault(), { once: true }),
    );
    const blocked = page.getByRole('button', { name: 'Blocked globally' });
    await blocked.click();
    await expect(blocked).toBeEnabled();
    const save = page.getByRole('button', { name: 'Save action' });
    await save.click();
    await expect(save).toBeDisabled();
    await page.getByRole('button', { name: 'Cancel request' }).click();
    await expect(save).toBeEnabled();
    await expect(page.getByRole('status', { name: 'Navigation status' })).toHaveText('');
});

test('form validation preserves input and releases submit state', async ({ page }) => {
    let release!: () => void;
    const held = new Promise<void>((resolve) => {
        release = resolve;
    });
    await page.route('**/testing/form', async (route) => {
        await held;
        await route.fulfill({
            json: pageData('Fixture', { errors: { name: 'Name is already taken.' } }, '/testing/form'),
            headers: { 'X-Inertia': 'true' },
        });
    });
    await page.goto('/tests/frontend/index.html');
    await page.getByRole('textbox', { name: 'Name' }).fill('Existing');
    const submit = page.getByRole('button', { name: 'Submit form' });
    await submit.click();
    await expect(submit).toBeDisabled();
    await expect(submit).toHaveAttribute('aria-busy', 'true');
    release();
    await expect(page.getByRole('alert')).toHaveText('Name is already taken.');
    await expect(submit).toBeEnabled();
    await expect(page.getByRole('textbox', { name: 'Name' })).toHaveValue('Existing');
});

test('role selector shows progress until its own request finishes', async ({ page }) => {
    let release!: () => void;
    const held = new Promise<void>((resolve) => {
        release = resolve;
    });
    await page.route('**/testing/role', async (route) => {
        await held;
        await route.fulfill({ json: pageData('Fixture', {}, '/testing/role'), headers: { 'X-Inertia': 'true' } });
    });
    await page.goto('/tests/frontend/index.html');
    const role = page.getByRole('combobox', { name: 'Role' });
    await role.selectOption('write');
    await expect(role).toBeDisabled();
    await expect(page.getByText('Saving…', { exact: true })).toBeVisible();
    release();
    await expect(role).toBeEnabled();
    await expect(role).toHaveValue('write');
});

test('local failures show retry feedback', async ({ page }) => {
    await page.goto('/tests/frontend/index.html');
    const button = page.getByRole('button', { name: 'Local failure' });
    await button.click();
    await expect(page.getByRole('alert')).toHaveText('Unable to complete this action. Please try again.');
    await expect(button).toBeEnabled();
});

test('navigation shows delayed status and clears it on completion', async ({ page }) => {
    let release!: () => void;
    const held = new Promise<void>((resolve) => {
        release = resolve;
    });
    await page.route('**/testing/next', async (route) => {
        await held;
        await route.fulfill({ json: pageData('Fixture', {}, '/testing/next'), headers: { 'X-Inertia': 'true' } });
    });
    await page.goto('/tests/frontend/index.html');
    await page.getByRole('link', { name: 'Next page' }).click();
    await expect(page.getByRole('status', { name: 'Navigation status' })).toContainText('Loading page…');
    release();
    await expect(page.getByRole('status', { name: 'Navigation status' })).toHaveText('');
    await expect(page).toHaveURL(new RegExp('testing/next'));
});

test('login retains full width submit button while loading', async ({ page }) => {
    await page.route('**/login', () => {});
    await page.goto('/tests/frontend/index.html?component=Login');
    await page.getByRole('textbox', { name: 'Email' }).fill('test@example.com');
    await page.getByLabel('Password', { exact: true }).fill('password');
    const submit = page.getByRole('button', { name: 'Log in', exact: true });
    const width = (await submit.boundingBox())!.width;
    await submit.click();
    await expect(page.getByRole('button', { name: /Logging in/ })).toBeDisabled();
    expect((await page.getByRole('button', { name: /Logging in/ }).boundingBox())?.width).toBe(width);
});

test('workflow logs update and polling stops after completion', async ({ page }) => {
    let polls = 0;
    await page.route('**/tests/frontend/index.html?component=ActionRun', async (route) => {
        if (!route.request().headers()['x-inertia']) return route.continue();
        polls++;
        const data = pageData('ActionRun');
        data.props.run.status = 'success';
        data.props.run.status_label = 'Success';
        data.props.logs[0].content = 'Build completed.';
        await route.fulfill({ json: data, headers: { 'X-Inertia': 'true' } });
    });
    await page.goto('/tests/frontend/index.html?component=ActionRun');
    await expect(page.getByRole('status').filter({ hasText: 'Workflow in progress' })).toBeVisible();
    await expect(page.getByText('Build completed.', { exact: true })).toBeVisible({ timeout: 10000 });
    await expect(page.getByText('Run success.', { exact: true })).toBeVisible();
    expect(polls).toBe(1);
    await page.clock.install();
    await page.clock.fastForward(15000);
    expect(polls).toBe(1);
});

for (const width of [360, 390, 768, 1440, 1920]) {
    test(`loading controls fit at ${width}px with reduced motion and dark theme`, async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await page.route('**/testing/action', () => {});
        await page.goto('/tests/frontend/index.html');
        await page.evaluate(() => document.documentElement.classList.add('dark'));
        await page.getByRole('button', { name: 'Save action' }).click();
        const spinner = page.locator('.gf-spinner').first();
        await expect(spinner).toBeVisible();
        expect(
            await spinner.evaluate((element) => parseFloat(getComputedStyle(element).animationDuration)),
        ).toBeLessThan(0.001);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    });

    test(`issue filter feedback fits at ${width}px`, async ({ page }) => {
        const errors: string[] = [];
        page.on('pageerror', (error) => errors.push(error.message));
        await page.setViewportSize({ width, height: 900 });
        await page.route('**/tester/example/issues?*', () => {});
        await page.goto('/tests/frontend/index.html?component=Issues');
        const filter = page.getByRole('combobox', { name: 'Filter by label' });
        await filter.selectOption('1');
        await expect(filter).toBeDisabled();
        await expect(page.getByText('Loading issues…', { exact: true })).toBeVisible();
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
        expect(errors).toEqual([]);
    });
}
