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
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No organizations yet.</p>
            ) : (
                <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                    <table className="w-full text-sm">
                        <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                            <tr>
                                <th className="px-3 py-2">Organization</th>
                                <th className="px-3 py-2">Members</th>
                                <th className="px-3 py-2">Repositories</th>
                                <th className="px-3 py-2">Created</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                            {organizations.map((organization) => (
                                <tr key={organization.id}>
                                    <td className="px-3 py-2">
                                        <span className="font-medium">{organization.name}</span>
                                        <span className="ml-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                            {organization.slug}
                                        </span>
                                    </td>
                                    <td className="px-3 py-2">{organization.members}</td>
                                    <td className="px-3 py-2">{organization.repositories}</td>
                                    <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {formatDateTime(organization.created_at)}
                                    </td>
                                    <td className="px-3 py-2 text-right">
                                        <button
                                            type="button"
                                            onClick={() => remove(organization)}
                                            className="text-xs text-red-600 hover:underline"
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
