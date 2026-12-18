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
        { label: 'Suspended', value: counts.suspended_users, href: '/admin/users' },
        { label: 'Repositories', value: counts.repositories, href: '/admin/repositories' },
        { label: 'Issues', value: counts.issues, href: '/admin/repositories' },
        { label: 'Pull requests', value: counts.pull_requests, href: '/admin/repositories' },
    ];

    return (
        <AppLayout wide>
            <Head title="Admin" />
            <div className="mb-4">
                <p className="text-xs font-medium tracking-wide text-faint uppercase">Site administration</p>
                <h1 className="mt-1 text-2xl font-semibold">Administration</h1>
            </div>
            <AdminNav active="overview" />

            <div className="mb-8 grid grid-cols-2 gap-px overflow-hidden rounded-lg border border-line bg-line sm:grid-cols-3 lg:grid-cols-5">
                {cards.map((card) => (
                    <Link key={card.label} href={card.href} className="bg-panel p-4 transition-colors hover:bg-sunken">
                        <div className="text-2xl font-semibold tabular-nums">{card.value}</div>
                        <div className="mt-0.5 text-sm text-muted">{card.label}</div>
                    </Link>
                ))}
            </div>

            <h2 className="mb-3 text-lg font-semibold">Recent audit activity</h2>
            {audit.length === 0 ? (
                <div className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    Nothing recorded yet.
                </div>
            ) : (
                <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel text-sm">
                    {audit.map((row) => (
                        <li key={row.id} className="flex flex-wrap items-center gap-x-2 gap-y-0.5 px-4 py-2.5">
                            <span className="rounded bg-sunken px-1.5 py-0.5 font-mono text-xs text-muted">
                                {row.action}
                            </span>
                            <span className="min-w-0 flex-1">{row.summary}</span>
                            <span className="text-xs text-faint">
                                {row.actor?.username ?? 'system'} · {formatDateTime(row.created_at)}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
