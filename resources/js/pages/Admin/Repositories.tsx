import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { ActionButton, Badge, EmptyState, PageHeader, buttonClass } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { AdminRepositoryRow, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repositories: AdminRepositoryRow[];
}

export default function AdminRepositories({ repositories }: Props) {
    useShared<Props>();

    function remove(row: AdminRepositoryRow) {
        if (confirm(`Delete ${row.owner}/${row.name} and its Git data? This cannot be undone.`)) {
            return actions.delete(`/admin/repositories/${row.id}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title="Admin repositories" />
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="repositories" />

            {repositories.length === 0 ? (
                <EmptyState title="No repositories" description="Repositories created by users will appear here." />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">Repository</th>
                                <th scope="col">Visibility</th>
                                <th scope="col">Created</th>
                                <th scope="col">
                                    <span className="sr-only">Actions</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {repositories.map((row) => (
                                <tr key={row.id}>
                                    <td>
                                        <span className="flex items-center gap-2">
                                            <Link
                                                href={`/${row.owner}/${row.name}`}
                                                className="font-medium text-ink hover:text-accent hover:underline"
                                            >
                                                {row.owner}/{row.name}
                                            </Link>
                                            {row.archived && <Badge tone="neutral">archived</Badge>}
                                        </span>
                                    </td>
                                    <td>
                                        <Badge tone={row.visibility === 'public' ? 'ok' : 'neutral'}>
                                            {row.visibility}
                                        </Badge>
                                    </td>
                                    <td className="text-xs text-muted gf-tabular">{formatDateTime(row.created_at)}</td>
                                    <td className="text-right">
                                        <ActionButton
                                            type="button"
                                            onClick={() => remove(row)}
                                            className={buttonClass(
                                                'ghost',
                                                'sm',
                                                'text-danger hover:bg-danger-soft hover:text-danger',
                                            )}
                                        >
                                            Delete
                                        </ActionButton>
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
