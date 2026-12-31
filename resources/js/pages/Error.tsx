import { Head, Link } from '@inertiajs/react';

import BrandMark from '../components/BrandMark';
import { buttonClass } from '../components/Form';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const hints: Record<number, string> = {
    403: 'You do not have permission to view this page.',
    404: 'The page moved, was deleted, or never existed.',
    419: 'Your session expired. Reload the page and try again.',
    500: 'Something broke on our side. Try again in a moment.',
};

export default function Error({ error }: Props) {
    const hint = hints[error.status];

    return (
        <>
            <Head title={`${error.status} · ${error.message}`} />
            <div className="relative flex min-h-dvh flex-col bg-ground text-ink">
                <div aria-hidden="true" className="gf-grid pointer-events-none absolute inset-0" />
                <header className="relative z-10 mx-auto flex w-full max-w-6xl items-center justify-between gap-3 px-4 py-5 sm:px-6">
                    <Link href="/" className="flex min-h-10 items-center gap-2 font-semibold">
                        <BrandMark size="md" />
                        <span className="text-[0.95rem] tracking-[-0.01em]">GitFerrum</span>
                    </Link>
                </header>

                <main className="relative z-10 flex flex-1 items-center justify-center px-4 py-10 sm:px-6">
                    <div className="gf-card w-full max-w-lg rounded-xl p-8 text-center shadow-pop sm:p-10">
                        <p className="gf-eyebrow">Error</p>
                        <p className="mt-4 font-mono text-7xl leading-none font-medium text-accent tabular-nums sm:text-8xl">
                            {error.status}
                        </p>
                        <h1 className="gf-page-title mt-5 text-xl sm:text-2xl">{error.message}</h1>
                        {hint && <p className="mt-2 text-sm text-pretty text-muted">{hint}</p>}
                        <div className="mt-8 flex flex-col justify-center gap-3 sm:flex-row">
                            <Link href="/" className={buttonClass('primary')}>
                                Back to home
                            </Link>
                            <Link href="/dashboard" className={buttonClass('secondary')}>
                                Dashboard
                            </Link>
                        </div>
                    </div>
                </main>
            </div>
        </>
    );
}
