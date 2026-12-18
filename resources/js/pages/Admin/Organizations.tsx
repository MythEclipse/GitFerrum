import { Head, router } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import AppLayout from '../../layouts/AppLayout';
import { AdminOrganizationRow, SharedProps, formatDateTime } from '../../types';

interface Props extends SharedProps {
    organizations: AdminOrganizationRow[];
}

export default function AdminOrganizations({ organizations }: Props) {
    function remove(organization: AdminOrganizationRow) {
        if (confirm(`Delete organization ${organization.slug}?`)) {
            router.delete(`/admin/organizations/${organization.id}`);
        }
    }

    return (
        <AppLayout wide>
            <Head title="Admin organizations" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="organizations" />

            {organizations.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No organizations yet.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                    <table className="w-full text-sm whitespace-nowrap">
                        <thead className="bg-sunken text-left text-xs text-muted">
                            <tr>
                                <th className="px-4 py-2.5">Organization</th>
                                <th className="px-4 py-2.5">Members</th>
                                <th className="px-4 py-2.5">Repositories</th>
                                <th className="px-4 py-2.5">Created</th>
                                <th className="px-4 py-2.5" />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {organizations.map((organization) => (
                                <tr key={organization.id}>
                                    <td className="px-4 py-2.5">
                                        <span className="font-medium">{organization.name}</span>
                                        <span className="ml-1 text-xs text-muted">{organization.slug}</span>
                                    </td>
                                    <td className="px-4 py-2.5">{organization.members}</td>
                                    <td className="px-4 py-2.5">{organization.repositories}</td>
                                    <td className="px-4 py-2.5 text-xs text-muted">
                                        {formatDateTime(organization.created_at)}
                                    </td>
                                    <td className="px-4 py-2.5 text-right">
                                        <button
                                            type="button"
                                            onClick={() => remove(organization)}
                                            className="text-xs text-danger hover:underline"
                                        >
                                            Delete
                                        </button>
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
