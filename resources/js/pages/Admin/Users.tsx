import { Head, router } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import AppLayout from '../../layouts/AppLayout';
import { AdminUserRow, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    users: AdminUserRow[];
    self_id: number;
}

export default function AdminUsers({ users, self_id }: Props) {
    useShared<Props>();

    return (
        <AppLayout wide>
            <Head title="Admin users" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="users" />

            <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                <table className="w-full text-sm">
                    <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                        <tr>
                            <th className="px-3 py-2">User</th>
                            <th className="px-3 py-2">Email</th>
                            <th className="px-3 py-2">Status</th>
                            <th className="px-3 py-2">Joined</th>
                            <th className="px-3 py-2" />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                        {users.map((user) => (
                            <tr key={user.id}>
                                <td className="px-3 py-2">
                                    <span className="font-medium">{user.username}</span>
                                    <span className="ml-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">{user.name}</span>
                                </td>
                                <td className="px-3 py-2 text-[#706f6c] dark:text-[#A1A09A]">{user.email}</td>
                                <td className="px-3 py-2">
                                    <span className="flex flex-wrap gap-1">
                                        {user.is_admin && (
                                            <span className="rounded-full bg-purple-100 px-2 py-0.5 text-xs text-purple-800 dark:bg-purple-950 dark:text-purple-200">
                                                admin
                                            </span>
                                        )}
                                        {user.suspended && (
                                            <span className="rounded-full bg-red-100 px-2 py-0.5 text-xs text-red-800 dark:bg-red-950 dark:text-red-200">
                                                suspended
                                            </span>
                                        )}
                                        {!user.is_admin && !user.suspended && (
                                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">active</span>
                                        )}
                                    </span>
                                </td>
                                <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {formatDateTime(user.created_at)}
                                </td>
                                <td className="px-3 py-2">
                                    <span className="flex justify-end gap-2 text-xs">
                                        {user.suspended ? (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.post(
                                                        `/admin/users/${user.id}/unsuspend`,
                                                        {},
                                                        { preserveScroll: true },
                                                    )
                                                }
                                                className="underline"
                                            >
                                                Unsuspend
                                            </button>
                                        ) : (
                                            user.id !== self_id && (
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        router.post(
                                                            `/admin/users/${user.id}/suspend`,
                                                            {},
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    className="text-red-600 underline dark:text-red-400"
                                                >
                                                    Suspend
                                                </button>
                                            )
                                        )}
                                        {user.id !== self_id && (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.patch(
                                                        `/admin/users/${user.id}/admin`,
                                                        { admin: !user.is_admin },
                                                        { preserveScroll: true },
                                                    )
                                                }
                                                className="underline"
                                            >
                                                {user.is_admin ? 'Remove admin' : 'Make admin'}
                                            </button>
                                        )}
                                    </span>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
