import { Head, Link } from '@inertiajs/react';

import BrandMark from '../components/BrandMark';
import { Avatar, Badge, EmptyState, buttonClass } from '../components/Form';
import ThemeToggle from '../components/ThemeToggle';
import { SharedProps, formatDate, useShared } from '../types';

interface RepositoryCard {
    owner: string;
    name: string;
    full_name: string;
    description: string | null;
    visibility: 'public' | 'private';
    updated_at: string;
}

interface Props extends SharedProps {
    laravelVersion: string;
    repositories: RepositoryCard[];
}

const features = [
    {
        title: 'Repositories, branches & releases',
        body: 'Push over HTTP or SSH, then browse branches, tags and releases in the browser.',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <path d="M6 2.5v15M6 5.5a2 2 0 1 0 0-.01M6 14.5a2 2 0 1 0 0 .01" strokeLinecap="round" />
                <path d="M6 7.5h5a3 3 0 0 1 3 3v4" strokeLinecap="round" />
                <circle cx="14" cy="15.5" r="2" />
            </svg>
        ),
    },
    {
        title: 'Issues & pull requests',
        body: 'Track issues, open pull requests and review changes with comments and labels.',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <circle cx="5" cy="5" r="2" />
                <circle cx="15" cy="15" r="2" />
                <path d="M5 7v3a3 3 0 0 0 3 3h5M7 5h3a3 3 0 0 1 3 3v5" strokeLinecap="round" />
            </svg>
        ),
    },
    {
        title: 'Actions',
        body: 'Run workflows with runners and keep the artifacts each run produces.',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <path d="M4 10a6 6 0 0 1 10.5-4M16 10a6 6 0 0 1-10.5 4" strokeLinecap="round" />
                <path d="M14.5 2.5v3.5H11M5.5 17.5V14H9" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
        ),
    },
    {
        title: 'Packages & registries',
        body: 'Host Cargo, npm and container packages alongside the source.',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <path d="M10 2.5 17 6v8l-7 3.5L3 14V6l7-3.5Z" strokeLinejoin="round" />
                <path d="M3 6l7 3.5L17 6M10 9.5v8" strokeLinejoin="round" />
            </svg>
        ),
    },
    {
        title: 'Wiki & discussions',
        body: 'Keep documentation in the wiki and longer conversations in discussions.',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <path d="M4 4.5h8a3 3 0 0 1 3 3v8H7a3 3 0 0 1-3-3v-8Z" strokeLinejoin="round" />
                <path d="M7 8h5M7 11h3" strokeLinecap="round" />
            </svg>
        ),
    },
];

