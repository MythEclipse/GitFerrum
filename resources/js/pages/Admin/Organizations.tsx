import { actions } from '../../support/actions';
import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { ActionButton, EmptyState, PageHeader, buttonClass } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { AdminOrganizationRow, SharedProps, formatDateTime } from '../../types';

interface Props extends SharedProps {
    organizations: AdminOrganizationRow[];
}

export default function AdminOrganizations({ organizations }: Props) {
    function remove(organization: AdminOrganizationRow) {
        if (confirm(`Delete organization ${organization.slug}?`)) {
            return actions.delete(`/admin/organizations/${organization.id}`);
        }
    }

    return (
        <AppLayout wide>
            <Head title="Admin organizations" />
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="organizations" />

            {organizations.length === 0 ? (
                <EmptyState
                    title="No organizations yet"
                    description="Organizations created by users will appear here."
                />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">Organization</th>
                                <th scope="col" data-numeric>
                                    Members
                                </th>
                                <th scope="col" data-numeric>
                                    Repositories
                                </th>
                                <th scope="col">Created</th>
                                <th scope="col">
                                    <span className="sr-only">Actions</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {organizations.map((organization) => (
                                <tr key={organization.id}>
                                    <td>
                                        <span className="font-medium">{organization.name}</span>
                                        <span className="ml-1.5 font-mono text-xs text-muted">{organization.slug}</span>
                                    </td>
                                    <td data-numeric>{organization.members}</td>
                                    <td data-numeric>{organization.repositories}</td>
                                    <td className="text-xs text-muted gf-tabular">
                                        {formatDateTime(organization.created_at)}
                                    </td>
                                    <td className="text-right">
                                        <ActionButton
                                            type="button"
                                            onClick={() => remove(organization)}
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
