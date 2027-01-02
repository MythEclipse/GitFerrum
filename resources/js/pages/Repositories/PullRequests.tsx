import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import {
    ActionButton,
    Avatar,
    Badge,
    Card,
    EmptyState,
    PageHeader,
    SecondaryButton,
    buttonClass,
} from '../../components/Form';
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

const stateTone: Record<PullRequestRow['state'], 'ok' | 'info' | 'neutral'> = {
    open: 'ok',
    merged: 'info',
    closed: 'neutral',
};

function CommentIcon() {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            className="size-3.5"
        >
            <path
                d="M4 5.5A1.5 1.5 0 0 1 5.5 4h9A1.5 1.5 0 0 1 16 5.5v5A1.5 1.5 0 0 1 14.5 12H9l-3 2.5V12h-.5A1.5 1.5 0 0 1 4 10.5v-5Z"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export default function PullRequests({ repository, owner, filters, pulls, has_more, open_count, closed_count }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const state = filters.state ?? 'open';

    function browse(changes: { state?: 'open' | 'closed'; page?: number }) {
        const next = { state, page: filters.page, ...changes };
        const params = new URLSearchParams();
        params.set('state', next.state);
        if (next.page > 1) params.set('page', String(next.page));
        return actions.get(`${base}/pulls?${params.toString()}`, {}, { preserveState: true, preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Pull requests · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" />

            <PageHeader
                eyebrow="Pull requests"
                title="Pull requests"
                description={
                    <span className="gf-tabular">
                        {open_count} open · {closed_count} closed
                    </span>
                }
                actions={
                    <Link href={`${base}/pulls/new`} className={buttonClass('primary')}>
                        New pull request
                    </Link>
                }
            />

            <Card className="mb-4 flex flex-col gap-3 p-3 sm:flex-row sm:items-center sm:justify-between">
                <div className="flex w-fit shrink-0 gap-0.5 rounded-md border border-line bg-sunken p-0.5">
                    <ActionButton
                        type="button"
                        onClick={() => browse({ state: 'open' })}
                        aria-pressed={state === 'open'}
                        className={`inline-flex min-h-10 items-center gap-1.5 rounded px-3 text-sm transition-colors ${
                            state === 'open' ? 'bg-panel font-medium text-ink shadow-card' : 'text-muted hover:text-ink'
                        }`}
                    >
                        Open <span className="gf-tabular text-muted">{open_count}</span>
                    </ActionButton>
                    <ActionButton
                        type="button"
                        onClick={() => browse({ state: 'closed' })}
                        aria-pressed={state === 'closed'}
                        className={`inline-flex min-h-10 items-center gap-1.5 rounded px-3 text-sm transition-colors ${
                            state === 'closed'
                                ? 'bg-panel font-medium text-ink shadow-card'
                                : 'text-muted hover:text-ink'
                        }`}
                    >
                        Closed <span className="gf-tabular text-muted">{closed_count}</span>
                    </ActionButton>
                </div>
            </Card>

            {pulls.length === 0 ? (
                <EmptyState
                    title={`No ${state} pull requests.`}
                    description="Open a pull request to compare two branches."
                    action={
                        <Link href={`${base}/pulls/new`} className={buttonClass('primary', 'sm')}>
                            New pull request
                        </Link>
                    }
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {pulls.map((pull) => (
                        <li key={pull.number} className="flex gap-3 px-4 py-3.5 transition-colors hover:bg-panel-hover">
                            <Avatar
                                name={pull.author.name || pull.author.username}
                                src={pull.author.avatar_url}
                                size="sm"
                                className="mt-0.5"
                            />
                            <div className="min-w-0 flex-1">
                                <div className="flex flex-wrap items-center gap-2">
                                    <Badge tone={stateTone[pull.state]}>{pull.state}</Badge>
                                    <Link
                                        href={`${base}/pulls/${pull.number}`}
                                        className="font-medium text-ink hover:text-accent hover:underline"
                                    >
                                        {pull.title}
                                    </Link>
                                </div>
                                <p className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted">
                                    <span className="gf-tabular">#{pull.number}</span>
                                    <span>
                                        opened by{' '}
                                        <Link
                                            href={`/users/${pull.author.username}`}
                                            className="hover:text-ink hover:underline"
                                        >
                                            {pull.author.username}
                                        </Link>
                                    </span>
                                    <span aria-hidden="true">·</span>
                                    <span className="inline-flex flex-wrap items-center gap-1">
                                        <span className="rounded border border-line bg-sunken px-1.5 font-mono text-xs text-muted">
                                            {pull.source_branch}
                                        </span>
                                        <span aria-hidden="true">→</span>
                                        <span className="rounded border border-line bg-sunken px-1.5 font-mono text-xs text-muted">
                                            {pull.target_branch}
                                        </span>
                                    </span>
                                    <span aria-hidden="true">·</span>
                                    <span>
                                        updated <span className="gf-tabular">{formatDateTime(pull.updated_at)}</span>
                                    </span>
                                    <span aria-hidden="true">·</span>
                                    <span className="inline-flex items-center gap-1">
                                        <CommentIcon />
                                        <span className="gf-tabular">{pull.comment_count}</span>
                                        <span className="sr-only">
                                            {pull.comment_count === 1 ? 'comment' : 'comments'}
                                        </span>
                                    </span>
                                </p>
                            </div>
                        </li>
                    ))}
                </ul>
            )}

            {(filters.page > 1 || has_more) && (
                <div className="mt-4 flex items-center justify-between gap-3">
                    <SecondaryButton disabled={filters.page <= 1} onClick={() => browse({ page: filters.page - 1 })}>
                        Previous
                    </SecondaryButton>
                    <span className="gf-tabular text-xs text-muted">Page {filters.page}</span>
                    <SecondaryButton disabled={!has_more} onClick={() => browse({ page: filters.page + 1 })}>
                        Next
                    </SecondaryButton>
                </div>
            )}
        </AppLayout>
    );
}
