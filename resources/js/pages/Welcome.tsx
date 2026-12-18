import { Head, Link } from '@inertiajs/react';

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

/** The forge: a small lattice of iron cubes that marks the product on the landing page. */
function Lattice() {
    const cells: { x: number; y: number; hot: boolean }[] = [];
    for (let row = 0; row < 4; row++) {
        for (let col = 0; col < 4; col++) {
            cells.push({ x: col * 30, y: row * 30, hot: (col + row) % 5 === 0 || (col === 2 && row === 2) });
        }
    }

    return (
        <svg viewBox="0 0 130 130" aria-hidden className="size-full">
            {cells.map(({ x, y, hot }) => (
                <g key={`${x}-${y}`} transform={`translate(${x + 8} ${y + 8})`}>
                    <polygon
                        points="0,0 10,-5 22,0 12,5"
                        fill={hot ? 'var(--color-accent)' : 'var(--color-line-strong)'}
                    />
                    <polygon
                        points="0,0 12,5 12,17 0,12"
                        fill={hot ? 'var(--color-accent-hover)' : 'var(--color-sunken)'}
                    />
                    <polygon points="12,5 22,0 22,12 12,17" fill={hot ? 'var(--color-accent)' : 'var(--color-line)'} />
                </g>
            ))}
        </svg>
    );
}

export default function Welcome({ repositories }: Props) {
    const { auth, registration_enabled } = useShared<Props>();
    const user = auth?.user;

    return (
        <>
            <Head title="GitFerrum" />
            <div className="min-h-dvh bg-ground text-ink">
                <header className="relative z-10 mx-auto flex max-w-6xl items-center justify-between px-4 py-5 sm:px-6">
                    <span className="flex items-center gap-2 font-semibold">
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
                    </span>
                    <nav className="flex items-center gap-1 text-sm sm:gap-2">
                        <ThemeToggle />
                        {user ? (
                            <Link
                                href="/dashboard"
                                className="rounded-md bg-accent px-4 py-2 font-medium text-on-accent transition-colors hover:bg-accent-hover"
                            >
                                Go to dashboard
                            </Link>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="rounded-md px-3 py-2 text-muted transition-colors hover:bg-sunken hover:text-ink"
                                >
                                    Log in
                                </Link>
                                {registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="rounded-md bg-accent px-4 py-2 font-medium text-on-accent transition-colors hover:bg-accent-hover"
                                    >
                                        Register
                                    </Link>
                                )}
                            </>
                        )}
                    </nav>
                </header>

                <section className="relative overflow-hidden">
                    <div aria-hidden className="gf-grid pointer-events-none absolute inset-0 -z-0" />
                    <div className="relative mx-auto grid max-w-6xl items-center gap-10 px-4 pt-12 pb-14 sm:px-6 sm:pt-20 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,0.85fr)] lg:gap-16 lg:pb-24">
                        <div>
                            <p className="text-xs font-medium tracking-wide text-faint uppercase">
                                Self-hosted Git · Rust + gix
                            </p>
                            <h1 className="mt-3 text-[2.5rem] leading-[1.02] font-semibold text-balance sm:text-6xl">
                                Git hosting, forged in Rust.
                            </h1>
                            <p className="mt-5 max-w-xl text-base text-pretty text-muted sm:text-lg">
                                GitFerrum hosts repositories, branches and releases. Create an account, push over HTTP
                                with a personal access token, and browse everything in the browser.
                            </p>
                            <div className="mt-8 flex flex-col gap-3 sm:flex-row">
                                {!user && registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="inline-flex min-h-11 items-center justify-center rounded-md bg-accent px-5 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                                    >
                                        Create an account
                                    </Link>
                                )}
                                <Link
                                    href={user ? '/dashboard' : '/login'}
                                    className="inline-flex min-h-11 items-center justify-center rounded-md border border-line bg-panel px-5 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                                >
                                    {user ? 'Your repositories' : 'Log in'}
                                </Link>
                            </div>

                            <dl className="mt-10 grid max-w-lg grid-cols-3 gap-4 border-t border-line pt-5">
                                <div>
                                    <dt className="text-xs text-faint">Transport</dt>
                                    <dd className="mt-0.5 text-sm font-medium">HTTP &amp; SSH</dd>
                                </div>
                                <div>
                                    <dt className="text-xs text-faint">Registries</dt>
                                    <dd className="mt-0.5 text-sm font-medium">Cargo, npm, containers</dd>
                                </div>
                                <div>
                                    <dt className="text-xs text-faint">Workflows</dt>
                                    <dd className="mt-0.5 text-sm font-medium">Runners &amp; artifacts</dd>
                                </div>
                            </dl>
                        </div>

                        <div className="hidden lg:block">
                            <div className="mx-auto aspect-square w-full max-w-sm rounded-lg border border-line bg-panel p-6">
                                <Lattice />
                            </div>
                        </div>
                    </div>
                </section>

                <section className="mx-auto max-w-6xl px-4 pb-20 sm:px-6">
                    <div className="mb-4 flex items-end justify-between gap-4">
                        <div>
                            <h2 className="text-xl font-semibold">Public repositories</h2>
                            <p className="mt-0.5 text-sm text-muted">
                                {repositories.length === 0
                                    ? 'Nothing public yet.'
                                    : `${repositories.length} ${repositories.length === 1 ? 'repository' : 'repositories'} anyone can read and clone.`}
                            </p>
                        </div>
                    </div>

                    {repositories.length > 0 && (
                        <ul className="grid gap-3 sm:grid-cols-2">
                            {repositories.map((repository) => (
                                <li key={repository.full_name}>
                                    <Link
                                        href={`/${repository.owner}/${repository.name}`}
                                        className="group flex h-full flex-col rounded-lg border border-line bg-panel p-4 transition-colors hover:border-line-strong"
                                    >
                                        <span className="font-mono text-sm font-medium break-all text-ink group-hover:text-accent">
                                            {repository.full_name}
                                        </span>
                                        {repository.description && (
                                            <span className="mt-1.5 line-clamp-2 text-sm text-muted">
                                                {repository.description}
                                            </span>
                                        )}
                                        <span className="mt-auto pt-3 text-xs text-faint">
                                            Updated {formatDate(repository.updated_at)}
                                        </span>
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <footer className="border-t border-line">
                    <div className="mx-auto flex max-w-6xl flex-col gap-1 px-4 py-6 text-xs text-faint sm:flex-row sm:items-center sm:justify-between sm:px-6">
                        <span>GitFerrum · forged in Rust</span>
                        <span>Git over HTTP and SSH</span>
                    </div>
                </footer>
            </div>
        </>
    );
}
