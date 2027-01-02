import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { NavigationStatus } from './components/Loading';

void createInertiaApp({
    serverHead: true,
    withApp: (app) => (
        <>
            {app}
            <NavigationStatus />
        </>
    ),
    progress: {
        color: 'var(--color-accent)',
        delay: 200,
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
