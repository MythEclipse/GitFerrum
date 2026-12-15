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

            <div className="mb-4 flex flex-wrap items-center gap-3 text-sm">
                <select
                    className="rounded-md border border-[#e3e3e0] bg-white px-2 py-1.5 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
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
                <nav className="flex flex-wrap items-center gap-1 text-[#706f6c] dark:text-[#A1A09A]">
                    <Link href={`${base}/tree/${reference}`} className="font-mono hover:underline">
                        {repository.name}
                    </Link>
                    {trail.map((item) => (
                        <span key={item.path} className="flex items-center gap-1">
                            <span>/</span>
                            <Link href={`${base}/tree/${reference}/${item.path}`} className="font-mono hover:underline">
                                {item.name}
                            </Link>
                        </span>
                    ))}
                </nav>
                <div className="ml-auto flex gap-3">
                    <Link href={`${base}/commits/${reference}${path ? `/${path}` : ''}`} className="hover:underline">
                        History
                    </Link>
                </div>
            </div>

            {content.type === 'directory' ? (
                <div className="overflow-hidden rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {content.directory.entries.length === 0 ? (
                        <p className="px-4 py-6 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            Empty directory.
                        </p>
                    ) : (
                        <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                            {content.directory.entries.map((entry) => (
                                <li key={entry.path} className="flex items-center gap-3 px-4 py-2.5 text-sm">
                                    <span className="w-14 shrink-0 font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {entry.kind === 'directory'
                                            ? 'dir'
                                            : entry.kind === 'symlink'
                                              ? 'link'
                                              : entry.kind === 'submodule'
                                                ? 'mod'
                                                : 'file'}
                                    </span>
                                    <Link
                                        href={`${base}/tree/${reference}/${entry.path}`}
                                        className="truncate font-mono hover:underline"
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
                <div className="overflow-hidden rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                    <div className="flex items-center justify-between gap-3 border-b border-[#e3e3e0] px-4 py-2 text-xs dark:border-[#3E3E3A]">
                        <span className="text-[#706f6c] dark:text-[#A1A09A]">
                            {content.file.name} · {content.file.size.toLocaleString()} bytes
                        </span>
                        <span className="flex gap-3">
                            <Link href={`${base}/blame/${reference}/${content.file.path}`} className="hover:underline">
                                Blame
                            </Link>
                            <Link
                                href={`${base}/commits/${reference}/${content.file.path}`}
                                className="hover:underline"
                            >
                                History
                            </Link>
                            <a href={`${base}/raw/${reference}/${content.file.path}`} className="hover:underline">
                                Raw
                            </a>
                        </span>
                    </div>
                    {content.file.binary ? (
                        <p className="px-4 py-6 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            Binary file —{' '}
                            <a href={`${base}/raw/${reference}/${content.file.path}`} className="underline">
                                download it
                            </a>
                            .
                        </p>
                    ) : content.file.truncated ? (
                        <p className="px-4 py-6 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            This file is too large to display —{' '}
                            <a href={`${base}/raw/${reference}/${content.file.path}`} className="underline">
                                download it
                            </a>
                            .
                        </p>
                    ) : (
                        <pre className="overflow-x-auto text-xs leading-5">
                            <code>
                                {content.file.content.split('\n').map((line, index) => (
                                    <div key={index} className="flex">
                                        <span className="w-12 shrink-0 border-r border-[#e3e3e0] pr-3 text-right text-[#706f6c] select-none dark:border-[#3E3E3A] dark:text-[#A1A09A]">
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
                <div className="mt-4 flex items-center gap-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    <span>{commit.author.name}</span>
                    <span>·</span>
                    <Link href={`${base}/commit/${commit.id}`} className="font-mono hover:underline">
                        {commit.short_id}
                    </Link>
                    <span>·</span>
                    <span>{commit.title}</span>
                </div>
            )}
        </AppLayout>
    );
}
