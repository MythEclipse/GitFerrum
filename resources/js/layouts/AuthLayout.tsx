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

/** Split auth screen: atmospheric brand panel on large screens, centred card everywhere. */
export default function AuthLayout({ title, heading, lead, children, footer }: Props) {
    return (
        <>
            <Head title={title} />
            <div className="relative flex min-h-dvh flex-col bg-ground text-ink">
                <header className="relative z-10 mx-auto flex w-full max-w-6xl items-center justify-between gap-3 px-4 py-5 sm:px-6">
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

                <main className="relative z-10 flex flex-1 items-center justify-center px-4 py-8 sm:px-6 lg:px-8">
                    <div className="grid w-full max-w-5xl items-center gap-10 lg:grid-cols-[1.05fr_minmax(0,0.95fr)] lg:gap-16">
                        <section className="relative hidden overflow-hidden rounded-xl border border-line bg-panel/70 p-8 lg:block">
                            <div
                                aria-hidden="true"
                                className="gf-grid pointer-events-none absolute inset-0 opacity-80"
                            />
                            <div className="relative">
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

                        <div className="mx-auto w-full max-w-md lg:max-w-none">
                            <div className="gf-card rounded-xl p-6 shadow-pop sm:p-8">
                                <div aria-hidden="true" className="mb-5 h-0.5 w-8 rounded-full bg-accent" />
                                <h1 className="text-2xl font-semibold tracking-[-0.02em] text-balance">{heading}</h1>
                                {lead && <p className="mt-1.5 text-sm text-pretty text-muted">{lead}</p>}
                                <div className="mt-6">{children}</div>
                            </div>
                            {footer && <div className="mt-5 text-center text-sm text-muted">{footer}</div>}
                        </div>
                    </div>
                </main>
            </div>
        </>
    );
}
