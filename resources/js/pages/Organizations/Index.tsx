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
            <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
                <div>
                    <p className="text-xs font-medium tracking-wide text-faint uppercase">Teams</p>
                    <h1 className="mt-1 text-2xl font-semibold">Organizations</h1>
                </div>
                {signed_in && (
                    <Link
                        href="/organizations/new"
                        className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                    >
                        New organization
                    </Link>
                )}
            </div>

            {invitations.length > 0 && (
                <section className="mb-8">
                    <h2 className="mb-3 text-lg font-semibold">Invitations</h2>
                    <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel text-sm">
                        {invitations.map((invitation) => (
                            <li key={invitation.id} className="flex flex-wrap items-center gap-2 px-4 py-3">
                                <span className="min-w-0 flex-1">
                                    <Link
                                        href={`/organizations/${invitation.organization_slug}`}
                                        className="font-medium hover:underline"
                                    >
                                        {invitation.organization_name}
                                    </Link>{' '}
                                    invited you as {invitation.role_label.toLowerCase()} (from {invitation.invited_by})
                                </span>
                                <span className="flex items-center gap-2">
                                    <button
                                        type="button"
                                        onClick={() => router.post(`/invitations/${invitation.id}/accept`)}
                                        className="inline-flex min-h-9 items-center rounded-md bg-accent px-3 text-xs font-medium text-on-accent transition-colors hover:bg-accent-hover"
                                    >
                                        Accept
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => router.delete(`/invitations/${invitation.id}`)}
                                        className="inline-flex min-h-9 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft"
                                    >
                                        Decline
                                    </button>
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {organizations.length === 0 ? (
                <div className="rounded-lg border border-dashed border-line px-4 py-10 text-center">
                    <p className="text-sm font-medium">No organizations yet.</p>
                    <p className="mt-1 text-sm text-muted">
                        An organization groups repositories, members and teams under one name.
                    </p>
                </div>
            ) : (
                <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel">
                    {organizations.map((organization) => (
                        <li
                            key={organization.slug}
                            className="flex items-start gap-3 px-4 py-3.5 transition-colors hover:bg-sunken/60"
                        >
                            {organization.avatar_url ? (
                                <img
                                    src={organization.avatar_url}
                                    alt=""
                                    className="size-9 shrink-0 rounded-md border border-line object-cover"
                                />
                            ) : (
                                <span className="grid size-9 shrink-0 place-items-center rounded-md bg-sunken text-sm font-semibold text-muted uppercase">
                                    {organization.name.slice(0, 1)}
                                </span>
                            )}
                            <div className="min-w-0">
                                <Link
                                    href={`/organizations/${organization.slug}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {organization.name}
                                </Link>
                                <p className="font-mono text-xs text-faint">{organization.slug}</p>
                                {organization.description && (
                                    <p className="mt-1 text-sm text-muted">{organization.description}</p>
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
