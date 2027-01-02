import { Head, Link } from '@inertiajs/react';
import { ReactNode } from 'react';

import BrandMark from '../components/BrandMark';
import ThemeToggle from '../components/ThemeToggle';

interface Props {
    title: string;
    heading: string;
    lead?: string;
    children: ReactNode;
    footer?: ReactNode;
}

const points = [
    ['01', 'Repositories, issues and pull requests'],
    ['02', 'Actions, packages and releases'],
    ['03', 'Organizations, teams and access tokens'],
];

export default function AuthLayout({ title, heading, lead, children, footer }: Props) {
    return (
        <>
            <Head title={title} />
            <div className="relative flex min-h-dvh flex-col bg-ground text-ink">
                <header className="gf-shell relative z-10 flex items-center justify-between gap-3 border-b border-line py-4">
                    <Link href="/" className="flex min-h-10 items-center gap-2 font-semibold">
                        <BrandMark />
                        <span className="text-[0.95rem] tracking-[-0.01em]">GitFerrum</span>
                    </Link>
                    <div className="flex items-center gap-1">
                        <ThemeToggle />
                        <Link
                            href="/"
                            className="flex min-h-10 items-center rounded-md px-3 text-sm text-muted transition-colors hover:bg-panel-hover hover:text-ink"
                        >
                            Back to home
                        </Link>
                    </div>
                </header>

                <main className="relative z-10 grid flex-1">
                    <div className="grid w-full min-w-0 lg:grid-cols-2">
                        <section className="relative hidden min-w-0 overflow-hidden border-r border-line bg-panel/70 p-[clamp(2rem,5vw,6rem)] lg:flex lg:items-center">
                            <div
                                aria-hidden="true"
                                className="gf-grid pointer-events-none absolute inset-0 opacity-80"
                            />
                            <div className="relative w-full">
                                <div className="flex items-center gap-3">
                                    <BrandMark size="lg" />
                                    <div>
                                        <p className="text-lg font-semibold tracking-[-0.02em]">GitFerrum</p>
                                        <p className="gf-eyebrow mt-0.5">Iron &amp; ink</p>
                                    </div>
                                </div>
                                <p className="mt-8 max-w-sm text-2xl font-semibold tracking-[-0.02em] text-balance">
                                    Git over HTTP and SSH, forged in Rust.
                                </p>
                                <ol className="mt-8 divide-y divide-line border-y border-line">
                                    {points.map(([index, label]) => (
                                        <li key={index} className="flex items-baseline gap-4 py-3.5 text-sm text-muted">
                                            <span className="font-mono text-xs text-accent tabular-nums">{index}</span>
                                            <span>{label}</span>
                                        </li>
                                    ))}
                                </ol>
                            </div>
                        </section>

                        <div className="flex min-w-0 flex-col items-center justify-center px-4 py-10 sm:px-8 lg:px-12">
                            <div className="w-full max-w-md">
                                <div aria-hidden="true" className="mb-5 h-0.5 w-8 rounded-full bg-accent" />
                                <h1 className="text-2xl font-semibold tracking-[-0.02em] text-balance">{heading}</h1>
                                {lead && <p className="mt-1.5 text-sm text-pretty text-muted">{lead}</p>}
                                <div className="mt-6">{children}</div>
                            </div>
                            {footer && (
                                <div className="mt-5 w-full max-w-md text-center text-sm text-muted">{footer}</div>
                            )}
                        </div>
                    </div>
                </main>
            </div>
        </>
    );
}
