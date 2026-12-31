import { Head, Link } from '@inertiajs/react';

import { Badge, EmptyState, PageHeader, buttonClass } from '../../components/Form';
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

            <PageHeader
                eyebrow="Releases"
                title="Releases"
                actions={
                    can_write ? (
                        <Link href={`${base}/releases/new`} className={buttonClass('primary')}>
                            New release
                        </Link>
                    ) : undefined
                }
            />

            {releases.length === 0 ? (
                <EmptyState
                    title="No releases yet."
                    description="Publish a release from a tag to share notes and assets."
                    action={
                        can_write ? (
                            <Link href={`${base}/releases/new`} className={buttonClass('primary', 'sm')}>
                                New release
                            </Link>
                        ) : undefined
                    }
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {releases.map((release) => (
                        <li key={release.id} className="px-4 py-3 transition-colors hover:bg-panel-hover">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link
                                    href={`${base}/releases/${release.id}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {release.name}
                                </Link>
                                <Badge tone="neutral">
                                    <span className="font-mono">{release.tag_name}</span>
                                </Badge>
                                {release.prerelease && <Badge tone="warn">pre-release</Badge>}
                                {release.draft && <Badge tone="neutral">draft</Badge>}
                            </div>
                            <p className="mt-1 text-xs text-muted">
                                {release.author.username} ·{' '}
                                <span className="gf-tabular">
                                    {release.published_at
                                        ? `published ${formatDateTime(release.published_at)}`
                                        : `created ${formatDateTime(release.created_at)}`}
                                </span>
                            </p>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
