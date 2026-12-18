import { Link, usePage } from '@inertiajs/react';
import { ReactNode } from 'react';

import AppLayout from './AppLayout';

interface Props {
    children: ReactNode;
    title: string;
}

const tabs = [
    { href: '/settings', label: 'Profile' },
    { href: '/settings/tokens', label: 'Access tokens' },
    { href: '/settings/ssh-keys', label: 'SSH keys' },
    { href: '/settings/two-factor', label: 'Two-factor' },
];

export default function SettingsLayout({ children, title }: Props) {
    const { url } = usePage();
    const path = url.split('?')[0];

    return (
        <AppLayout>
            <div className="mb-6">
                <p className="text-xs font-medium tracking-wide text-faint uppercase">Account</p>
                <h1 className="mt-1 text-2xl font-semibold text-balance">{title}</h1>
            </div>
            <nav aria-label="Settings" className="gf-scroll mb-8 flex gap-1 border-b border-line">
                {tabs.map((tab) => {
                    const active = path === tab.href;
                    return (
                        <Link
                            key={tab.href}
                            href={tab.href}
                            aria-current={active ? 'page' : undefined}
                            className={`-mb-px shrink-0 border-b-2 px-3 py-2.5 text-sm transition-colors ${
                                active
                                    ? 'border-accent font-medium text-ink'
                                    : 'border-transparent text-muted hover:border-line-strong hover:text-ink'
                            }`}
                        >
                            {tab.label}
                        </Link>
                    );
                })}
            </nav>
            {children}
        </AppLayout>
    );
}
