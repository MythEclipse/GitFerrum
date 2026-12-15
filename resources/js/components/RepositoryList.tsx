import { Link } from '@inertiajs/react';

import { Repository, formatDate } from '../types';

export default function RepositoryList({ repositories, owner }: { repositories: Repository[]; owner: string }) {
    if (repositories.length === 0) {
        return <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No repositories yet.</p>;
    }

    return (
        <ul className="divide-y divide-[#e3e3e0] rounded-lg border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
            {repositories.map((repository) => (
                <li key={repository.id} className="flex items-center justify-between gap-4 px-4 py-3">
                    <div className="min-w-0">
                        <div className="flex items-center gap-2">
                            <Link
                                href={`/${owner}/${repository.name}`}
                                className="truncate font-medium hover:underline"
                            >
                                {repository.name}
                            </Link>
                            <span className="rounded-full border border-[#e3e3e0] px-2 py-0.5 text-xs text-[#706f6c] dark:border-[#3E3E3A] dark:text-[#A1A09A]">
                                {repository.visibility}
                            </span>
                            {repository.archived_at && (
                                <span className="rounded-full border border-amber-200 bg-amber-50 px-2 py-0.5 text-xs text-amber-800 dark:border-amber-900 dark:bg-amber-950 dark:text-amber-200">
                                    archived
                                </span>
                            )}
                        </div>
                        {repository.description && (
                            <p className="truncate text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                {repository.description}
                            </p>
                        )}
                    </div>
                    <span className="shrink-0 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                        Updated {formatDate(repository.updated_at)}
                    </span>
                </li>
            ))}
        </ul>
    );
}
