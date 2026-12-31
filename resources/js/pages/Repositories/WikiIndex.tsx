import { Head, Link } from '@inertiajs/react';

import { Avatar, EmptyState, PageHeader, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WikiPageRow, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    pages: WikiPageRow[];
    can_write: boolean;
    can_admin: boolean;
}

export default function WikiIndex({ repository, owner, pages, can_write }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Wiki · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="wiki" canAdmin={auth.user?.is_admin} />

            <PageHeader
                eyebrow="Wiki"
                title="Wiki"
                description={
                    <span className="gf-tabular">
                        {pages.length} {pages.length === 1 ? 'page' : 'pages'}
                    </span>
                }
                actions={
                    can_write ? (
                        <Link href={`${base}/wiki/new`} className={buttonClass('primary')}>
                            New page
                        </Link>
                    ) : undefined
                }
            />

            {pages.length === 0 ? (
                <EmptyState
                    title="No wiki pages yet."
                    description="Write documentation that lives alongside the code."
                    action={
                        can_write ? (
                            <Link href={`${base}/wiki/new`} className={buttonClass('primary', 'sm')}>
                                New page
                            </Link>
                        ) : undefined
                    }
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {pages.map((page) => (
                        <li
                            key={page.slug}
                            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3 transition-colors hover:bg-panel-hover"
                        >
                            <div className="min-w-0">
                                <Link
                                    href={`${base}/wiki/${page.slug}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {page.title}
                                </Link>
                                <p className="font-mono text-xs text-muted">{page.slug}</p>
                            </div>
                            <span className="inline-flex items-center gap-2 text-xs text-muted">
                                <Avatar
                                    name={page.author.name || page.author.username}
                                    src={page.author.avatar_url}
                                    size="sm"
                                />
                                <span>{page.author.username}</span>
                                <span aria-hidden="true">·</span>
                                <span className="gf-tabular">{page.updated_at.slice(0, 10)}</span>
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
