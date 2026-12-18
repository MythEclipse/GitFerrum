import { Head, Link } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, TagRow, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    tags: TagRow[];
    can_admin: boolean;
}

export default function RepositoryTags({ repository, owner, tags, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Tags · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="tags" canAdmin={can_admin} />

            <div className="overflow-hidden rounded-lg border border-line bg-panel">
                {tags.length === 0 ? (
                    <p className="px-4 py-6 text-center text-sm text-muted">No tags yet.</p>
                ) : (
                    <ul className="divide-y divide-line">
                        {tags.map((tag) => (
                            <li
                                key={tag.name}
                                className="flex items-center justify-between gap-4 px-4 py-3 transition-colors hover:bg-sunken/60"
                            >
                                <div className="min-w-0">
                                    <Link
                                        href={`${base}/tree/${tag.name}`}
                                        className="font-mono font-medium hover:underline"
                                    >
                                        {tag.name}
                                    </Link>
                                    {tag.commit && (
                                        <p className="truncate text-xs text-muted">
                                            {tag.commit.title} · {formatDate(tag.commit.author.time)}
                                        </p>
                                    )}
                                </div>
                                <Link
                                    href={`${base}/commit/${tag.commit?.id ?? tag.target}`}
                                    className="shrink-0 rounded border border-line px-2 py-0.5 font-mono text-xs hover:underline"
                                >
                                    {(tag.commit?.id ?? tag.target).slice(0, 7)}
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
