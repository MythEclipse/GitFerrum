import { Head, Link, router } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, ReleaseView, Repository, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    release: ReleaseView;
    can_edit: boolean;
    can_admin: boolean;
}

export default function ReleaseShow({ repository, owner, release, can_edit, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const url = `${base}/releases/${release.id}`;

    function remove() {
        if (confirm(`Delete release "${release.name}"? The git tag stays.`)) {
            router.delete(url);
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${release.name} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="releases" canAdmin={can_edit} />

            <div className="mb-4 flex flex-wrap items-center gap-2">
                <h1 className="text-2xl font-semibold">{release.name}</h1>
                <Link
                    href={`${base}/tree/${release.tag_name}`}
                    className="rounded-full bg-[#f1f1ef] px-2 py-0.5 font-mono text-xs underline dark:bg-[#262625]"
                >
                    {release.tag_name}
                </Link>
                {release.prerelease && (
                    <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs font-medium text-amber-800 dark:bg-amber-950 dark:text-amber-200">
                        pre-release
                    </span>
                )}
                {release.draft && (
                    <span className="rounded-full bg-[#ededeb] px-2 py-0.5 text-xs font-medium text-[#706f6c] dark:bg-[#262625] dark:text-[#A1A09A]">
                        draft
                    </span>
                )}
            </div>
            <p className="mb-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                <Link href={`/users/${release.author.username}`} className="hover:underline">
                    {release.author.username}
                </Link>{' '}
                released this{' '}
                {release.published_at ? formatDateTime(release.published_at) : formatDateTime(release.created_at)}
            </p>

            <article className="mb-6 rounded-md border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                <div
                    className="prose prose-sm max-w-none px-4 py-3 dark:prose-invert"
                    dangerouslySetInnerHTML={{ __html: release.body_html ?? '<p><em>No release notes.</em></p>' }}
                />
            </article>

            <div className="flex gap-3">
                {can_edit && (
                    <Link
                        href={`${url}/edit`}
                        className="rounded-md border border-[#e3e3e0] px-3 py-1.5 text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                    >
                        Edit release
                    </Link>
                )}
                {can_admin && (
                    <button
                        type="button"
                        onClick={remove}
                        className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                    >
                        Delete release
                    </button>
                )}
            </div>
        </AppLayout>
    );
}
