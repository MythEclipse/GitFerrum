import { Head, Link, router } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WikiPageView, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    page: WikiPageView;
    can_write: boolean;
    can_admin: boolean;
}

export default function WikiShow({ repository, owner, page, can_write }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;

    function remove() {
        if (confirm(`Delete the wiki page "${page.title}"?`)) {
            router.delete(`${base}/wiki/${page.slug}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${page.title} · Wiki · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="wiki" canAdmin={auth.user?.is_admin} />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                <h1 className="text-lg font-medium">{page.title}</h1>
                <div className="flex items-center gap-2 text-sm">
                    <Link href={`${base}/wiki`} className="text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                        All pages
                    </Link>
                    {can_write && (
                        <>
                            <Link
                                href={`${base}/wiki/${page.slug}/edit`}
                                className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                            >
                                Edit
                            </Link>
                            <button
                                type="button"
                                onClick={remove}
                                className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                            >
                                Delete
                            </button>
                        </>
                    )}
                </div>
            </div>

            <p className="mb-4 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                Last edited by {page.author.username} on {page.updated_at.slice(0, 10)}
            </p>

            <div
                className="prose prose-sm max-w-none dark:prose-invert"
                dangerouslySetInnerHTML={{ __html: page.body_html }}
            />
        </AppLayout>
    );
}
