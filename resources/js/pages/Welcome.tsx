import { Head, Link } from '@inertiajs/react';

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

export default function Welcome({ repositories }: Props) {
    const { auth, registration_enabled } = useShared<Props>();
    const user = auth?.user;

    return (
        <>
            <Head title="GitFerrum" />
            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="mx-auto flex max-w-5xl items-center justify-between px-6 py-5">
                    <span className="text-lg font-semibold tracking-tight">GitFerrum</span>
                    <nav className="flex items-center gap-4 text-sm">
                        {user ? (
                            <Link
                                href="/dashboard"
                                className="rounded-md bg-[#1b1b18] px-3 py-1.5 font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                            >
                                Go to dashboard
                            </Link>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                                >
                                    Log in
                                </Link>
                                {registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="rounded-md bg-[#1b1b18] px-3 py-1.5 font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                                    >
                                        Register
                                    </Link>
                                )}
                            </>
                        )}
                    </nav>
                </header>

                <main className="mx-auto max-w-5xl px-6 pt-16 pb-12">
                    <h1 className="max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl">
                        Git hosting, forged in Rust.
                    </h1>
                    <p className="mt-4 max-w-xl text-base text-[#706f6c] dark:text-[#A1A09A]">
                        GitFerrum hosts repositories, branches and releases. Create an account, push over HTTP with a
                        personal access token, and browse everything in the browser.
                    </p>
                    <div className="mt-8 flex gap-3">
                        {!user && registration_enabled !== false && (
                            <Link
                                href="/register"
                                className="rounded-md bg-[#1b1b18] px-5 py-2.5 text-sm font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                            >
                                Create an account
                            </Link>
                        )}
                        <Link
                            href={user ? '/dashboard' : '/login'}
                            className="rounded-md border border-[#e3e3e0] px-5 py-2.5 text-sm font-medium dark:border-[#3E3E3A]"
                        >
                            {user ? 'Your repositories' : 'Log in'}
                        </Link>
                    </div>
                </main>

                <section className="mx-auto max-w-5xl px-6 pb-20">
                    <h2 className="mb-3 text-sm font-medium text-[#706f6c] uppercase dark:text-[#A1A09A]">
                        Public repositories
                    </h2>
                    {repositories.length === 0 ? (
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">Nothing public yet.</p>
                    ) : (
                        <ul className="divide-y divide-[#e3e3e0] rounded-lg border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                            {repositories.map((repository) => (
                                <li
                                    key={repository.full_name}
                                    className="flex items-center justify-between gap-4 px-4 py-3"
                                >
                                    <div>
                                        <Link
                                            href={`/${repository.owner}/${repository.name}`}
                                            className="font-medium hover:underline"
                                        >
                                            {repository.full_name}
                                        </Link>
                                        {repository.description && (
                                            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                                {repository.description}
                                            </p>
                                        )}
                                    </div>
                                    <span className="shrink-0 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {formatDate(repository.updated_at)}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </>
    );
}
