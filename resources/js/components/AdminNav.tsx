import { Link } from '@inertiajs/react';

type Section =
    | 'overview'
    | 'users'
    | 'organizations'
    | 'repositories'
    | 'jobs'
    | 'health'
    | 'tokens'
    | 'audit'
    | 'settings';

const items: { key: Section; label: string; href: string }[] = [
    { key: 'overview', label: 'Overview', href: '/admin' },
    { key: 'users', label: 'Users', href: '/admin/users' },
    { key: 'organizations', label: 'Organizations', href: '/admin/organizations' },
    { key: 'repositories', label: 'Repositories', href: '/admin/repositories' },
    { key: 'jobs', label: 'Jobs', href: '/admin/jobs' },
    { key: 'health', label: 'Health', href: '/admin/health' },
    { key: 'tokens', label: 'Tokens', href: '/admin/tokens' },
    { key: 'audit', label: 'Audit log', href: '/admin/audit' },
    { key: 'settings', label: 'Settings', href: '/admin/settings' },
];

/** Tab strip shared by the admin pages. */
export default function AdminNav({ active }: { active: Section }) {
    return (
        <nav aria-label="Administration" className="gf-scroll mb-6 flex gap-0.5 border-b border-line">
            {items.map((item) => {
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
    );
}
