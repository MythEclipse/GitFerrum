import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { Badge, EmptyState, PageHeader } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { AuditRow, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    audit: AuditRow[];
}

export default function AdminAudit({ audit }: Props) {
    useShared<Props>();

    return (
        <AppLayout wide>
            <Head title="Admin audit log" />
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="audit" />

            {audit.length === 0 ? (
                <EmptyState title="Nothing recorded yet" description="Admin and security events will appear here." />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">When</th>
                                <th scope="col">Actor</th>
                                <th scope="col">Action</th>
                                <th scope="col">Summary</th>
                            </tr>
                        </thead>
                        <tbody>
                            {audit.map((row) => (
                                <tr key={row.id}>
                                    <td className="text-xs text-muted gf-tabular">{formatDateTime(row.created_at)}</td>
                                    <td>{row.actor?.username ?? 'system'}</td>
                                    <td>
                                        <Badge mono>{row.action}</Badge>
                                    </td>
                                    <td className="whitespace-normal">{row.summary}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
