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
    open: 'bg-emerald-500',
    merged: 'bg-purple-500',
    closed: 'bg-[#706f6c] dark:bg-[#A1A09A]',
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

    const tabClass = (active: boolean) =>
        `rounded-t-md border border-b-0 px-3 py-1.5 text-sm ${
            active
                ? 'border-[#e3e3e0] bg-white font-medium dark:border-[#3E3E3A] dark:bg-[#161615]'
                : 'border-transparent text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white'
        }`;

    return (
        <AppLayout wide>
            <Head title={`Pull requests · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" />

            <div className="mb-4 flex items-center justify-between">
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
                <Link
                    href={`${base}/pulls/new`}
                    className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-sm font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                >
                    New pull request
                </Link>
            </div>

            <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                {pulls.map((pull) => (
                    <li key={pull.number} className="flex gap-3 px-4 py-3">
                        <span
                            title={pull.state}
                            className={`mt-1.5 h-2.5 w-2.5 shrink-0 rounded-full ${stateStyles[pull.state]}`}
                        />
                        <div className="min-w-0 flex-1">
                            <Link href={`${base}/pulls/${pull.number}`} className="font-medium hover:underline">
                                {pull.title}
                            </Link>
                            <p className="mt-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                #{pull.number} opened by{' '}
                                <Link href={`/users/${pull.author.username}`} className="hover:underline">
                                    {pull.author.username}
                                </Link>{' '}
                                · {pull.source_branch} → {pull.target_branch} · updated{' '}
                                {formatDateTime(pull.updated_at)} · {pull.comment_count}{' '}
                                {pull.comment_count === 1 ? 'comment' : 'comments'}
                            </p>
                        </div>
                    </li>
                ))}
                {pulls.length === 0 && (
                    <li className="px-4 py-8 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        No {state} pull requests.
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
