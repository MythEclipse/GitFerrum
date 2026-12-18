import { Head, Link, router } from '@inertiajs/react';

import { SecondaryButton, inputClass } from '../../components/Form';
import LabelPill from '../../components/LabelPill';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import {
    IssueFilters,
    IssueRow,
    LabelChip,
    Profile,
    Repository,
    SharedProps,
    UserChip,
    formatDateTime,
    useShared,
} from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    filters: IssueFilters;
    issues: IssueRow[];
    has_more: boolean;
    open_count: number;
    closed_count: number;
    labels: LabelChip[];
    assignees: UserChip[];
    can_admin: boolean;
}

export default function Issues({
    repository,
    owner,
    filters,
    issues,
    has_more,
    open_count,
    closed_count,
    labels,
    assignees,
}: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const state = filters.state ?? 'open';

    function browse(changes: Partial<IssueFilters>) {
        const next = { ...filters, state, ...changes };
        const params = new URLSearchParams();
        params.set('state', next.state ?? 'open');
        if (next.label !== null) params.set('label', String(next.label));
        if (next.assignee !== null) params.set('assignee', String(next.assignee));
        if (next.page > 1) params.set('page', String(next.page));
        router.get(`${base}/issues?${params.toString()}`, {}, { preserveState: true, preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Issues · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" canAdmin={false} />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-1 text-sm">
                    <Link
                        href={`${base}/labels`}
                        className="inline-flex min-h-9 items-center rounded-md px-2.5 text-muted transition-colors hover:bg-sunken hover:text-ink"
                    >
                        Labels
                    </Link>
                    <Link
                        href={`${base}/milestones`}
                        className="inline-flex min-h-9 items-center rounded-md px-2.5 text-muted transition-colors hover:bg-sunken hover:text-ink"
                    >
                        Milestones
                    </Link>
                </div>
                <Link
                    href={`${base}/issues/new`}
                    className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                >
                    New issue
                </Link>
            </div>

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

                <div className="flex flex-wrap gap-2">
                    <select
                        aria-label="Filter by label"
                        className={`${inputClass} w-auto min-w-32 flex-1 sm:flex-none`}
                        value={filters.label ?? ''}
                        onChange={(event) => browse({ label: event.target.value ? Number(event.target.value) : null })}
                    >
                        <option value="">All labels</option>
                        {labels.map((label) => (
                            <option key={label.id} value={label.id}>
                                {label.name}
                            </option>
                        ))}
                    </select>
                    <select
                        aria-label="Filter by assignee"
                        className={`${inputClass} w-auto min-w-32 flex-1 sm:flex-none`}
                        value={filters.assignee ?? ''}
                        onChange={(event) =>
                            browse({ assignee: event.target.value ? Number(event.target.value) : null })
                        }
                    >
                        <option value="">Anyone</option>
                        {assignees.map((user) => (
                            <option key={user.id} value={user.id}>
                                {user.username}
                            </option>
                        ))}
                    </select>
                </div>
            </div>

            <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel">
                {issues.map((issue) => (
                    <li key={issue.number} className="flex gap-3 px-4 py-3.5 transition-colors hover:bg-sunken/60">
                        <span
                            title={issue.state}
                            className={`mt-1.5 size-2.5 shrink-0 rounded-full ${issue.state === 'open' ? 'bg-ok' : 'bg-faint'}`}
                        />
                        <div className="min-w-0 flex-1">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link
                                    href={`${base}/issues/${issue.number}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {issue.title}
                                </Link>
                                {issue.labels.map((label) => (
                                    <LabelPill key={label.id} label={label} />
                                ))}
                            </div>
                            <p className="mt-1 text-xs text-muted">
                                #{issue.number} opened by{' '}
                                <Link
                                    href={`/users/${issue.author.username}`}
                                    className="hover:text-ink hover:underline"
                                >
                                    {issue.author.username}
                                </Link>{' '}
                                · updated {formatDateTime(issue.updated_at)} · {issue.comment_count}{' '}
                                {issue.comment_count === 1 ? 'comment' : 'comments'}
                            </p>
                        </div>
                    </li>
                ))}
                {issues.length === 0 && (
                    <li className="px-4 py-10 text-center text-sm text-muted">
                        No {state} issues match these filters.
                    </li>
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
