import { Link } from '@inertiajs/react';

import { Repository } from '../types';

interface Props {
    owner: string;
    repository: Repository;
    active:
        | 'code'
        | 'commits'
        | 'branches'
        | 'tags'
        | 'releases'
        | 'issues'
        | 'pulls'
        | 'labels'
        | 'milestones'
        | 'wiki'
        | 'discussions'
        | 'packages'
        | 'actions'
        | 'settings';
    canAdmin?: boolean;
}

export default function RepoHeader({ owner, repository, active, canAdmin = false }: Props) {
    const base = `/${owner}/${repository.name}`;
    const items: { key: string; label: string; href: string; show?: boolean }[] = [
        { key: 'code', label: 'Code', href: base },
        { key: 'issues', label: 'Issues', href: `${base}/issues` },
        { key: 'pulls', label: 'Pull requests', href: `${base}/pulls` },
        { key: 'commits', label: 'Commits', href: `${base}/commits/${repository.default_branch}` },
        { key: 'branches', label: 'Branches', href: `${base}/branches` },
        { key: 'tags', label: 'Tags', href: `${base}/tags` },
        { key: 'releases', label: 'Releases', href: `${base}/releases` },
        { key: 'wiki', label: 'Wiki', href: `${base}/wiki` },
        { key: 'discussions', label: 'Discussions', href: `${base}/discussions` },
        { key: 'packages', label: 'Packages', href: `${base}/packages` },
        { key: 'actions', label: 'Actions', href: `${base}/actions` },
        { key: 'settings', label: 'Settings', href: `${base}/settings`, show: canAdmin },
    ];

    return (
        <div className="mb-6">
            <div className="flex items-center gap-2 text-lg">
                <Link href={`/users/${owner}`} className="text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                    {owner}
                </Link>
                <span className="text-[#706f6c] dark:text-[#A1A09A]">/</span>
                <Link href={base} className="font-semibold hover:underline">
                    {repository.name}
                </Link>
                <span className="rounded-full border border-[#e3e3e0] px-2 py-0.5 text-xs text-[#706f6c] dark:border-[#3E3E3A] dark:text-[#A1A09A]">
                    {repository.visibility}
                </span>
                {repository.archived_at && (
                    <span className="rounded-full border border-amber-200 bg-amber-50 px-2 py-0.5 text-xs text-amber-800 dark:border-amber-900 dark:bg-amber-950 dark:text-amber-200">
                        archived
                    </span>
                )}
            </div>
            {repository.description && (
                <p className="mt-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">{repository.description}</p>
            )}
            <nav className="mt-4 flex gap-1 border-b border-[#e3e3e0] dark:border-[#3E3E3A]">
                {items
                    .filter((item) => item.show !== false)
                    .map((item) => (
                        <Link
                            key={item.key}
                            href={item.href}
                            className={`-mb-px border-b-2 px-3 py-2 text-sm ${
                                active === item.key
                                    ? 'border-[#1b1b18] font-medium text-[#1b1b18] dark:border-[#EDEDEC] dark:text-[#EDEDEC]'
                                    : 'border-transparent text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white'
                            }`}
                        >
                            {item.label}
                        </Link>
                    ))}
            </nav>
        </div>
    );
}
