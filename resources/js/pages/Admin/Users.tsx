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

            <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                <table className="w-full text-sm whitespace-nowrap">
                    <thead className="bg-sunken text-left text-xs text-muted">
                        <tr>
                            <th className="px-4 py-2.5">User</th>
                            <th className="px-4 py-2.5">Email</th>
                            <th className="px-4 py-2.5">Status</th>
                            <th className="px-4 py-2.5">Joined</th>
                            <th className="px-4 py-2.5" />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-line">
                        {users.map((user) => (
                            <tr key={user.id} className="transition-colors hover:bg-sunken/50">
                                <td className="px-4 py-2.5">
                                    <span className="font-medium">{user.username}</span>
                                    <span className="ml-1 text-xs text-muted">{user.name}</span>
                                </td>
                                <td className="px-4 py-2.5 text-muted">{user.email}</td>
                                <td className="px-4 py-2.5">
                                    <span className="flex flex-wrap gap-1">
                                        {user.is_admin && (
                                            <span className="rounded-full bg-info-soft px-2 py-0.5 text-xs text-info">
                                                admin
                                            </span>
                                        )}
                                        {user.suspended && (
                                            <span className="rounded-full bg-danger-soft px-2 py-0.5 text-xs text-danger">
                                                suspended
                                            </span>
                                        )}
                                        {!user.suspended && (
                                            <span className="rounded-full bg-ok-soft px-2 py-0.5 text-xs text-ok">
                                                active
                                            </span>
                                        )}
                                    </span>
                                </td>
                                <td className="px-4 py-2.5 text-xs text-muted">{formatDateTime(user.created_at)}</td>
                                <td className="px-4 py-2.5">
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
                                                    className="text-danger underline"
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
