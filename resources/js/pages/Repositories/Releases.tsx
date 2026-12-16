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
                <h1 className="text-lg font-medium">Releases</h1>
                {can_write && (
                    <Link
                        href={`${base}/releases/new`}
                        className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-sm font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                    >
                        New release
                    </Link>
                )}
            </div>

            {releases.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No releases yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {releases.map((release) => (
                        <li key={release.id} className="px-4 py-3">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link href={`${base}/releases/${release.id}`} className="font-medium hover:underline">
                                    {release.name}
                                </Link>
                                <span className="rounded-full bg-[#f1f1ef] px-2 py-0.5 font-mono text-xs dark:bg-[#262625]">
                                    {release.tag_name}
                                </span>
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
                            <p className="mt-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">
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
