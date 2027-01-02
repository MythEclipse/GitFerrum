import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import { Badge, Card, DangerButton, PageHeader, buttonClass } from '../../components/Form';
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
            return actions.delete(url);
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${release.name} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="releases" canAdmin={can_edit} />

            <PageHeader
                eyebrow="Release"
                title={
                    <span className="flex flex-wrap items-center gap-2">
                        <span>{release.name}</span>
                        <Badge tone="neutral">
                            <Link href={`${base}/tree/${release.tag_name}`} className="font-mono hover:underline">
                                {release.tag_name}
                            </Link>
                        </Badge>
                        {release.prerelease && <Badge tone="warn">pre-release</Badge>}
                        {release.draft && <Badge tone="neutral">draft</Badge>}
                    </span>
                }
                description={
                    <>
                        <Link href={`/users/${release.author.username}`} className="hover:underline">
                            {release.author.username}
                        </Link>{' '}
                        released this{' '}
                        <span className="gf-tabular">
                            {release.published_at
                                ? formatDateTime(release.published_at)
                                : formatDateTime(release.created_at)}
                        </span>
                    </>
                }
                actions={
                    can_edit || can_admin ? (
                        <>
                            {can_edit && (
                                <Link href={`${url}/edit`} className={buttonClass('secondary')}>
                                    Edit release
                                </Link>
                            )}
                            {can_admin && (
                                <DangerButton type="button" onClick={remove}>
                                    Delete release
                                </DangerButton>
                            )}
                        </>
                    ) : undefined
                }
            />

            <Card className="mb-6">
                <div
                    className="md max-w-none p-4 sm:p-6"
                    dangerouslySetInnerHTML={{ __html: release.body_html ?? '<p><em>No release notes.</em></p>' }}
                />
            </Card>
        </AppLayout>
    );
}
