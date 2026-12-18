import { Head, Link } from '@inertiajs/react';
import { ReactNode } from 'react';

interface Props {
    title: string;
    heading: string;
    lead?: string;
    children: ReactNode;
    footer?: ReactNode;
}

/** Centred card used by the sign-in, registration and password-reset screens. */
export default function AuthLayout({ title, heading, lead, children, footer }: Props) {
    return (
        <>
            <Head title={title} />
            <div className="flex min-h-dvh flex-col bg-ground text-ink">
                <header className="mx-auto flex w-full max-w-5xl items-center justify-between px-4 py-5 sm:px-6">
                    <Link href="/" className="flex items-center gap-2 font-semibold">
                        <span
                            aria-hidden
                            className="grid size-7 place-items-center rounded-md bg-accent text-on-accent"
                        >
                            <svg
                                viewBox="0 0 24 24"
                                className="size-4"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="2.2"
                            >
                                <path d="M6 4v16M6 12l8-8M6 12l8 8" strokeLinecap="round" strokeLinejoin="round" />
                            </svg>
                        </span>
                        GitFerrum
                    </Link>
                    <Link
                        href="/"
                        className="rounded-md px-3 py-2 text-sm text-muted transition-colors hover:bg-sunken hover:text-ink"
                    >
                        Back to home
                    </Link>
                </header>

                <main className="flex flex-1 items-center justify-center px-4 py-8 sm:px-6">
                    <div className="w-full max-w-md">
                        <div className="rounded-xl border border-line bg-panel p-6 shadow-pop sm:p-8">
                            <h1 className="text-2xl font-semibold text-balance">{heading}</h1>
                            {lead && <p className="mt-1.5 text-sm text-pretty text-muted">{lead}</p>}
                            <div className="mt-6">{children}</div>
                        </div>
                        {footer && <div className="mt-5 text-center text-sm text-muted">{footer}</div>}
                    </div>
                </main>
            </div>
        </>
    );
}
