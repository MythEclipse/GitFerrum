import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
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
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="audit" />

            {audit.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    Nothing recorded yet.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                    <table className="w-full text-sm whitespace-nowrap">
                        <thead className="bg-sunken text-left text-xs text-muted">
                            <tr>
                                <th className="px-4 py-2.5">When</th>
                                <th className="px-4 py-2.5">Actor</th>
                                <th className="px-4 py-2.5">Action</th>
                                <th className="px-4 py-2.5">Summary</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {audit.map((row) => (
                                <tr key={row.id} className="transition-colors hover:bg-sunken/50">
                                    <td className="px-4 py-2.5 text-xs whitespace-nowrap text-muted">
                                        {formatDateTime(row.created_at)}
                                    </td>
                                    <td className="px-4 py-2.5">{row.actor?.username ?? 'system'}</td>
                                    <td className="px-4 py-2.5 font-mono text-xs">{row.action}</td>
                                    <td className="px-4 py-2.5">{row.summary}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
