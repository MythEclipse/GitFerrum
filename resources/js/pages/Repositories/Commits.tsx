import { Head, Link } from '@inertiajs/react';

import CommitTable from '../../components/CommitTable';
import { PageHeader, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Commit, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    reference: string;
    path: string | null;
    commits: Commit[];
    has_more: boolean;
    page: number;
    can_admin: boolean;
}

export default function RepositoryCommits({
    repository,
    owner,
    reference,
    path,
    commits,
    has_more,
    page,
    can_admin,
}: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const url = `${base}/commits/${reference}${path ? `/${path}` : ''}`;

    return (
        <AppLayout wide>
            <Head title={`Commits · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="commits" canAdmin={can_admin} />

            <PageHeader
                eyebrow="History"
                title={
                    <>
                        Commits on <span className="font-mono">{reference}</span>
                        {path && (
                            <>
                                {' '}
                                in <span className="font-mono">{path}</span>
                            </>
                        )}
                    </>
                }
            />

            <CommitTable commits={commits} owner={owner.username} repository={repository.name} />

            {(page > 1 || has_more) && (
                <div className="mt-4 flex gap-3 text-sm">
                    {page > 1 && (
                        <Link href={`${url}?page=${page - 1}`} className={buttonClass('secondary', 'sm')}>
                            Newer
                        </Link>
                    )}
                    {has_more && (
                        <Link href={`${url}?page=${page + 1}`} className={buttonClass('secondary', 'sm')}>
                            Older
                        </Link>
                    )}
                </div>
            )}
        </AppLayout>
    );
}
