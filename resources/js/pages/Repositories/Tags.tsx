import { Head, Link } from '@inertiajs/react';

import { EmptyState, PageHeader, buttonClass } from '../../components/Form';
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

            <PageHeader
                eyebrow="Code"
                title="Tags"
                description={
                    <span className="gf-tabular">
                        {tags.length} {tags.length === 1 ? 'tag' : 'tags'}
                    </span>
                }
            />

            {tags.length === 0 ? (
                <EmptyState title="No tags yet." />
            ) : (
                <div className="gf-card overflow-hidden">
                    <ul className="divide-y divide-line">
                        {tags.map((tag) => (
                            <li
                                key={tag.name}
                                className="flex items-center justify-between gap-4 px-4 py-3 transition-colors hover:bg-panel-hover"
                            >
                                <div className="min-w-0">
                                    <Link
                                        href={`${base}/tree/${tag.name}`}
                                        className="font-mono font-medium text-ink hover:text-accent hover:underline"
                                    >
                                        {tag.name}
                                    </Link>
                                    {tag.commit && (
                                        <p className="truncate text-xs text-muted">
                                            {tag.commit.title} ·{' '}
                                            <span className="gf-tabular">{formatDate(tag.commit.author.time)}</span>
                                        </p>
                                    )}
                                </div>
                                <Link
                                    href={`${base}/commit/${tag.commit?.id ?? tag.target}`}
                                    className={buttonClass('secondary', 'sm', 'shrink-0 font-mono')}
                                >
                                    {(tag.commit?.id ?? tag.target).slice(0, 7)}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </AppLayout>
    );
}
