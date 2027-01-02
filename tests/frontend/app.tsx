import '../../resources/css/app.css';
import { createRoot } from 'react-dom/client';
import { useState } from 'react';
import { createInertiaApp, Link, router, useForm } from '@inertiajs/react';
import { ActionButton, ActionSelect, Input, SubmitButton } from '../../resources/js/components/Form';
import { NavigationStatus } from '../../resources/js/components/Loading';
import { actions } from '../../resources/js/support/actions';
import Login from '../../resources/js/pages/Auth/Login';
import ActionRun from '../../resources/js/pages/Repositories/ActionRun';
import Issues from '../../resources/js/pages/Repositories/Issues';
import Dashboard from '../../resources/js/pages/Dashboard';
import Welcome from '../../resources/js/pages/Welcome';
import Profile from '../../resources/js/pages/Settings/Profile';
import Tokens from '../../resources/js/pages/Settings/Tokens';
import Create from '../../resources/js/pages/Organizations/Create';
import { pageData } from './fixtures';

function Fixture() {
    const [result, setResult] = useState('Ready');
    const [role, setRole] = useState('read');
    const form = useForm({ name: 'Example' });
    return (
        <main className="flex min-h-dvh flex-col items-start gap-4 p-4 sm:p-8">
            <h1>Loading feedback</h1>
            <ActionButton
                type="button"
                onClick={() => actions.post('/testing/action', {}, { onSuccess: () => setResult('Saved') })}
            >
                Save action
            </ActionButton>
            <ActionSelect
                aria-label="Role"
                value={role}
                onChange={(event) => {
                    const value = event.target.value;
                    return actions.put('/testing/role', { role: value }, { onSuccess: () => setRole(value) });
                }}
            >
                <option value="read">Read</option>
                <option value="write">Write</option>
            </ActionSelect>
            <ActionButton type="button" onClick={() => actions.delete('/testing/delete', { onBefore: () => false })}>
                Decline confirmation
            </ActionButton>
            <ActionButton type="button" onClick={() => actions.post('/testing/blocked')}>
                Blocked globally
            </ActionButton>
            <ActionButton type="button" onClick={() => router.cancelAll()}>
                Cancel request
            </ActionButton>
            <ActionButton type="button" onClick={() => Promise.reject(new Error('Clipboard unavailable'))}>
                Local failure
            </ActionButton>
            <Link href="/testing/next">Next page</Link>
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/testing/form');
                }}
            >
                <label>
                    Name
                    <Input
                        name="name"
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />
                </label>
                {form.errors.name && <p role="alert">{form.errors.name}</p>}
                <SubmitButton className="w-full" loading={form.processing}>
                    Submit form
                </SubmitButton>
            </form>
            <p>{result}</p>
        </main>
    );
}

const component = new URLSearchParams(window.location.search).get('component') ?? 'Fixture';
const pages = { Fixture, Login, ActionRun, Issues, Dashboard, Welcome, Profile, Tokens, Create };
void createInertiaApp({
    page: pageData(component, {}, window.location.href),
    resolve: (name) => pages[name as keyof typeof pages] ?? Fixture,
    setup: ({ el, App, props }) =>
        createRoot(el).render(
            <>
                <App {...props} />
                <NavigationStatus />
            </>,
        ),
});
