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
        <nav className="mb-6 flex gap-4 border-b border-[#e3e3e0] text-sm dark:border-[#3E3E3A]">
            {items.map((item) => (
                <Link
                    key={item.key}
                    href={item.href}
                    className={`-mb-px border-b-2 pb-2 ${
                        active === item.key
                            ? 'border-[#1b1b18] font-medium dark:border-[#EDEDEC]'
                            : 'border-transparent text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white'
                    }`}
                >
                    {item.label}
                </Link>
            ))}
        </nav>
    );
}
