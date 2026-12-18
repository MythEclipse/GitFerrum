import { Head, Link } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, ReleaseRow, Repository, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    releases: ReleaseRow[];
    can_write: boolean;
    can_admin: boolean;
}

export default function Releases({ repository, owner, releases, can_write }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Releases · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="releases" canAdmin={can_write} />

            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Releases</h1>
                {can_write && (
                    <Link
                        href={`${base}/releases/new`}
                        className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                    >
                        New release
                    </Link>
                )}
            </div>

            {releases.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No releases yet.
                </p>
            ) : (
                <ul className="divide-y divide-line rounded-lg border border-line bg-panel">
                    {releases.map((release) => (
                        <li key={release.id} className="px-4 py-3">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link href={`${base}/releases/${release.id}`} className="font-medium hover:underline">
                                    {release.name}
                                </Link>
                                <span className="rounded-full bg-sunken px-2 py-0.5 font-mono text-xs">
                                    {release.tag_name}
                                </span>
                                {release.prerelease && (
                                    <span className="rounded-full bg-warn-soft px-2 py-0.5 text-xs font-medium text-warn">
                                        pre-release
                                    </span>
                                )}
                                {release.draft && (
                                    <span className="rounded-full bg-sunken px-2 py-0.5 text-xs font-medium text-muted">
                                        draft
                                    </span>
                                )}
                            </div>
                            <p className="mt-1 text-xs text-muted">
                                {release.author.username} ·{' '}
                                {release.published_at
                                    ? `published ${formatDateTime(release.published_at)}`
                                    : `created ${formatDateTime(release.created_at)}`}
                            </p>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
