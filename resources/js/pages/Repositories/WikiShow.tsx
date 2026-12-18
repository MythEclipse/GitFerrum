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
                <h1 className="text-2xl font-semibold">{page.title}</h1>
                <div className="flex items-center gap-2 text-sm">
                    <Link href={`${base}/wiki`} className="text-muted hover:underline">
                        All pages
                    </Link>
                    {can_write && (
                        <>
                            <Link
                                href={`${base}/wiki/${page.slug}/edit`}
                                className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                Edit
                            </Link>
                            <button type="button" onClick={remove} className="text-xs text-muted hover:text-danger">
                                Delete
                            </button>
                        </>
                    )}
                </div>
            </div>

            <p className="mb-4 text-xs text-muted">
                Last edited by {page.author.username} on {page.updated_at.slice(0, 10)}
            </p>

            <div className="md max-w-none" dangerouslySetInnerHTML={{ __html: page.body_html }} />
        </AppLayout>
    );
}
