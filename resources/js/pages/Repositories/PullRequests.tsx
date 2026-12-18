import { Head, Link, router } from '@inertiajs/react';

import { SecondaryButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, PullRequestRow, Repository, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    filters: { state: 'open' | 'closed' | 'merged' | null; page: number };
    pulls: PullRequestRow[];
    has_more: boolean;
    open_count: number;
    closed_count: number;
    can_admin: boolean;
}

const stateStyles: Record<PullRequestRow['state'], string> = {
    open: 'bg-ok',
    merged: 'bg-info',
    closed: 'bg-faint',
};

export default function PullRequests({ repository, owner, filters, pulls, has_more, open_count, closed_count }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const state = filters.state ?? 'open';

    function browse(changes: { state?: 'open' | 'closed'; page?: number }) {
        const next = { state, page: filters.page, ...changes };
        const params = new URLSearchParams();
        params.set('state', next.state);
        if (next.page > 1) params.set('page', String(next.page));
        router.get(`${base}/pulls?${params.toString()}`, {}, { preserveState: true, preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Pull requests · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" />

            <div className="mb-4 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <div className="flex w-fit shrink-0 rounded-md border border-line bg-panel p-0.5">
                    <button
                        type="button"
                        onClick={() => browse({ state: 'open' })}
                        aria-pressed={state === 'open'}
                        className={`inline-flex min-h-9 items-center gap-1.5 rounded px-3 text-sm transition-colors ${
                            state === 'open' ? 'bg-sunken font-medium text-ink' : 'text-muted hover:text-ink'
                        }`}
                    >
                        Open <span className="text-muted tabular-nums">{open_count}</span>
                    </button>
                    <button
                        type="button"
                        onClick={() => browse({ state: 'closed' })}
                        aria-pressed={state === 'closed'}
                        className={`inline-flex min-h-9 items-center gap-1.5 rounded px-3 text-sm transition-colors ${
                            state === 'closed' ? 'bg-sunken font-medium text-ink' : 'text-muted hover:text-ink'
                        }`}
                    >
                        Closed <span className="text-muted tabular-nums">{closed_count}</span>
                    </button>
                </div>
                <Link
                    href={`${base}/pulls/new`}
                    className="inline-flex min-h-10 items-center justify-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                >
                    New pull request
                </Link>
            </div>

            <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel">
                {pulls.map((pull) => (
                    <li key={pull.number} className="flex gap-3 px-4 py-3.5 transition-colors hover:bg-sunken/60">
                        <span
                            title={pull.state}
                            className={`mt-1.5 size-2.5 shrink-0 rounded-full ${stateStyles[pull.state]}`}
                        />
                        <div className="min-w-0 flex-1">
                            <Link
                                href={`${base}/pulls/${pull.number}`}
                                className="font-medium text-ink hover:text-accent hover:underline"
                            >
                                {pull.title}
                            </Link>
                            <p className="mt-1 text-xs text-muted">
                                #{pull.number} opened by{' '}
                                <Link
                                    href={`/users/${pull.author.username}`}
                                    className="hover:text-ink hover:underline"
                                >
                                    {pull.author.username}
                                </Link>{' '}
                                · <span className="font-mono">{pull.source_branch}</span> →{' '}
                                <span className="font-mono">{pull.target_branch}</span> · updated{' '}
                                {formatDateTime(pull.updated_at)} · {pull.comment_count}{' '}
                                {pull.comment_count === 1 ? 'comment' : 'comments'}
                            </p>
                        </div>
                    </li>
                ))}
                {pulls.length === 0 && (
                    <li className="px-4 py-10 text-center text-sm text-muted">No {state} pull requests.</li>
                )}
            </ul>

            {(filters.page > 1 || has_more) && (
                <div className="mt-4 flex justify-between">
                    <SecondaryButton disabled={filters.page <= 1} onClick={() => browse({ page: filters.page - 1 })}>
                        Previous
                    </SecondaryButton>
                    <SecondaryButton disabled={!has_more} onClick={() => browse({ page: filters.page + 1 })}>
                        Next
                    </SecondaryButton>
                </div>
            )}
        </AppLayout>
    );
}
