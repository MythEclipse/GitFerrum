import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import {
    ActionSelect,
    ActionButton,
    Avatar,
    Badge,
    Card,
    EmptyState,
    PageHeader,
    SecondaryButton,
    buttonClass,
    inputClass,
} from '../../components/Form';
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
        return actions.get(`${base}/issues?${params.toString()}`, {}, { preserveState: true, preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Issues · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" canAdmin={false} />

            <PageHeader
                eyebrow="Issues"
                title="Issues"
                description={
                    <span className="gf-tabular">
                        {open_count} open · {closed_count} closed
                    </span>
                }
                actions={
                    <>
                        <Link href={`${base}/labels`} className={buttonClass('secondary', 'sm')}>
                            Labels
                        </Link>
                        <Link href={`${base}/milestones`} className={buttonClass('secondary', 'sm')}>
                            Milestones
                        </Link>
                        <Link href={`${base}/issues/new`} className={buttonClass('primary')}>
                            New issue
                        </Link>
                    </>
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

                <div className="flex flex-wrap gap-2">
                    <ActionSelect
                        pendingLabel="Loading issues…"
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
                    </ActionSelect>
                    <ActionSelect
                        pendingLabel="Loading issues…"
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
                    </ActionSelect>
                </div>
            </Card>

            {issues.length === 0 ? (
                <EmptyState
                    title={`No ${state} issues match these filters.`}
                    description="Try a different label or assignee, or open a new issue."
                    action={
                        <Link href={`${base}/issues/new`} className={buttonClass('primary', 'sm')}>
                            New issue
                        </Link>
                    }
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {issues.map((issue) => (
                        <li
                            key={issue.number}
                            className="flex gap-3 px-4 py-3.5 transition-colors hover:bg-panel-hover"
                        >
                            <Avatar
                                name={issue.author.name || issue.author.username}
                                src={issue.author.avatar_url}
                                size="sm"
                                className="mt-0.5"
                            />
                            <div className="min-w-0 flex-1">
                                <div className="flex flex-wrap items-center gap-2">
                                    <Badge tone={issue.state === 'open' ? 'ok' : 'neutral'}>{issue.state}</Badge>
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
                                <p className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted">
                                    <span className="gf-tabular">#{issue.number}</span>
                                    <span>
                                        opened by{' '}
                                        <Link
                                            href={`/users/${issue.author.username}`}
                                            className="hover:text-ink hover:underline"
                                        >
                                            {issue.author.username}
                                        </Link>
                                    </span>
                                    <span aria-hidden="true">·</span>
                                    <span>
                                        updated <span className="gf-tabular">{formatDateTime(issue.updated_at)}</span>
                                    </span>
                                    <span aria-hidden="true">·</span>
                                    <span className="inline-flex items-center gap-1">
                                        <CommentIcon />
                                        <span className="gf-tabular">{issue.comment_count}</span>
                                        <span className="sr-only">
                                            {issue.comment_count === 1 ? 'comment' : 'comments'}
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
