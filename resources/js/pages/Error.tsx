import { Head, Link } from '@inertiajs/react';

import BrandMark from '../components/BrandMark';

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
            <div className="flex min-h-dvh items-center justify-center bg-ground px-4 text-ink sm:px-6">
                <main className="w-full max-w-md text-center">
                    <Link href="/" className="mb-8 inline-flex items-center gap-2 font-semibold">
                        <BrandMark size="md" />
                        <span>GitFerrum</span>
                    </Link>
                    <p className="font-mono text-6xl font-medium text-accent tabular-nums sm:text-7xl">
                        {error.status}
                    </p>
                    <h1 className="mt-4 text-xl font-semibold text-balance">{error.message}</h1>
                    {hint && <p className="mt-2 text-sm text-pretty text-muted">{hint}</p>}
                    <div className="mt-8 flex flex-col justify-center gap-3 sm:flex-row">
                        <Link
                            href="/"
                            className="inline-flex min-h-11 items-center justify-center rounded-md bg-accent px-5 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                        >
                            Back to home
                        </Link>
                        <Link
                            href="/dashboard"
                            className="inline-flex min-h-11 items-center justify-center rounded-md border border-line bg-panel px-5 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                        >
                            Dashboard
                        </Link>
                    </div>
                </main>
            </div>
        </>
    );
}
