import { Head, Link } from '@inertiajs/react';

import { Badge, EmptyState, PageHeader, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { BranchRow, Profile, Repository, SharedProps, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    branches: BranchRow[];
    can_admin: boolean;
}

export default function RepositoryBranches({ repository, owner, branches, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Branches · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="branches" canAdmin={can_admin} />

            <PageHeader
                eyebrow="Code"
                title="Branches"
                description={
                    <span className="gf-tabular">
                        {branches.length} {branches.length === 1 ? 'branch' : 'branches'}
                    </span>
                }
            />

            {branches.length === 0 ? (
                <EmptyState title="No branches yet." />
            ) : (
                <div className="gf-card overflow-hidden">
                    <ul className="divide-y divide-line">
                        {branches.map((branch) => (
                            <li
                                key={branch.name}
                                className="flex items-center justify-between gap-4 px-4 py-3 transition-colors hover:bg-panel-hover"
                            >
                                <div className="min-w-0">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Link
                                            href={`${base}/tree/${branch.name}`}
                                            className="font-mono font-medium text-ink hover:text-accent hover:underline"
                                        >
                                            {branch.name}
                                        </Link>
                                        {branch.is_default && <Badge tone="info">default</Badge>}
                                    </div>
                                    <p className="truncate text-xs text-muted">
                                        {branch.title || 'No commits'} ·{' '}
                                        <span className="gf-tabular">{formatDate(branch.time)}</span>
                                    </p>
                                </div>
                                <Link
                                    href={`${base}/commit/${branch.target}`}
                                    className={buttonClass('secondary', 'sm', 'shrink-0 font-mono')}
                                >
                                    {branch.target.slice(0, 7)}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </AppLayout>
    );
}
