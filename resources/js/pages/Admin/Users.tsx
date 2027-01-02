import { actions } from '../../support/actions';
import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { ActionButton, Avatar, Badge, EmptyState, PageHeader, buttonClass } from '../../components/Form';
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
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="users" />

            {users.length === 0 ? (
                <EmptyState title="No users yet" description="Registered accounts will appear here." />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">User</th>
                                <th scope="col">Email</th>
                                <th scope="col">Status</th>
                                <th scope="col">Joined</th>
                                <th scope="col">
                                    <span className="sr-only">Actions</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {users.map((user) => (
                                <tr key={user.id}>
                                    <td>
                                        <span className="flex items-center gap-2">
                                            <Avatar name={user.username} size="sm" />
                                            <span className="font-medium">{user.username}</span>
                                            <span className="text-xs text-muted">{user.name}</span>
                                        </span>
                                    </td>
                                    <td className="text-muted">{user.email}</td>
                                    <td>
                                        <span className="flex flex-wrap gap-1">
                                            {user.is_admin && <Badge tone="info">admin</Badge>}
                                            {user.suspended && <Badge tone="danger">suspended</Badge>}
                                            {!user.suspended && <Badge tone="ok">active</Badge>}
                                        </span>
                                    </td>
                                    <td className="text-xs text-muted gf-tabular">{formatDateTime(user.created_at)}</td>
                                    <td>
                                        <span className="flex justify-end gap-1.5 text-xs">
                                            {user.suspended ? (
                                                <ActionButton
                                                    type="button"
                                                    onClick={() =>
                                                        actions.post(
                                                            `/admin/users/${user.id}/unsuspend`,
                                                            {},
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    className={buttonClass('ghost', 'sm')}
                                                >
                                                    Unsuspend
                                                </ActionButton>
                                            ) : (
                                                user.id !== self_id && (
                                                    <ActionButton
                                                        type="button"
                                                        onClick={() =>
                                                            actions.post(
                                                                `/admin/users/${user.id}/suspend`,
                                                                {},
                                                                { preserveScroll: true },
                                                            )
                                                        }
                                                        className={buttonClass(
                                                            'ghost',
                                                            'sm',
                                                            'text-danger hover:bg-danger-soft hover:text-danger',
                                                        )}
                                                    >
                                                        Suspend
                                                    </ActionButton>
                                                )
                                            )}
                                            {user.id !== self_id && (
                                                <ActionButton
                                                    type="button"
                                                    onClick={() =>
                                                        actions.patch(
                                                            `/admin/users/${user.id}/admin`,
                                                            { admin: !user.is_admin },
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                    className={buttonClass('ghost', 'sm')}
                                                >
                                                    {user.is_admin ? 'Remove admin' : 'Make admin'}
                                                </ActionButton>
                                            )}
                                        </span>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
