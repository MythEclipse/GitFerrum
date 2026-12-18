import { Head, Link } from '@inertiajs/react';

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

            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Wiki</h1>
                {can_write && (
                    <Link
                        href={`${base}/wiki/new`}
                        className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                    >
                        New page
                    </Link>
                )}
            </div>

            {pages.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No wiki pages yet.
                </p>
            ) : (
                <ul className="divide-y divide-line rounded-lg border border-line bg-panel">
                    {pages.map((page) => (
                        <li
                            key={page.slug}
                            className="flex items-center justify-between gap-3 px-4 py-3 text-sm transition-colors hover:bg-sunken/60"
                        >
                            <Link href={`${base}/wiki/${page.slug}`} className="font-medium hover:underline">
                                {page.title}
                            </Link>
                            <span className="text-xs text-muted">
                                {page.author.username} · {page.updated_at.slice(0, 10)}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
