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

            <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                <table className="w-full text-sm">
                    <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                        <tr>
                            <th className="px-3 py-2">Repository</th>
                            <th className="px-3 py-2">Visibility</th>
                            <th className="px-3 py-2">Created</th>
                            <th className="px-3 py-2" />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                        {repositories.map((row) => (
                            <tr key={row.id}>
                                <td className="px-3 py-2">
                                    <Link href={`/${row.owner}/${row.name}`} className="font-medium hover:underline">
                                        {row.owner}/{row.name}
                                    </Link>
                                    {row.archived && (
                                        <span className="ml-2 rounded-full bg-[#ededeb] px-2 py-0.5 text-xs text-[#706f6c] dark:bg-[#262625] dark:text-[#A1A09A]">
                                            archived
                                        </span>
                                    )}
                                </td>
                                <td className="px-3 py-2 text-[#706f6c] dark:text-[#A1A09A]">{row.visibility}</td>
                                <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {formatDateTime(row.created_at)}
                                </td>
                                <td className="px-3 py-2 text-right">
                                    <button
                                        type="button"
                                        onClick={() => remove(row)}
                                        className="text-xs text-red-600 underline dark:text-red-400"
                                    >
                                        Delete
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {repositories.length === 0 && (
                            <tr>
                                <td
                                    colSpan={4}
                                    className="px-3 py-6 text-center text-sm text-[#706f6c] dark:text-[#A1A09A]"
                                >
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
