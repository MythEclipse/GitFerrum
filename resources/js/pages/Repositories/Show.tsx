import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import CommitTable from '../../components/CommitTable';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, Snapshot, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    snapshot: Snapshot;
    can_admin: boolean;
    can_write: boolean;
    clone_path: string;
    stars: number;
    starred: boolean;
    watching: boolean;
    topics: string[];
    forked_from: { owner: Profile; name: string; url: string } | null;
}

const actionButton =
    'inline-flex min-h-10 items-center gap-1.5 rounded-md border border-line bg-panel px-3 text-sm font-medium text-ink transition-colors hover:border-line-strong hover:bg-sunken';

export default function RepositoryShow({
    repository,
    owner,
    snapshot,
    can_admin,
    clone_path,
    stars,
    starred,
    watching,
    topics,
    forked_from,
}: Props) {
    const { auth } = useShared<Props>();
    const forkForm = useForm({});
    // `invalid!(name => ...)` reports conflicts under `name`, which isn't a field of this form.
    const forkErrors = forkForm.errors as Record<string, string | undefined>;
    const [copied, setCopied] = useState(false);
    const origin = typeof window !== 'undefined' ? window.location.origin : '';
    const cloneUrl = `${origin}${clone_path}`;
    const branch = snapshot.default_branch;

    async function copy() {
        try {
            await navigator.clipboard.writeText(cloneUrl);
            setCopied(true);
            setTimeout(() => setCopied(false), 1500);
        } catch {
            setCopied(false);
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="code" canAdmin={can_admin} />

            <div className="mb-6 flex flex-wrap items-center gap-2 text-sm">
                <button
                    type="button"
                    onClick={() =>
                        starred
                            ? router.delete(`/${owner.username}/${repository.name}/star`, { preserveScroll: true })
                            : router.post(`/${owner.username}/${repository.name}/star`, {}, { preserveScroll: true })
                    }
                    aria-pressed={starred}
                    className={`${actionButton} ${starred ? 'border-accent/40 bg-accent-soft text-accent' : ''}`}
                >
                    <svg
                        viewBox="0 0 24 24"
                        className="size-4"
                        fill={starred ? 'currentColor' : 'none'}
                        stroke="currentColor"
                        strokeWidth="1.8"
                    >
                        <path
                            d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2L12 17.3 6.4 20.2l1.1-6.2L3 9.6l6.2-.9Z"
                            strokeLinejoin="round"
                        />
                    </svg>
                    {starred ? 'Starred' : 'Star'}
                    <span className="text-muted tabular-nums">{stars}</span>
                </button>
                <button
                    type="button"
                    onClick={() =>
                        watching
                            ? router.delete(`/${owner.username}/${repository.name}/watch`, { preserveScroll: true })
                            : router.post(`/${owner.username}/${repository.name}/watch`, {}, { preserveScroll: true })
                    }
                    aria-pressed={watching}
                    className={actionButton}
                >
                    <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.8">
                        <path d="M2 12s3.6-6.5 10-6.5S22 12 22 12s-3.6 6.5-10 6.5S2 12 2 12Z" />
                        <circle cx="12" cy="12" r="2.5" />
                    </svg>
                    {watching ? 'Watching' : 'Watch'}
                </button>
                {auth.user && (
                    <button
                        type="button"
                        disabled={forkForm.processing}
                        onClick={() =>
                            forkForm.post(`/${owner.username}/${repository.name}/fork`, { preserveScroll: true })
                        }
                        className={actionButton}
                    >
                        <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.8">
                            <circle cx="6" cy="5" r="2.2" />
                            <circle cx="18" cy="5" r="2.2" />
                            <circle cx="12" cy="19" r="2.2" />
                            <path d="M6 7.2v2.3a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.2M12 11.5v5.3" />
                        </svg>
                        Fork
                    </button>
                )}
                {forkErrors.name && <span className="text-xs text-danger">{forkErrors.name}</span>}
                {forked_from && (
                    <span className="text-muted">
                        Forked from{' '}
                        <Link href={forked_from.url} className="font-medium text-ink hover:text-accent hover:underline">
                            {forked_from.owner.username}/{forked_from.name}
                        </Link>
                    </span>
                )}
            </div>

            <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_17rem]">
                <div className="min-w-0 space-y-6">
                    <section className="rounded-lg border border-line bg-panel p-4">
                        <div className="mb-2 flex items-center justify-between gap-2">
                            <h2 className="text-sm font-semibold">Clone</h2>
                            <span className="text-xs text-faint">HTTP · token as password</span>
                        </div>
                        <div className="flex items-center gap-2">
                            <code className="min-w-0 flex-1 truncate rounded-md border border-line bg-sunken px-3 py-2 font-mono text-xs text-ink">
                                {cloneUrl}
                            </code>
                            <button
                                type="button"
                                onClick={copy}
                                className="inline-flex min-h-10 shrink-0 items-center rounded-md border border-line bg-panel px-3 text-xs font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                {copied ? 'Copied' : 'Copy'}
                            </button>
                        </div>
                        <p className="mt-2 text-xs text-muted">
                            Push and fetch over HTTP with your username and a personal access token as the password.{' '}
                            <Link href="/settings/tokens" className="font-medium text-accent hover:underline">
                                Create a token
                            </Link>
                            .
                        </p>
                    </section>

                    {snapshot.head === null ? (
                        <section className="rounded-lg border border-dashed border-line p-6 text-center text-sm text-muted sm:p-8">
                            <p className="mb-3 font-medium text-ink">This repository is empty.</p>
                            <pre className="mx-auto inline-block max-w-full overflow-x-auto rounded-md bg-sunken p-4 text-left text-xs">{`git init
git add .
git commit -m "Initial commit"
git branch -M ${branch}
git remote add origin ${cloneUrl}
git push -u origin ${branch}`}</pre>
                        </section>
                    ) : (
                        <>
                            <section>
                                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                                    <h2 className="text-sm font-semibold">Latest commits</h2>
                                    <Link
                                        href={`/${owner.username}/${repository.name}/tree/${branch}`}
                                        className="inline-flex min-h-9 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                                    >
                                        Browse files · <span className="font-mono">{branch}</span>
                                    </Link>
                                </div>
                                <CommitTable
                                    commits={snapshot.commits}
                                    owner={owner.username}
                                    repository={repository.name}
                                />
                            </section>

                            {snapshot.readme && (
                                <section className="rounded-lg border border-line bg-panel p-4 sm:p-6">
                                    <div className="md" dangerouslySetInnerHTML={{ __html: snapshot.readme }} />
                                </section>
                            )}
                        </>
                    )}
                </div>

                <aside className="space-y-4 text-sm">
                    <section className="rounded-lg border border-line bg-panel p-4">
                        <h2 className="mb-2 text-sm font-semibold">About</h2>
                        {repository.description ? (
                            <p className="text-pretty text-muted">{repository.description}</p>
                        ) : (
                            <p className="text-faint">No description provided.</p>
                        )}
                        {topics.length > 0 && (
                            <div className="mt-3 flex flex-wrap gap-1.5">
                                {topics.map((topic) => (
                                    <span
                                        key={topic}
                                        className="rounded-full bg-accent-soft px-2 py-0.5 text-xs font-medium text-accent"
                                    >
                                        {topic}
                                    </span>
                                ))}
                            </div>
                        )}
                        <dl className="mt-4 space-y-2 border-t border-line pt-3">
                            <div className="flex items-center justify-between gap-2">
                                <dt className="text-muted">Branches</dt>
                                <dd className="font-medium tabular-nums">{snapshot.branches.length}</dd>
                            </div>
                            <div className="flex items-center justify-between gap-2">
                                <dt className="text-muted">Tags</dt>
                                <dd className="font-medium tabular-nums">{snapshot.tags.length}</dd>
                            </div>
                            <div className="flex items-center justify-between gap-2">
                                <dt className="text-muted">Default branch</dt>
                                <dd className="font-mono text-xs">{branch}</dd>
                            </div>
                        </dl>
                    </section>

                    <section className="rounded-lg border border-line bg-panel p-4">
                        <h2 className="mb-2 text-sm font-semibold">Quick links</h2>
                        <ul className="space-y-1.5">
                            <li>
                                <Link
                                    href={`/${owner.username}/${repository.name}/issues`}
                                    className="text-muted hover:text-ink hover:underline"
                                >
                                    Issues
                                </Link>
                            </li>
                            <li>
                                <Link
                                    href={`/${owner.username}/${repository.name}/pulls`}
                                    className="text-muted hover:text-ink hover:underline"
                                >
                                    Pull requests
                                </Link>
                            </li>
                            <li>
                                <Link
                                    href={`/${owner.username}/${repository.name}/releases`}
                                    className="text-muted hover:text-ink hover:underline"
                                >
                                    Releases
                                </Link>
                            </li>
                            <li>
                                <Link
                                    href={`/${owner.username}/${repository.name}/actions`}
                                    className="text-muted hover:text-ink hover:underline"
                                >
                                    Actions
                                </Link>
                            </li>
                        </ul>
                    </section>
                </aside>
            </div>
        </AppLayout>
    );
}
