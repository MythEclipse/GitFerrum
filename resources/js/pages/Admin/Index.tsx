import { Head, Link } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import AppLayout from '../../layouts/AppLayout';
import { AuditRow, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    counts: {
        users: number;
        suspended_users: number;
        repositories: number;
        issues: number;
        pull_requests: number;
    };
    audit: AuditRow[];
}

export default function AdminIndex({ counts, audit }: Props) {
    useShared<Props>();
    const cards = [
        { label: 'Users', value: counts.users, href: '/admin/users' },
        { label: 'Suspended users', value: counts.suspended_users, href: '/admin/users' },
        { label: 'Repositories', value: counts.repositories, href: '/admin/repositories' },
        { label: 'Issues', value: counts.issues, href: '/admin/repositories' },
        { label: 'Pull requests', value: counts.pull_requests, href: '/admin/repositories' },
    ];

    return (
        <AppLayout wide>
            <Head title="Admin" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="overview" />

            <div className="mb-8 grid gap-3 sm:grid-cols-3 lg:grid-cols-5">
                {cards.map((card) => (
                    <Link
                        key={card.label}
                        href={card.href}
                        className="rounded-md border border-[#e3e3e0] p-4 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                    >
                        <div className="text-2xl font-semibold">{card.value}</div>
                        <div className="text-sm text-[#706f6c] dark:text-[#A1A09A]">{card.label}</div>
                    </Link>
                ))}
            </div>

            <h2 className="mb-2 text-lg font-medium">Recent audit activity</h2>
            {audit.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">Nothing recorded yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {audit.map((row) => (
                        <li key={row.id} className="flex flex-wrap items-center gap-2 px-4 py-2">
                            <span className="font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">{row.action}</span>
                            <span className="min-w-0 flex-1">{row.summary}</span>
                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                {row.actor?.username ?? 'system'} · {formatDateTime(row.created_at)}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
