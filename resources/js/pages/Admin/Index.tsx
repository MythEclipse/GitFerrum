import { Head, Link } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { Badge, Card, EmptyState, PageHeader } from '../../components/Form';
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
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="overview" />

            <div className="mb-8 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                {cards.map((card) => (
                    <Link key={card.label} href={card.href} className="block rounded-lg">
                        <Card hover className="h-full p-4">
                            <div className="gf-eyebrow">{card.label}</div>
                            <div className="mt-1 text-2xl font-semibold gf-tabular">{card.value}</div>
                        </Card>
                    </Link>
                ))}
            </div>

            <h2 className="gf-section-title mb-3">Recent audit activity</h2>
            {audit.length === 0 ? (
                <EmptyState title="Nothing recorded yet" description="Admin and security events will appear here." />
            ) : (
                <Card className="overflow-hidden">
                    <ul className="divide-y divide-line text-sm">
                        {audit.map((row) => (
                            <li key={row.id} className="flex flex-wrap items-center gap-x-2 gap-y-1 px-4 py-2.5">
                                <Badge mono>{row.action}</Badge>
                                <span className="min-w-0 flex-1">{row.summary}</span>
                                <span className="text-xs text-faint gf-tabular">
                                    {row.actor?.username ?? 'system'} · {formatDateTime(row.created_at)}
                                </span>
                            </li>
                        ))}
                    </ul>
                </Card>
            )}
        </AppLayout>
    );
}
