import { Link } from '@inertiajs/react';
import { ReactNode } from 'react';

import { Repository } from '../types';
import { Badge } from './Form';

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

function TabIcon({ children }: { children: ReactNode }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            className="size-4"
        >
            {children}
        </svg>
    );
}

export default function RepoHeader({ owner, repository, active, canAdmin = false }: Props) {
    const base = `/${owner}/${repository.name}`;
    const items: { key: string; label: string; href: string; show?: boolean; icon: ReactNode }[] = [
        {
            key: 'code',
            label: 'Code',
            href: base,
            icon: (
                <TabIcon>
                    <path d="m7 6-4 4 4 4M13 6l4 4-4 4" strokeLinecap="round" strokeLinejoin="round" />
                </TabIcon>
            ),
        },
        {
            key: 'issues',
            label: 'Issues',
            href: `${base}/issues`,
            icon: (
                <TabIcon>
                    <circle cx="10" cy="10" r="7" />
                    <circle cx="10" cy="10" r="1.2" fill="currentColor" stroke="none" />
                </TabIcon>
            ),
        },
        {
            key: 'pulls',
            label: 'Pull requests',
            href: `${base}/pulls`,
            icon: (
                <TabIcon>
                    <circle cx="5.5" cy="4.5" r="1.5" />
                    <circle cx="5.5" cy="15.5" r="1.5" />
                    <path d="M5.5 6v8M14.5 15.5V8a3.5 3.5 0 0 0-3.5-3.5h-1.5" strokeLinecap="round" />
                    <path d="m11.3 2.8-1.8 1.7 1.8 1.7" strokeLinecap="round" strokeLinejoin="round" />
                </TabIcon>
            ),
        },
        {
            key: 'commits',
            label: 'Commits',
            href: `${base}/commits/${repository.default_branch}`,
            icon: (
                <TabIcon>
                    <circle cx="10" cy="10" r="2.5" />
                    <path d="M10 2.5v5M10 12.5v5" strokeLinecap="round" />
                </TabIcon>
            ),
        },
        {
            key: 'branches',
            label: 'Branches',
            href: `${base}/branches`,
            icon: (
                <TabIcon>
                    <circle cx="6" cy="5" r="1.6" />
                    <circle cx="14" cy="5" r="1.6" />
                    <circle cx="6" cy="15" r="1.6" />
                    <path d="M6 6.6v6.8M14 6.6V8a3 3 0 0 1-3 3H6" strokeLinecap="round" strokeLinejoin="round" />
                </TabIcon>
            ),
        },
        {
            key: 'tags',
            label: 'Tags',
            href: `${base}/tags`,
            icon: (
                <TabIcon>
                    <path
                        d="M3.5 4.5v4.3l7.2 7.2a1.5 1.5 0 0 0 2.1 0l2.2-2.2a1.5 1.5 0 0 0 0-2.1L7.8 4.5H3.5Z"
                        strokeLinejoin="round"
                    />
                    <circle cx="6.6" cy="7.6" r="0.9" fill="currentColor" stroke="none" />
                </TabIcon>
            ),
        },
        {
            key: 'releases',
            label: 'Releases',
            href: `${base}/releases`,
            icon: (
                <TabIcon>
                    <path d="M10 13V4m0 0L7 7m3-3 3 3" strokeLinecap="round" strokeLinejoin="round" />
                    <path d="M4 12.5v2A1.5 1.5 0 0 0 5.5 16h9a1.5 1.5 0 0 0 1.5-1.5v-2" strokeLinecap="round" />
                </TabIcon>
            ),
        },
        {
            key: 'wiki',
            label: 'Wiki',
            href: `${base}/wiki`,
            icon: (
                <TabIcon>
                    <path
                        d="M10 5.5C8.5 4.3 6.5 4 4 4.2v10c2.5-.2 4.5.1 6 1.3m0-10c1.5-1.2 3.5-1.5 6-1.3v10c-2.5-.2-4.5.1-6 1.3m0-10v10"
                        strokeLinejoin="round"
                    />
                </TabIcon>
            ),
        },
        {
            key: 'discussions',
            label: 'Discussions',
            href: `${base}/discussions`,
            icon: (
                <TabIcon>
                    <path
                        d="M3.5 5.5A1.5 1.5 0 0 1 5 4h10a1.5 1.5 0 0 1 1.5 1.5v5A1.5 1.5 0 0 1 15 12h-4.5L7 14.5V12H5a1.5 1.5 0 0 1-1.5-1.5v-5Z"
                        strokeLinejoin="round"
                    />
                </TabIcon>
            ),
        },
        {
            key: 'packages',
            label: 'Packages',
            href: `${base}/packages`,
            icon: (
                <TabIcon>
                    <path d="m10 2.8 6 3.2v8L10 17.2 4 14V6l6-3.2Z" strokeLinejoin="round" />
                    <path d="M4.3 6.2 10 9.4l5.7-3.2M10 9.4v7.8" strokeLinejoin="round" />
                </TabIcon>
            ),
        },
        {
            key: 'actions',
            label: 'Actions',
            href: `${base}/actions`,
            icon: (
                <TabIcon>
                    <circle cx="10" cy="10" r="7" />
                    <path d="m8.2 7 4.3 3-4.3 3V7Z" strokeLinejoin="round" />
                </TabIcon>
            ),
        },
        {
            key: 'settings',
            label: 'Settings',
            href: `${base}/settings`,
            show: canAdmin,
            icon: (
                <TabIcon>
                    <path d="M4 6.5h6.5M14.5 6.5H16M4 13.5h1.5M9.5 13.5H16" strokeLinecap="round" />
                    <circle cx="12.5" cy="6.5" r="1.7" />
                    <circle cx="7.5" cy="13.5" r="1.7" />
                </TabIcon>
            ),
        },
    ];

    return (
        <div className="mb-6">
            <div className="flex items-start gap-3">
                <span aria-hidden="true" className="gf-card mt-0.5 grid size-10 shrink-0 place-items-center text-muted">
                    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-5">
                        <path
                            d="M4 4.5A1.5 1.5 0 0 1 5.5 3H16v11H5.5A1.5 1.5 0 0 0 4 15.5v-11Z"
                            strokeLinejoin="round"
                        />
                        <path d="M4 15.5A1.5 1.5 0 0 0 5.5 17H16" strokeLinecap="round" />
                    </svg>
                </span>
                <div className="min-w-0 flex-1">
                    <h1 className="flex flex-wrap items-center gap-x-1.5 gap-y-1">
                        <Link
                            href={`/users/${owner}`}
                            className="inline-flex min-h-10 items-center text-lg text-muted transition-colors hover:text-ink"
                        >
                            {owner}
                        </Link>
                        <span aria-hidden="true" className="text-lg text-faint">
                            /
                        </span>
                        <Link
                            href={base}
                            className="inline-flex min-h-10 items-center text-lg font-semibold break-all text-ink hover:underline"
                        >
                            {repository.name}
                        </Link>
                        <Badge tone={repository.visibility === 'public' ? 'info' : 'neutral'}>
                            <span className="capitalize">{repository.visibility}</span>
                        </Badge>
                        {repository.archived_at && (
                            <Badge tone="warn">
                                <span className="capitalize">archived</span>
                            </Badge>
                        )}
                    </h1>
                    {repository.description && (
                        <p className="mt-1 max-w-3xl text-sm text-pretty text-muted">{repository.description}</p>
                    )}
                </div>
            </div>
            <div className="relative mt-4">
                <nav aria-label="Repository" className="gf-scroll flex gap-0.5 border-b border-line">
                    {items
                        .filter((item) => item.show !== false)
                        .map((item) => {
                            const isActive = active === item.key;
                            return (
                                <Link
                                    key={item.key}
                                    href={item.href}
                                    aria-current={isActive ? 'page' : undefined}
                                    className={`-mb-px inline-flex min-h-10 shrink-0 items-center gap-1.5 border-b-2 px-3 py-2 text-sm whitespace-nowrap transition-colors ${
                                        isActive
                                            ? 'border-accent font-medium text-ink'
                                            : 'border-transparent text-muted hover:border-line-strong hover:bg-panel-hover/60 hover:text-ink'
                                    }`}
                                >
                                    {item.icon}
                                    {item.label}
                                </Link>
                            );
                        })}
                </nav>
                <span
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-y-0 right-0 w-6 bg-linear-to-l from-ground to-transparent"
                />
            </div>
        </div>
    );
}
