import { Link } from '@inertiajs/react';

import { Repository, formatDate } from '../types';
import { Badge, EmptyState, buttonClass } from './Form';

function RepoMark() {
    return (
        <span
            aria-hidden="true"
            className="mt-0.5 grid size-9 shrink-0 place-items-center rounded-md border border-line bg-sunken text-muted"
        >
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <path d="M4 4.5A1.5 1.5 0 0 1 5.5 3H16v11H5.5A1.5 1.5 0 0 0 4 15.5v-11Z" strokeLinejoin="round" />
                <path d="M4 15.5A1.5 1.5 0 0 0 5.5 17H16" strokeLinecap="round" />
            </svg>
        </span>
    );
}

export default function RepositoryList({ repositories, owner }: { repositories: Repository[]; owner: string }) {
    if (repositories.length === 0) {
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
                        <path d="M5 5.5A2 2 0 0 1 7 3.5h11v13H7a2 2 0 0 0-2 2v-13Z" strokeLinejoin="round" />
                        <path d="M5 18.5a2 2 0 0 0 2 2h11" strokeLinecap="round" />
                    </svg>
                }
                title="No repositories yet."
                description="Create one to start pushing commits."
                action={
                    <Link href="/repositories/create" className={buttonClass('primary')}>
                        New repository
                    </Link>
                }
            />
        );
    }

    return (
        <ul className="gf-card divide-y divide-line overflow-hidden">
            {repositories.map((repository) => (
                <li
                    key={repository.id}
                    className="flex flex-wrap items-start justify-between gap-x-4 gap-y-1.5 px-4 py-3.5 transition-colors hover:bg-panel-hover sm:items-center"
                >
                    <div className="flex min-w-0 flex-1 items-start gap-3">
                        <RepoMark />
                        <div className="min-w-0 flex-1">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link
                                    href={`/${owner}/${repository.name}`}
                                    title={repository.name}
                                    className="truncate font-medium text-ink transition-colors hover:text-accent hover:underline"
                                >
                                    {repository.name}
                                </Link>
                                <Badge tone={repository.visibility === 'public' ? 'info' : 'neutral'}>
                                    <span className="capitalize">{repository.visibility}</span>
                                </Badge>
                                {repository.archived_at && (
                                    <Badge tone="warn">
                                        <span className="capitalize">archived</span>
                                    </Badge>
                                )}
                            </div>
                            {repository.description && (
                                <p className="mt-1 truncate text-sm text-muted">{repository.description}</p>
                            )}
                        </div>
                    </div>
                    <span className="gf-tabular shrink-0 text-xs text-faint">
                        Updated {formatDate(repository.updated_at)}
                    </span>
                </li>
            ))}
        </ul>
    );
}
