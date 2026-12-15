import { Head, Link } from '@inertiajs/react';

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

            <div className="overflow-hidden rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                {branches.length === 0 ? (
                    <p className="px-4 py-6 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]">No branches yet.</p>
                ) : (
                    <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                        {branches.map((branch) => (
                            <li key={branch.name} className="flex items-center justify-between gap-4 px-4 py-3">
                                <div className="min-w-0">
                                    <div className="flex items-center gap-2">
                                        <Link
                                            href={`${base}/tree/${branch.name}`}
                                            className="font-mono font-medium hover:underline"
                                        >
                                            {branch.name}
                                        </Link>
                                        {branch.is_default && (
                                            <span className="rounded-full border border-[#e3e3e0] px-2 py-0.5 text-xs text-[#706f6c] dark:border-[#3E3E3A] dark:text-[#A1A09A]">
                                                default
                                            </span>
                                        )}
                                    </div>
                                    <p className="truncate text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {branch.title || 'No commits'} · {formatDate(branch.time)}
                                    </p>
                                </div>
                                <Link
                                    href={`${base}/commit/${branch.target}`}
                                    className="shrink-0 rounded border border-[#e3e3e0] px-2 py-0.5 font-mono text-xs hover:underline dark:border-[#3E3E3A]"
                                >
                                    {branch.target.slice(0, 7)}
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
