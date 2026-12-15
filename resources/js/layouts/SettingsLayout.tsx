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
];

export default function SettingsLayout({ children, title }: Props) {
    const { url } = usePage();

    return (
        <AppLayout>
            <h1 className="mb-6 text-2xl font-semibold">{title}</h1>
            <div className="mb-6 flex gap-1 border-b border-[#e3e3e0] dark:border-[#3E3E3A]">
                {tabs.map((tab) => (
                    <Link
                        key={tab.href}
                        href={tab.href}
                        className={`-mb-px border-b-2 px-4 py-2 text-sm ${
                            url.split('?')[0] === tab.href
                                ? 'border-[#1b1b18] font-medium text-[#1b1b18] dark:border-[#EDEDEC] dark:text-[#EDEDEC]'
                                : 'border-transparent text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white'
                        }`}
                    >
                        {tab.label}
                    </Link>
                ))}
            </div>
            {children}
        </AppLayout>
    );
}
