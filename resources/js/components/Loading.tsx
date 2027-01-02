import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

export function Spinner() {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            fill="none"
            className="gf-spinner inline-block size-4 shrink-0 align-middle"
        >
            <circle cx="12" cy="12" r="9" stroke="currentColor" strokeWidth="2.5" opacity="0.25" />
            <path d="M12 3a9 9 0 0 1 9 9" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" />
        </svg>
    );
}

export function NavigationStatus() {
    const [message, setMessage] = useState('');

    useEffect(() => {
        let timer: ReturnType<typeof setTimeout> | undefined;
        let active: unknown;
        const start = router.on('start', ({ detail: { visit } }) => {
            if (visit.async) return;
            active = visit;
            clearTimeout(timer);
            timer = setTimeout(() => setMessage(visit.method === 'get' ? 'Loading page…' : 'Processing request…'), 200);
        });
        const finish = router.on('finish', ({ detail: { visit } }) => {
            if (visit !== active) return;
            clearTimeout(timer);
            setMessage('');
            active = undefined;
        });
        return () => {
            clearTimeout(timer);
            start();
            finish();
        };
    }, []);

    return (
        <div
            role="status"
            aria-label="Navigation status"
            aria-live="polite"
            aria-atomic="true"
            className={
                message
                    ? 'fixed right-4 bottom-4 z-50 flex max-w-[calc(100vw-2rem)] items-center gap-2 rounded-md border border-line bg-panel px-4 py-3 text-sm text-ink shadow-pop'
                    : 'sr-only'
            }
        >
            {message && (
                <>
                    <Spinner />
                    <span>{message}</span>
                </>
            )}
        </div>
    );
}
