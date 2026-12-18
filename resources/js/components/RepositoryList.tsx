import { Link } from '@inertiajs/react';

import { Repository, formatDate } from '../types';

export default function RepositoryList({ repositories, owner }: { repositories: Repository[]; owner: string }) {
    if (repositories.length === 0) {
        return (
            <div className="rounded-lg border border-dashed border-line px-4 py-10 text-center">
                <p className="text-sm font-medium text-ink">No repositories yet.</p>
                <p className="mt-1 text-sm text-muted">Create one to start pushing commits.</p>
                <Link
                    href="/repositories/create"
                    className="mt-4 inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                >
                    New repository
                </Link>
            </div>
        );
    }

    return (
        <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel">
            {repositories.map((repository) => (
                <li
                    key={repository.id}
                    className="flex flex-wrap items-start justify-between gap-x-4 gap-y-1 px-4 py-3.5 transition-colors hover:bg-sunken/60 sm:items-center"
                >
                    <div className="min-w-0 flex-1">
                        <div className="flex flex-wrap items-center gap-2">
                            <Link
                                href={`/${owner}/${repository.name}`}
                                className="truncate font-medium text-ink hover:text-accent hover:underline"
                            >
                                {repository.name}
                            </Link>
                            <span className="rounded-full border border-line px-2 py-0.5 text-xs text-muted">
                                {repository.visibility}
                            </span>
                            {repository.archived_at && (
                                <span className="rounded-full border border-warn/30 bg-warn-soft px-2 py-0.5 text-xs font-medium text-warn">
                                    archived
                                </span>
                            )}
                        </div>
                        {repository.description && (
                            <p className="mt-1 truncate text-sm text-muted">{repository.description}</p>
                        )}
                    </div>
                    <span className="shrink-0 text-xs text-faint">Updated {formatDate(repository.updated_at)}</span>
                </li>
            ))}
        </ul>
    );
}
