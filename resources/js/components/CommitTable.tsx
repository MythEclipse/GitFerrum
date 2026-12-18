import { Link } from '@inertiajs/react';

import { Commit, formatDate } from '../types';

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
        return <p className="text-sm text-muted">No commits yet.</p>;
    }

    return (
        <div className="overflow-hidden rounded-lg border border-line bg-panel">
            <ul className="divide-y divide-line">
                {commits.map((commit) => (
                    <li
                        key={commit.id}
                        className="flex items-start justify-between gap-3 px-4 py-3 transition-colors hover:bg-sunken/60 sm:items-center sm:gap-4"
                    >
                        <div className="min-w-0 flex-1">
                            <Link
                                href={`/${owner}/${repository}/commit/${commit.id}`}
                                className="line-clamp-2 font-medium break-words text-ink hover:text-accent hover:underline sm:truncate"
                            >
                                {commit.title}
                            </Link>
                            <span className="mt-0.5 block text-xs text-muted">
                                {commit.author.name} · {formatDate(commit.author.time)}
                            </span>
                        </div>
                        <Link
                            href={`/${owner}/${repository}/commit/${commit.id}`}
                            className="shrink-0 rounded border border-line px-2 py-0.5 font-mono text-xs text-muted transition-colors hover:border-line-strong hover:text-ink"
                        >
                            {commit.short_id}
                        </Link>
                    </li>
                ))}
            </ul>
        </div>
    );
}
