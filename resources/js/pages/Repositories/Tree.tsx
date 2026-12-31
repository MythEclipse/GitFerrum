import { Head, Link } from '@inertiajs/react';

import FileList from '../../components/FileList';
import { Avatar, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Commit, Profile, Repository, SharedProps, TreeContent, formatDate, useShared } from '../../types';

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
    can_write,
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
                    className={buttonClass('ghost', 'sm', 'ml-auto shrink-0')}
                >
                    History
                </Link>
            </div>

            {content.type === 'directory' ? (
                <FileList
                    owner={owner.username}
                    repository={repository.name}
                    branch={reference}
                    branches={branches}
                    directory={content.directory}
                    commit={commit}
                    canWrite={can_write}
                />
            ) : (
                <div className="gf-card overflow-hidden">
                    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-sunken/50 px-4 py-2 text-xs">
                        <span title={content.file.name} className="min-w-0 truncate font-mono text-muted">
                            {content.file.name} ·{' '}
                            <span className="gf-tabular">{content.file.size.toLocaleString()} bytes</span>
                        </span>
                        <span className="flex flex-wrap items-center gap-1.5">
                            {can_write && !content.file.binary && !content.file.truncated && (
                                <Link
                                    href={`${base}/edit/${reference}/${content.file.path}`}
                                    className={buttonClass('secondary', 'sm')}
                                >
                                    Edit
                                </Link>
                            )}
                            <Link
                                href={`${base}/blame/${reference}/${content.file.path}`}
                                className={buttonClass('ghost', 'sm')}
                            >
                                Blame
                            </Link>
                            <Link
                                href={`${base}/commits/${reference}/${content.file.path}`}
                                className={buttonClass('ghost', 'sm')}
                            >
                                History
                            </Link>
                            <a
                                href={`${base}/raw/${reference}/${content.file.path}`}
                                className={buttonClass('ghost', 'sm')}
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
                        <pre className="overflow-x-auto bg-code-bg text-xs leading-5">
                            <code>
                                {content.file.content.split('\n').map((line, index) => (
                                    <div key={index} className="flex">
                                        <span className="w-11 shrink-0 border-r border-line pr-2 text-right text-muted select-none gf-tabular">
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
                    <Avatar name={commit.author.name} size="sm" />
                    <span>{commit.author.name}</span>
                    <span aria-hidden>·</span>
                    <span className="gf-tabular">{formatDate(commit.author.time)}</span>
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