export default function Welcome({ repositories }: Props) {
    const { auth, registration_enabled } = useShared<Props>();
    const user = auth?.user;

    return (
        <>
            <Head title="GitFerrum" />
            <div className="min-h-dvh bg-ground text-ink">
                <header className="sticky top-0 z-30 border-b border-line bg-ground/90 backdrop-blur-md">
                    <div className="mx-auto flex h-14 max-w-6xl items-center justify-between gap-3 px-4 sm:px-6">
                        <Link href="/" className="flex min-h-10 shrink-0 items-center gap-2 font-semibold">
                            <BrandMark />
                            <span className="text-[0.95rem] tracking-[-0.01em]">GitFerrum</span>
                        </Link>
                        <nav aria-label="Account" className="flex items-center gap-1 text-sm">
                            <ThemeToggle />
                            {user ? (
                                <Link href="/dashboard" className={buttonClass('primary', 'sm')}>
                                    Go to dashboard
                                </Link>
                            ) : (
                                <>
                                    <Link
                                        href="/login"
                                        className="flex min-h-10 items-center rounded-md px-3 text-muted transition-colors hover:bg-panel-hover hover:text-ink"
                                    >
                                        Log in
                                    </Link>
                                    {registration_enabled !== false && (
                                        <Link href="/register" className={buttonClass('primary', 'sm')}>
                                            Register
                                        </Link>
                                    )}
                                </>
                            )}
                        </nav>
                    </div>
                </header>

                <section className="relative overflow-hidden">
                    <div aria-hidden="true" className="gf-grid pointer-events-none absolute inset-0" />
                    <div className="relative mx-auto grid max-w-6xl items-center gap-10 px-4 pt-10 pb-14 sm:px-6 sm:pt-16 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,0.9fr)] lg:gap-16 lg:pb-24">
                        <div className="min-w-0">
                            <p className="gf-eyebrow">Self-hosted Git · Rust + gix</p>
                            <h1 className="mt-3 text-4xl leading-[1.04] font-semibold tracking-[-0.03em] text-balance sm:text-5xl lg:text-6xl">
                                Git hosting, forged in Rust.
                            </h1>
                            <p className="mt-5 max-w-xl text-base text-pretty text-muted sm:text-lg">
                                GitFerrum hosts repositories, branches and releases. Create an account, push over HTTP
                                with a personal access token, and browse everything in the browser.
                            </p>
                            <div className="mt-8 flex flex-col gap-3 sm:flex-row">
                                {!user && registration_enabled !== false && (
                                    <Link href="/register" className={buttonClass('primary', 'md', 'min-h-11 px-5')}>
                                        Create an account
                                    </Link>
                                )}
                                <Link
                                    href={user ? '/dashboard' : '/login'}
                                    className={buttonClass('secondary', 'md', 'min-h-11 px-5')}
                                >
                                    {user ? 'Your repositories' : 'Log in'}
                                </Link>
                            </div>

                            <dl className="mt-10 grid max-w-lg grid-cols-1 gap-x-6 gap-y-4 border-t border-line pt-5 sm:grid-cols-3">
                                <div>
                                    <dt className="gf-eyebrow">Transport</dt>
                                    <dd className="mt-1 text-sm font-medium">HTTP &amp; SSH</dd>
                                </div>
                                <div>
                                    <dt className="gf-eyebrow">Registries</dt>
                                    <dd className="mt-1 text-sm font-medium">Cargo, npm, containers</dd>
                                </div>
                                <div>
                                    <dt className="gf-eyebrow">Workflows</dt>
                                    <dd className="mt-1 text-sm font-medium">Runners &amp; artifacts</dd>
                                </div>
                            </dl>
                        </div>

                        <div className="mx-auto w-full max-w-xs sm:max-w-sm lg:max-w-none">
                            <figure className="relative overflow-hidden rounded-xl border border-line bg-panel p-2 shadow-pop">
                                <div
                                    aria-hidden="true"
                                    className="pointer-events-none absolute inset-x-8 bottom-0 h-1/2 bg-gradient-to-t from-accent-soft to-transparent"
                                />
                                <img
                                    src="/hero-forge.png"
                                    alt="GitFerrum pixel-art iron forge"
                                    width={512}
                                    height={512}
                                    className="gf-pixelated relative aspect-square w-full rounded-lg object-cover"
                                />
                            </figure>
                        </div>
                    </div>
                </section>

                <section className="border-t border-line bg-panel/40">
                    <div className="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-16">
                        <div className="max-w-2xl">
                            <p className="gf-eyebrow">What&apos;s inside</p>
                            <h2 className="gf-section-title mt-2 text-2xl">
                                One server for code, review, automation and packages.
                            </h2>
                            <p className="mt-2 text-sm text-pretty text-muted">
                                Every part of GitFerrum shares the same repositories, accounts and access tokens.
                            </p>
                        </div>
                        <ul className="mt-8 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                            {features.map((feature, index) => (
                                <li key={feature.title} className="gf-card gf-card-hover flex flex-col p-5">
                                    <div className="flex items-center justify-between gap-3">
                                        <span className="grid size-9 place-items-center rounded-md border border-line bg-sunken text-accent">
                                            {feature.icon}
                                        </span>
                                        <span className="font-mono text-xs text-faint tabular-nums">
                                            {String(index + 1).padStart(2, '0')}
                                        </span>
                                    </div>
                                    <h3 className="mt-4 text-sm font-semibold text-ink">{feature.title}</h3>
                                    <p className="mt-1.5 text-sm text-pretty text-muted">{feature.body}</p>
                                </li>
                            ))}
                        </ul>
                    </div>
                </section>

                <section className="border-t border-line">
                    <div className="mx-auto max-w-6xl px-4 py-14 sm:px-6 sm:py-16">
                        <div className="mb-5 flex flex-wrap items-end justify-between gap-3">
                            <div>
                                <p className="gf-eyebrow">Explore</p>
                                <h2 className="gf-section-title mt-1.5 text-xl">Public repositories</h2>
                                <p className="mt-1 text-sm text-muted">
                                    {repositories.length === 0
                                        ? 'Nothing public yet.'
                                        : `${repositories.length} ${repositories.length === 1 ? 'repository' : 'repositories'} anyone can read and clone.`}
                                </p>
                            </div>
                        </div>

                        {repositories.length > 0 ? (
                            <ul className="grid gap-3 sm:grid-cols-2">
                                {repositories.map((repository) => (
                                    <li key={repository.full_name} className="min-w-0">
                                        <Link
                                            href={`/${repository.owner}/${repository.name}`}
                                            className="gf-card gf-card-hover group flex h-full flex-col gap-3 p-4"
                                        >
                                            <div className="flex items-start justify-between gap-3">
                                                <div className="flex min-w-0 items-center gap-2.5">
                                                    <Avatar name={repository.owner} size="sm" />
                                                    <span className="min-w-0 font-mono text-sm font-medium break-all text-ink transition-colors group-hover:text-accent">
                                                        {repository.full_name}
                                                    </span>
                                                </div>
                                                <Badge tone={repository.visibility === 'public' ? 'ok' : 'neutral'}>
                                                    {repository.visibility}
                                                </Badge>
                                            </div>
                                            {repository.description && (
                                                <p className="line-clamp-2 text-sm text-muted">
                                                    {repository.description}
                                                </p>
                                            )}
                                            <span className="mt-auto pt-1 text-xs text-faint">
                                                Updated {formatDate(repository.updated_at)}
                                            </span>
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        ) : (
                            <EmptyState
                                title="No public repositories yet"
                                description="Repositories marked public will show up here for anyone to read and clone."
                                icon={
                                    <svg
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        strokeWidth="1.5"
                                        className="size-7"
                                    >
                                        <path
                                            d="M4 7.5A2.5 2.5 0 0 1 6.5 5h3l1.5 2h6.5A2.5 2.5 0 0 1 20 9.5v7a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 4 16.5v-9Z"
                                            strokeLinejoin="round"
                                        />
                                    </svg>
                                }
                            />
                        )}
                    </div>
                </section>

                <footer className="border-t border-line">
                    <div className="mx-auto flex max-w-6xl flex-col gap-3 px-4 py-6 text-xs text-muted sm:flex-row sm:items-center sm:justify-between sm:px-6">
                        <div className="flex flex-wrap items-center gap-2">
                            <Link
                                href="/"
                                className="inline-flex min-h-10 items-center gap-2 text-sm font-semibold text-ink"
                            >
                                <BrandMark />
                                GitFerrum
                            </Link>
                            <span className="text-faint">· forged in Rust · Git over HTTP and SSH</span>
                        </div>
                        <nav aria-label="Footer" className="flex flex-wrap items-center gap-x-4 gap-y-1">
                            <Link
                                href="/"
                                className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                            >
                                Home
                            </Link>
                            {user ? (
                                <Link
                                    href="/dashboard"
                                    className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                >
                                    Dashboard
                                </Link>
                            ) : (
                                <>
                                    <Link
                                        href="/login"
                                        className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                    >
                                        Log in
                                    </Link>
                                    {registration_enabled !== false && (
                                        <Link
                                            href="/register"
                                            className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                        >
                                            Register
                                        </Link>
                                    )}
                                </>
                            )}
                        </nav>
                    </div>
                </footer>
            </div>
        </>
    );
}
