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

            <dl className="mb-6 space-y-1 text-sm">
                <div>
                    <dt className="inline text-[#706f6c] dark:text-[#A1A09A]">Storage root: </dt>
                    <dd className="inline font-mono">{storage_root}</dd>
                </div>
                <div>
                    <dt className="inline text-[#706f6c] dark:text-[#A1A09A]">Repositories: </dt>
                    <dd className="inline">{repositories}</dd>
                </div>
                <div>
                    <dt className="inline text-[#706f6c] dark:text-[#A1A09A]">Process uptime: </dt>
                    <dd className="inline">{uptime_seconds} seconds</dd>
                </div>
            </dl>

            <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                <table className="w-full text-sm">
                    <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                        <tr>
                            <th className="px-3 py-2">Storage area</th>
                            <th className="px-3 py-2">Files</th>
                            <th className="px-3 py-2">Size</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                        {usage.map((row) => (
                            <tr key={row.area}>
                                <td className="px-3 py-2 font-medium">{row.area}</td>
                                <td className="px-3 py-2">{row.files}</td>
                                <td className="px-3 py-2">{formatBytes(row.bytes)}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
