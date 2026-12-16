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
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">Nothing recorded yet.</p>
            ) : (
                <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                    <table className="w-full text-sm">
                        <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                            <tr>
                                <th className="px-3 py-2">When</th>
                                <th className="px-3 py-2">Actor</th>
                                <th className="px-3 py-2">Action</th>
                                <th className="px-3 py-2">Summary</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                            {audit.map((row) => (
                                <tr key={row.id}>
                                    <td className="px-3 py-2 text-xs whitespace-nowrap text-[#706f6c] dark:text-[#A1A09A]">
                                        {formatDateTime(row.created_at)}
                                    </td>
                                    <td className="px-3 py-2">{row.actor?.username ?? 'system'}</td>
                                    <td className="px-3 py-2 font-mono text-xs">{row.action}</td>
                                    <td className="px-3 py-2">{row.summary}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
