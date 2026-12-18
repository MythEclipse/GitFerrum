import { Head, Link, router } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import AppLayout from '../../layouts/AppLayout';
import { AdminRepositoryRow, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repositories: AdminRepositoryRow[];
}

export default function AdminRepositories({ repositories }: Props) {
    useShared<Props>();

    function remove(row: AdminRepositoryRow) {
        if (confirm(`Delete ${row.owner}/${row.name} and its Git data? This cannot be undone.`)) {
            router.delete(`/admin/repositories/${row.id}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title="Admin repositories" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="repositories" />

            <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                <table className="w-full text-sm whitespace-nowrap">
                    <thead className="bg-sunken text-left text-xs text-muted">
                        <tr>
                            <th className="px-4 py-2.5">Repository</th>
                            <th className="px-4 py-2.5">Visibility</th>
                            <th className="px-4 py-2.5">Created</th>
                            <th className="px-4 py-2.5" />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-line">
                        {repositories.map((row) => (
                            <tr key={row.id} className="transition-colors hover:bg-sunken/50">
                                <td className="px-4 py-2.5">
                                    <Link href={`/${row.owner}/${row.name}`} className="font-medium hover:underline">
                                        {row.owner}/{row.name}
                                    </Link>
                                    {row.archived && (
                                        <span className="ml-2 rounded-full bg-sunken px-2 py-0.5 text-xs text-muted">
                                            archived
                                        </span>
                                    )}
                                </td>
                                <td className="px-4 py-2.5 text-muted">{row.visibility}</td>
                                <td className="px-4 py-2.5 text-xs text-muted">{formatDateTime(row.created_at)}</td>
                                <td className="px-4 py-2.5 text-right">
                                    <button
                                        type="button"
                                        onClick={() => remove(row)}
                                        className="text-xs text-danger underline"
                                    >
                                        Delete
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {repositories.length === 0 && (
                            <tr>
                                <td colSpan={4} className="px-4 py-8 text-center text-sm text-muted">
                                    No repositories.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
