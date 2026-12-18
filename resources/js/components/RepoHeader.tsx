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
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-lg">
                <Link href={`/users/${owner}`} className="text-muted transition-colors hover:text-ink">
                    {owner}
                </Link>
                <span className="text-faint">/</span>
                <Link href={base} className="font-semibold break-all text-ink hover:underline">
                    {repository.name}
                </Link>
                <span className="rounded-full border border-line px-2 py-0.5 text-xs font-medium text-muted">
                    {repository.visibility}
                </span>
                {repository.archived_at && (
                    <span className="rounded-full border border-warn/30 bg-warn-soft px-2 py-0.5 text-xs font-medium text-warn">
                        archived
                    </span>
                )}
            </div>
            {repository.description && <p className="mt-1.5 max-w-3xl text-sm text-muted">{repository.description}</p>}
            <nav aria-label="Repository" className="gf-scroll mt-4 flex gap-0.5 border-b border-line">
                {items
                    .filter((item) => item.show !== false)
                    .map((item) => {
                        const isActive = active === item.key;
                        return (
                            <Link
                                key={item.key}
                                href={item.href}
                                aria-current={isActive ? 'page' : undefined}
                                className={`-mb-px shrink-0 border-b-2 px-3 py-2.5 text-sm whitespace-nowrap transition-colors ${
                                    isActive
                                        ? 'border-accent font-medium text-ink'
                                        : 'border-transparent text-muted hover:border-line-strong hover:text-ink'
                                }`}
                            >
                                {item.label}
                            </Link>
                        );
                    })}
            </nav>
        </div>
    );
}
