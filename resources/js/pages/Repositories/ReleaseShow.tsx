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
                    className="rounded-full bg-sunken px-2 py-0.5 font-mono text-xs underline"
                >
                    {release.tag_name}
                </Link>
                {release.prerelease && (
                    <span className="rounded-full bg-warn-soft px-2 py-0.5 text-xs font-medium text-warn">
                        pre-release
                    </span>
                )}
                {release.draft && (
                    <span className="rounded-full bg-sunken px-2 py-0.5 text-xs font-medium text-muted">draft</span>
                )}
            </div>
            <p className="mb-4 text-sm text-muted">
                <Link href={`/users/${release.author.username}`} className="hover:underline">
                    {release.author.username}
                </Link>{' '}
                released this{' '}
                {release.published_at ? formatDateTime(release.published_at) : formatDateTime(release.created_at)}
            </p>

            <article className="mb-6 rounded-lg border border-line bg-panel">
                <div
                    className="md max-w-none px-4 py-3"
                    dangerouslySetInnerHTML={{ __html: release.body_html ?? '<p><em>No release notes.</em></p>' }}
                />
            </article>

            <div className="flex gap-3">
                {can_edit && (
                    <Link
                        href={`${url}/edit`}
                        className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                    >
                        Edit release
                    </Link>
                )}
                {can_admin && (
                    <button type="button" onClick={remove} className="text-xs text-muted hover:text-danger">
                        Delete release
                    </button>
                )}
            </div>
        </AppLayout>
    );
}
