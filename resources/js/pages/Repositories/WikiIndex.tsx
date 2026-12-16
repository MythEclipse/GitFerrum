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
                <h1 className="text-lg font-medium">Wiki</h1>
                {can_write && (
                    <Link
                        href={`${base}/wiki/new`}
                        className="rounded-md border border-[#e3e3e0] px-3 py-1.5 text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                    >
                        New page
                    </Link>
                )}
            </div>

            {pages.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No wiki pages yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {pages.map((page) => (
                        <li key={page.slug} className="flex items-center justify-between gap-3 px-4 py-2 text-sm">
                            <Link href={`${base}/wiki/${page.slug}`} className="font-medium hover:underline">
                                {page.title}
                            </Link>
                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                {page.author.username} · {page.updated_at.slice(0, 10)}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
