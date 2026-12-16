import { Head, Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import { OrganizationRow, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    organizations: OrganizationRow[];
    signed_in: boolean;
}

export default function OrganizationIndex({ organizations, signed_in }: Props) {
    useShared<SharedProps>();

    return (
        <AppLayout>
            <Head title="Organizations" />
            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-lg font-medium">Organizations</h1>
                {signed_in && (
                    <Link
                        href="/organizations/new"
                        className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-sm text-white dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
                    >
                        New organization
                    </Link>
                )}
            </div>

            {organizations.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No organizations yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {organizations.map((organization) => (
                        <li key={organization.slug} className="flex items-start gap-3 px-4 py-3">
                            {organization.avatar_url ? (
                                <img src={organization.avatar_url} alt="" className="h-9 w-9 rounded-md object-cover" />
                            ) : (
                                <span className="flex h-9 w-9 items-center justify-center rounded-md bg-[#f1f1ef] text-sm font-medium uppercase dark:bg-[#262625]">
                                    {organization.name.slice(0, 1)}
                                </span>
                            )}
                            <div className="min-w-0">
                                <Link
                                    href={`/organizations/${organization.slug}`}
                                    className="font-medium hover:underline"
                                >
                                    {organization.name}
                                </Link>
                                <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">{organization.slug}</p>
                                {organization.description && (
                                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                        {organization.description}
                                    </p>
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
