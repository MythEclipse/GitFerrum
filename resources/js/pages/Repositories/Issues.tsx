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

    const tabClass = (active: boolean) =>
        `rounded-t-md border border-b-0 px-3 py-1.5 text-sm ${
            active
                ? 'border-[#e3e3e0] bg-white font-medium dark:border-[#3E3E3A] dark:bg-[#161615]'
                : 'border-transparent text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white'
        }`;

    return (
        <AppLayout wide>
            <Head title={`Issues · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" canAdmin={false} />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-4 text-sm">
                    <Link href={`${base}/labels`} className="text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                        Labels
                    </Link>
                    <Link href={`${base}/milestones`} className="text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                        Milestones
                    </Link>
                </div>
                <Link
                    href={`${base}/issues/new`}
                    className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-sm font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                >
                    New issue
                </Link>
            </div>

            <div className="mb-4 flex flex-wrap items-end gap-4">
                <nav className="flex gap-1">
                    <button
                        type="button"
                        className={tabClass(state === 'open')}
                        onClick={() => browse({ state: 'open' })}
                    >
                        Open <span className="text-[#706f6c] dark:text-[#A1A09A]">{open_count}</span>
                    </button>
                    <button
                        type="button"
                        className={tabClass(state === 'closed')}
                        onClick={() => browse({ state: 'closed' })}
                    >
                        Closed <span className="text-[#706f6c] dark:text-[#A1A09A]">{closed_count}</span>
                    </button>
                </nav>

                <div className="ml-auto flex flex-wrap gap-2">
                    <select
                        aria-label="Filter by label"
                        className={`${inputClass} w-auto`}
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
                        className={`${inputClass} w-auto`}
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

            <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                {issues.map((issue) => (
                    <li key={issue.number} className="flex gap-3 px-4 py-3">
                        <span
                            title={issue.state}
                            className={`mt-1.5 h-2.5 w-2.5 shrink-0 rounded-full ${
                                issue.state === 'open' ? 'bg-emerald-500' : 'bg-[#706f6c] dark:bg-[#A1A09A]'
                            }`}
                        />
                        <div className="min-w-0 flex-1">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link href={`${base}/issues/${issue.number}`} className="font-medium hover:underline">
                                    {issue.title}
                                </Link>
                                {issue.labels.map((label) => (
                                    <LabelPill key={label.id} label={label} />
                                ))}
                            </div>
                            <p className="mt-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                #{issue.number} opened by{' '}
                                <Link href={`/users/${issue.author.username}`} className="hover:underline">
                                    {issue.author.username}
                                </Link>{' '}
                                · updated {formatDateTime(issue.updated_at)} · {issue.comment_count}{' '}
                                {issue.comment_count === 1 ? 'comment' : 'comments'}
                            </p>
                        </div>
                    </li>
                ))}
                {issues.length === 0 && (
                    <li className="px-4 py-8 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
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
