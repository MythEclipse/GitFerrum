import { Link, router } from '@inertiajs/react';

import { Commit, Directory, Node, formatDate } from '../types';

interface Props {
    owner: string;
    repository: string;
    branch: string;
    branches: string[];
    directory: Directory;
    commit: Commit | null;
    canWrite: boolean;
    /** Render the branch selector + last-commit bar above the rows (repo home page). */
    header?: boolean;
}

function Icon({ kind }: { kind: Node['kind'] }) {
    if (kind === 'directory') {
        return (
            <svg
                viewBox="0 0 24 24"
                aria-hidden
                className="size-4 shrink-0 text-muted"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
            >
                <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />
            </svg>
        );
    }
    if (kind === 'symlink') {
        return (
            <svg
                viewBox="0 0 24 24"
                aria-hidden
                className="size-4 shrink-0 text-muted"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
            >
                <path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1" />
                <path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1" />
            </svg>
        );
    }
    if (kind === 'submodule') {
        return (
            <svg
                viewBox="0 0 24 24"
                aria-hidden
                className="size-4 shrink-0 text-muted"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
            >
                <rect x="4" y="4" width="16" height="16" rx="2" />
                <path d="M9 12h6M12 9v6" />
            </svg>
        );
    }

    return (
        <svg
            viewBox="0 0 24 24"
            aria-hidden
            className="size-4 shrink-0 text-muted"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
        >
            <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z" />
            <path d="M14 3v5h5" />
        </svg>
    );
}

/** The branch selector, last-commit bar, and entry rows of a directory (GitHub-style file list). */
export default function FileList({
    owner,
    repository,
    branch,
    branches,
    directory,
    commit,
    canWrite,
    header = true,
}: Props) {
    const base = `/${owner}/${repository}`;
    const path = directory.path;
    const newFileHref = path ? `${base}/new/${branch}/${path}` : `${base}/new/${branch}`;

    function switchBranch(next: string) {
        router.visit(`${base}/tree/${encodeURIComponent(next)}/${path}`);
    }

    return (
        <div className="overflow-hidden rounded-lg border border-line bg-panel">
            {header && (
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-sunken/50 px-3 py-2">
                    <div className="flex min-w-0 flex-1 items-center gap-2">
                        <select
                            aria-label="Branch"
                            value={branch}
                            onChange={(event) => switchBranch(event.target.value)}
                            className="min-h-8 max-w-48 rounded-md border border-line bg-panel px-2 text-xs font-medium text-ink outline-none focus:border-accent"
                        >
                            {!branches.includes(branch) && <option value={branch}>{branch}</option>}
                            {branches.map((name) => (
                                <option key={name} value={name}>
                                    {name}
                                </option>
                            ))}
                        </select>
                        {commit && (
                            <span className="min-w-0 truncate text-xs text-muted">
                                <Link
                                    href={`${base}/commit/${commit.id}`}
                                    className="font-mono hover:text-ink hover:underline"
                                >
                                    {commit.short_id}
                                </Link>{' '}
                                · {commit.title}
                            </span>
                        )}
                    </div>
                    {canWrite && (
                        <Link
                            href={newFileHref}
                            className="inline-flex min-h-8 shrink-0 items-center rounded-md border border-line bg-panel px-2.5 text-xs font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                        >
                            Add file
                        </Link>
                    )}
                </div>
            )}

            {directory.entries.length === 0 ? (
                <p className="px-4 py-8 text-center text-sm text-muted">
                    {canWrite ? (
                        <>
                            This directory is empty.{' '}
                            <Link href={newFileHref} className="font-medium text-accent hover:underline">
                                Add a file
                            </Link>
                            .
                        </>
                    ) : (
                        'This directory is empty.'
                    )}
                </p>
            ) : (
                <ul className="divide-y divide-line">
                    {directory.entries.map((entry) => (
                        <li key={entry.path}>
                            <Link
                                href={`${base}/tree/${branch}/${entry.path}`}
                                className="flex items-center gap-2.5 px-3 py-2 text-sm transition-colors hover:bg-sunken/60"
                            >
                                <Icon kind={entry.kind} />
                                <span className="min-w-0 flex-1 truncate font-mono text-ink">
                                    {entry.name}
                                    {entry.kind === 'directory' ? '/' : ''}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}

            {header && commit && (
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-line bg-sunken/30 px-3 py-2 text-xs text-muted">
                    <span className="min-w-0 truncate">
                        <Link href={`${base}/commit/${commit.id}`} className="hover:text-ink hover:underline">
                            {commit.author.name} · {formatDate(commit.author.time)}
                        </Link>
                    </span>
                    <Link href={`${base}/commits/${branch}`} className="shrink-0 hover:text-ink hover:underline">
                        Commit history
                    </Link>
                </div>
            )}
        </div>
    );
}
