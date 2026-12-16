import { Head, Link, router } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import { MyInvitationRow, OrganizationRow, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    organizations: OrganizationRow[];
    invitations: MyInvitationRow[];
    signed_in: boolean;
}

export default function OrganizationIndex({ organizations, invitations, signed_in }: Props) {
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

            {invitations.length > 0 && (
                <>
                    <h2 className="mb-3 text-base font-medium">Invitations</h2>
                    <ul className="mb-6 divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                        {invitations.map((invitation) => (
                            <li key={invitation.id} className="flex flex-wrap items-center gap-2 px-4 py-2">
                                <span>
                                    <Link
                                        href={`/organizations/${invitation.organization_slug}`}
                                        className="font-medium hover:underline"
                                    >
                                        {invitation.organization_name}
                                    </Link>{' '}
                                    invited you as {invitation.role_label.toLowerCase()} (from {invitation.invited_by})
                                </span>
                                <span className="ml-auto flex items-center gap-2">
                                    <button
                                        type="button"
                                        onClick={() => router.post(`/invitations/${invitation.id}/accept`)}
                                        className="rounded-md bg-[#1b1b18] px-2 py-1 text-xs text-white dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
                                    >
                                        Accept
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => router.delete(`/invitations/${invitation.id}`)}
                                        className="text-xs text-red-600 hover:underline"
                                    >
                                        Decline
                                    </button>
                                </span>
                            </li>
                        ))}
                    </ul>
                </>
            )}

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
