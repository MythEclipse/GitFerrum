import { Link } from '@inertiajs/react';
import { ReactNode } from 'react';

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

function NavIcon({ children }: { children: ReactNode }) {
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

const items: { key: Section; label: string; href: string; icon: ReactNode }[] = [
    {
        key: 'overview',
        label: 'Overview',
        href: '/admin',
        icon: (
            <NavIcon>
                <rect x="3" y="3" width="6" height="6" rx="1.2" />
                <rect x="11" y="3" width="6" height="6" rx="1.2" />
                <rect x="3" y="11" width="6" height="6" rx="1.2" />
                <rect x="11" y="11" width="6" height="6" rx="1.2" />
            </NavIcon>
        ),
    },
    {
        key: 'users',
        label: 'Users',
        href: '/admin/users',
        icon: (
            <NavIcon>
                <circle cx="8" cy="7" r="2.8" />
                <path d="M3 16.5a5 5 0 0 1 10 0" strokeLinecap="round" />
                <path d="M13.5 5.2a2.6 2.6 0 0 1 0 4.9M14.5 12.4a4.4 4.4 0 0 1 2.5 4.1" strokeLinecap="round" />
            </NavIcon>
        ),
    },
    {
        key: 'organizations',
        label: 'Organizations',
        href: '/admin/organizations',
        icon: (
            <NavIcon>
                <path d="M4 17V5.5A1.5 1.5 0 0 1 5.5 4h5A1.5 1.5 0 0 1 12 5.5V17" strokeLinejoin="round" />
                <path d="M12 9h2.5A1.5 1.5 0 0 1 16 10.5V17M3 17h14" strokeLinecap="round" />
                <path d="M7 7.5h2M7 10.5h2M7 13.5h2" strokeLinecap="round" />
            </NavIcon>
        ),
    },
    {
        key: 'repositories',
        label: 'Repositories',
        href: '/admin/repositories',
        icon: (
            <NavIcon>
                <path d="M4 4.5A1.5 1.5 0 0 1 5.5 3H16v11H5.5A1.5 1.5 0 0 0 4 15.5v-11Z" strokeLinejoin="round" />
                <path d="M4 15.5A1.5 1.5 0 0 0 5.5 17H16" strokeLinecap="round" />
            </NavIcon>
        ),
    },
    {
        key: 'jobs',
        label: 'Jobs',
        href: '/admin/jobs',
        icon: (
            <NavIcon>
                <circle cx="10" cy="10" r="7" />
                <path d="M10 6v4.2l2.8 1.6" strokeLinecap="round" strokeLinejoin="round" />
            </NavIcon>
        ),
    },
    {
        key: 'health',
        label: 'Health',
        href: '/admin/health',
        icon: (
            <NavIcon>
                <path d="M2.5 10h3l2-4.5 4 9 2-4.5h4" strokeLinecap="round" strokeLinejoin="round" />
            </NavIcon>
        ),
    },
    {
        key: 'tokens',
        label: 'Tokens',
        href: '/admin/tokens',
        icon: (
            <NavIcon>
                <circle cx="7" cy="13" r="3" />
                <path d="m9.2 10.8 5.3-5.3m-1.5-1.5 2.2-2.2m-1 3.4 1.8 1.8m-3.7-3.7 1.8 1.8" strokeLinecap="round" />
            </NavIcon>
        ),
    },
    {
        key: 'audit',
        label: 'Audit log',
        href: '/admin/audit',
        icon: (
            <NavIcon>
                <path d="M4 5h12M4 10h12M4 15h8" strokeLinecap="round" />
                <circle cx="15.5" cy="15" r="1.5" />
            </NavIcon>
        ),
    },
    {
        key: 'settings',
        label: 'Settings',
        href: '/admin/settings',
        icon: (
            <NavIcon>
                <path d="M4 6.5h6.5M14.5 6.5H16M4 13.5h1.5M9.5 13.5H16" strokeLinecap="round" />
                <circle cx="12.5" cy="6.5" r="1.7" />
                <circle cx="7.5" cy="13.5" r="1.7" />
            </NavIcon>
        ),
    },
];

/** Tab strip shared by the admin pages. */
export default function AdminNav({ active }: { active: Section }) {
    return (
        <div className="relative mb-6">
            <nav aria-label="Administration" className="gf-scroll flex gap-0.5 border-b border-line">
                {items.map((item) => {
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
                className="pointer-events-none absolute inset-y-0 right-0 w-6 bg-linear-to-l from-ground to-transparent lg:hidden"
            />
        </div>
    );
}
