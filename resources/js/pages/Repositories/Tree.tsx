import { Head, Link, router } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Commit, Profile, Repository, SharedProps, TreeContent, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    reference: string;
    path: string;
    commit: Commit | null;
    branches: string[];
    content: TreeContent;
    can_write: boolean;
    can_admin: boolean;
}

export default function RepositoryTree({
    repository,
    owner,
    reference,
    path,
    commit,
    branches,
    content,
    can_admin,
}: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const segments = path ? path.split('/') : [];
    const trail = segments.map((segment, index) => ({
        name: segment,
        path: segments.slice(0, index + 1).join('/'),
    }));

    return (
        <AppLayout wide>
            <Head title={`${owner.username}/${repository.name} at ${reference}`} />
            <RepoHeader owner={owner.username} repository={repository} active="code" canAdmin={can_admin} />

            <div className="mb-4 flex flex-wrap items-center gap-2 text-sm sm:gap-3">
                <select
                    aria-label="Branch"
                    className="min-h-9 rounded-md border border-line bg-panel px-2.5 text-sm text-ink outline-none focus:border-accent"
                    value={reference}
                    onChange={(event) => router.visit(`${base}/tree/${encodeURIComponent(event.target.value)}/${path}`)}
                >
                    {!branches.includes(reference) && <option value={reference}>{reference}</option>}
                    {branches.map((branch) => (
                        <option key={branch} value={branch}>
                            {branch}
                        </option>
                    ))}
                </select>
                <nav
                    aria-label="Breadcrumb"
                    className="gf-scroll flex min-w-0 items-center gap-1 font-mono text-xs text-muted sm:text-sm"
                >
                    <Link href={`${base}/tree/${reference}`} className="shrink-0 hover:text-ink hover:underline">
                        {repository.name}
                    </Link>
                    {trail.map((item) => (
                        <span key={item.path} className="flex shrink-0 items-center gap-1">
                            <span className="text-faint">/</span>
                            <Link
                                href={`${base}/tree/${reference}/${item.path}`}
                                className="hover:text-ink hover:underline"
                            >
                                {item.name}
                            </Link>
                        </span>
                    ))}
                </nav>
                <Link
                    href={`${base}/commits/${reference}${path ? `/${path}` : ''}`}
                    className="ml-auto inline-flex min-h-9 shrink-0 items-center rounded-md px-2 text-muted hover:bg-sunken hover:text-ink"
                >
                    History
                </Link>
            </div>

            {content.type === 'directory' ? (
                <div className="overflow-hidden rounded-lg border border-line bg-panel">
                    {content.directory.entries.length === 0 ? (
                        <p className="px-4 py-8 text-center text-sm text-muted">Empty directory.</p>
                    ) : (
                        <ul className="divide-y divide-line">
                            {content.directory.entries.map((entry) => (
                                <li
                                    key={entry.path}
                                    className="flex items-center gap-3 px-4 py-2.5 text-sm transition-colors hover:bg-sunken/60"
                                >
                                    <span aria-hidden className="shrink-0 text-muted">
                                        {entry.kind === 'directory' ? (
                                            <svg
                                                viewBox="0 0 24 24"
                                                className="size-4"
                                                fill="none"
                                                stroke="currentColor"
                                                strokeWidth="1.8"
                                            >
                                                <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />
                                            </svg>
                                        ) : (
                                            <svg
                                                viewBox="0 0 24 24"
                                                className="size-4"
                                                fill="none"
                                                stroke="currentColor"
                                                strokeWidth="1.8"
                                            >
                                                <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8Z" />
                                                <path d="M14 3v5h5" />
                                            </svg>
                                        )}
                                    </span>
                                    <Link
                                        href={`${base}/tree/${reference}/${entry.path}`}
                                        className="min-w-0 truncate font-mono text-ink hover:text-accent hover:underline"
                                    >
                                        {entry.name}
                                        {entry.kind === 'directory' ? '/' : ''}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            ) : (
                <div className="overflow-hidden rounded-lg border border-line bg-panel">
                    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-sunken/60 px-4 py-2 text-xs">
                        <span className="min-w-0 truncate font-mono text-muted">
                            {content.file.name} · {content.file.size.toLocaleString()} bytes
                        </span>
                        <span className="flex shrink-0 gap-3">
                            <Link
                                href={`${base}/blame/${reference}/${content.file.path}`}
                                className="text-muted hover:text-ink hover:underline"
                            >
                                Blame
                            </Link>
                            <Link
                                href={`${base}/commits/${reference}/${content.file.path}`}
                                className="text-muted hover:text-ink hover:underline"
                            >
                                History
                            </Link>
                            <a
                                href={`${base}/raw/${reference}/${content.file.path}`}
                                className="text-muted hover:text-ink hover:underline"
                            >
                                Raw
                            </a>
                        </span>
                    </div>
                    {content.file.binary ? (
                        <p className="px-4 py-8 text-center text-sm text-muted">
                            Binary file —{' '}
                            <a
                                href={`${base}/raw/${reference}/${content.file.path}`}
                                className="font-medium text-accent underline"
                            >
                                download it
                            </a>
                            .
                        </p>
                    ) : content.file.truncated ? (
                        <p className="px-4 py-8 text-center text-sm text-muted">
                            This file is too large to display —{' '}
                            <a
                                href={`${base}/raw/${reference}/${content.file.path}`}
                                className="font-medium text-accent underline"
                            >
                                download it
                            </a>
                            .
                        </p>
                    ) : (
                        <pre className="overflow-x-auto text-xs leading-5">
                            <code>
                                {content.file.content.split('\n').map((line, index) => (
                                    <div key={index} className="flex">
                                        <span className="w-11 shrink-0 border-r border-line bg-sunken/40 pr-2 text-right text-faint select-none tabular-nums">
                                            {index + 1}
                                        </span>
                                        <span className="px-3 whitespace-pre">{line}</span>
                                    </div>
                                ))}
                            </code>
                        </pre>
                    )}
                </div>
            )}

            {commit && (
                <div className="mt-4 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted">
                    <span>{commit.author.name}</span>
                    <span aria-hidden>·</span>
                    <Link href={`${base}/commit/${commit.id}`} className="font-mono hover:text-ink hover:underline">
                        {commit.short_id}
                    </Link>
                    <span aria-hidden>·</span>
                    <span className="min-w-0">{commit.title}</span>
                </div>
            )}
        </AppLayout>
    );
}
