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
        return <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No commits yet.</p>;
    }

    return (
        <div className="overflow-hidden rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
            <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                {commits.map((commit) => (
                    <li key={commit.id} className="flex items-center justify-between gap-4 px-4 py-3">
                        <div className="min-w-0">
                            <Link
                                href={`/${owner}/${repository}/commit/${commit.id}`}
                                className="block truncate font-medium hover:underline"
                            >
                                {commit.title}
                            </Link>
                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                {commit.author.name} · {formatDate(commit.author.time)}
                            </span>
                        </div>
                        <Link
                            href={`/${owner}/${repository}/commit/${commit.id}`}
                            className="shrink-0 rounded border border-[#e3e3e0] px-2 py-0.5 font-mono text-xs text-[#706f6c] hover:underline dark:border-[#3E3E3A] dark:text-[#A1A09A]"
                        >
                            {commit.short_id}
                        </Link>
                    </li>
                ))}
            </ul>
        </div>
    );
}
