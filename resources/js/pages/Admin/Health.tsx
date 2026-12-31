import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { Card, EmptyState, PageHeader } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { SharedProps, StorageUsageRow } from '../../types';

interface Props extends SharedProps {
    storage_root: string;
    repositories: number;
    uptime_seconds: number;
    usage: StorageUsageRow[];
}

function formatBytes(bytes: number): string {
    if (bytes < 1024) {
        return `${bytes} B`;
    }
    if (bytes < 1024 * 1024) {
        return `${(bytes / 1024).toFixed(1)} KiB`;
    }
    if (bytes < 1024 * 1024 * 1024) {
        return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
    }
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GiB`;
}

export default function AdminHealth({ storage_root, repositories, uptime_seconds, usage }: Props) {
    return (
        <AppLayout wide>
            <Head title="Admin health" />
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="health" />

            <dl className="mb-6 grid gap-3 sm:grid-cols-3">
                <Card className="min-w-0 p-4">
                    <dt className="gf-eyebrow">Storage root</dt>
                    <dd className="mt-1 font-mono text-xs break-all text-ink">{storage_root}</dd>
                </Card>
                <Card className="p-4">
                    <dt className="gf-eyebrow">Repositories</dt>
                    <dd className="mt-1 text-2xl font-semibold gf-tabular">{repositories}</dd>
                </Card>
                <Card className="p-4">
                    <dt className="gf-eyebrow">Process uptime</dt>
                    <dd className="mt-1 text-2xl font-semibold gf-tabular">
                        {uptime_seconds.toLocaleString()}
                        <span className="ml-1 text-sm font-normal text-muted">seconds</span>
                    </dd>
                </Card>
            </dl>

            {usage.length === 0 ? (
                <EmptyState
                    title="No storage usage recorded"
                    description="Storage areas will appear after the first write."
                />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">Storage area</th>
                                <th scope="col" data-numeric>
                                    Files
                                </th>
                                <th scope="col" data-numeric>
                                    Size
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {usage.map((row) => (
                                <tr key={row.area}>
                                    <td className="font-medium">{row.area}</td>
                                    <td data-numeric>{row.files}</td>
                                    <td data-numeric>{formatBytes(row.bytes)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
