import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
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
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="health" />

            <dl className="mb-6 grid gap-2 rounded-lg border border-line bg-panel p-4 text-sm sm:grid-cols-3">
                <div className="min-w-0">
                    <dt className="text-xs text-muted">Storage root</dt>
                    <dd className="mt-0.5 font-mono text-xs break-all">{storage_root}</dd>
                </div>
                <div>
                    <dt className="text-xs text-muted">Repositories</dt>
                    <dd className="mt-0.5 font-medium tabular-nums">{repositories}</dd>
                </div>
                <div>
                    <dt className="text-xs text-muted">Process uptime</dt>
                    <dd className="mt-0.5 font-medium tabular-nums">{uptime_seconds.toLocaleString()} seconds</dd>
                </div>
            </dl>

            <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                <table className="w-full text-sm whitespace-nowrap">
                    <thead className="bg-sunken text-left text-xs text-muted">
                        <tr>
                            <th className="px-4 py-2.5">Storage area</th>
                            <th className="px-4 py-2.5">Files</th>
                            <th className="px-4 py-2.5">Size</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-line">
                        {usage.map((row) => (
                            <tr key={row.area}>
                                <td className="px-4 py-2.5 font-medium">{row.area}</td>
                                <td className="px-4 py-2.5">{row.files}</td>
                                <td className="px-4 py-2.5">{formatBytes(row.bytes)}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
