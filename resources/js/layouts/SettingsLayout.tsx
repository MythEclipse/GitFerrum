import { Link, usePage } from '@inertiajs/react';
import { ReactNode } from 'react';

import AppLayout from './AppLayout';

interface Props {
    children: ReactNode;
    title: string;
}

const tabs = [
    {
        href: '/settings',
        label: 'Profile',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <circle cx="10" cy="6.5" r="3" />
                <path d="M4 16.5a6 6 0 0 1 12 0" strokeLinecap="round" />
            </svg>
        ),
    },
    {
        href: '/settings/tokens',
        label: 'Access tokens',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <circle cx="7" cy="13" r="3" />
                <path d="m9.2 10.8 5.3-5.3m-1.5-1.5 2.2-2.2m-1 3.4 1.8 1.8m-3.7-3.7 1.8 1.8" strokeLinecap="round" />
            </svg>
        ),
    },
    {
        href: '/settings/ssh-keys',
        label: 'SSH keys',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <rect x="2.5" y="4" width="15" height="12" rx="2" />
                <path d="M5.5 8h2m2.5 0h1.5m-6 4h9" strokeLinecap="round" />
            </svg>
        ),
    },
    {
        href: '/settings/two-factor',
        label: 'Two-factor',
        icon: (
            <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-4">
                <path d="M10 2.5 16 5v4.5c0 3.7-2.4 6.5-6 8-3.6-1.5-6-4.3-6-8V5l6-2.5Z" strokeLinejoin="round" />
                <path d="m7.5 10 1.7 1.7 3.3-3.4" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
        ),
    },
];

export default function SettingsLayout({ children, title }: Props) {
    const { url } = usePage();
    const path = url.split('?')[0];

    return (
        <AppLayout>
            <div className="mb-6">
                <p className="gf-eyebrow">Account</p>
                <h1 className="gf-page-title mt-1.5">{title}</h1>
            </div>
            <div className="grid gap-6 lg:grid-cols-[13rem_minmax(0,1fr)] lg:gap-8">
                <nav
                    aria-label="Settings"
                    className="gf-scroll -mb-px flex gap-1 border-b border-line lg:sticky lg:top-20 lg:mb-0 lg:block lg:overflow-visible lg:self-start lg:rounded-lg lg:border lg:bg-panel lg:p-1.5 lg:shadow-card"
                >
                    {tabs.map((tab) => {
                        const active = path === tab.href;
                        return (
                            <Link
                                key={tab.href}
                                href={tab.href}
                                aria-current={active ? 'page' : undefined}
                                className={`relative -mb-px flex min-h-10 shrink-0 items-center gap-2 border-b-2 border-l-2 border-transparent px-3 py-2 text-sm transition-colors lg:mb-0 lg:w-full lg:rounded-md lg:border-b-0 ${
                                    active
                                        ? 'border-b-accent font-medium text-ink lg:border-l-accent lg:bg-accent-soft lg:text-accent'
                                        : 'text-muted hover:border-line-strong hover:text-ink lg:hover:bg-panel-hover'
                                }`}
                            >
                                {tab.icon}
                                {tab.label}
                            </Link>
                        );
                    })}
                </nav>
                <div className="min-w-0">{children}</div>
            </div>
        </AppLayout>
    );
}
