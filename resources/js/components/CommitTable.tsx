import { Link } from '@inertiajs/react';

import { Commit, formatDate } from '../types';
import { Avatar, EmptyState } from './Form';

export default function CommitTable({
    commits,
    owner,
    repository,
}: {
    commits: Commit[];
    owner: string;
    repository: string;
}) {
    if (commits.length === 0) {
        return (
            <EmptyState
                icon={
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.5"
                        className="size-8"
                    >
                        <circle cx="12" cy="12" r="3" />
                        <path d="M12 3v6M12 15v6" strokeLinecap="round" />
                    </svg>
                }
                title="No commits yet."
            />
        );
    }

    return (
        <div className="gf-card overflow-hidden">
            <ul className="divide-y divide-line">
                {commits.map((commit) => (
                    <li
                        key={commit.id}
                        className="flex items-start justify-between gap-3 px-4 py-2 transition-colors hover:bg-panel-hover sm:items-center sm:gap-4"
                    >
                        <div className="flex min-w-0 flex-1 items-start gap-2.5 sm:items-center">
                            <Avatar name={commit.author.name} size="sm" />
                            <div className="min-w-0 flex-1">
                                <Link
                                    href={`/${owner}/${repository}/commit/${commit.id}`}
                                    className="flex min-h-10 min-w-0 items-center font-medium text-ink transition-colors hover:text-accent hover:underline"
                                >
                                    <span className="line-clamp-2 min-w-0 break-words sm:truncate">{commit.title}</span>
                                </Link>
                                <span className="mt-0.5 block text-xs text-muted">
                                    {commit.author.name} ·{' '}
                                    <span className="gf-tabular">{formatDate(commit.author.time)}</span>
                                </span>
                            </div>
                        </div>
                        <Link
                            href={`/${owner}/${repository}/commit/${commit.id}`}
                            className="inline-flex min-h-10 shrink-0 items-center rounded-md border border-line bg-sunken px-2.5 font-mono text-xs text-muted transition-colors hover:border-line-strong hover:bg-panel-hover hover:text-ink"
                        >
                            {commit.short_id}
                        </Link>
                    </li>
                ))}
            </ul>
        </div>
    );
}
