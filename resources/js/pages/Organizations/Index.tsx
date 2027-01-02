import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import { ActionButton, Avatar, Card, EmptyState, PageHeader, buttonClass } from '../../components/Form';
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
            <PageHeader
                eyebrow="Teams"
                title="Organizations"
                actions={
                    signed_in ? (
                        <Link href="/organizations/new" className={buttonClass('primary')}>
                            New organization
                        </Link>
                    ) : undefined
                }
            />

            {invitations.length > 0 && (
                <section className="mb-8">
                    <h2 className="gf-section-title mb-3">Invitations</h2>
                    <Card>
                        <ul className="divide-y divide-line text-sm">
                            {invitations.map((invitation) => (
                                <li key={invitation.id} className="flex flex-wrap items-center gap-3 px-4 py-3">
                                    <Avatar name={invitation.organization_name} size="sm" />
                                    <span className="min-w-0 flex-1">
                                        <Link
                                            href={`/organizations/${invitation.organization_slug}`}
                                            className="font-medium text-ink hover:text-accent hover:underline"
                                        >
                                            {invitation.organization_name}
                                        </Link>{' '}
                                        <span className="text-muted">
                                            invited you as {invitation.role_label.toLowerCase()} (from{' '}
                                            {invitation.invited_by})
                                        </span>
                                    </span>
                                    <span className="flex items-center gap-2">
                                        <ActionButton
                                            type="button"
                                            onClick={() => actions.post(`/invitations/${invitation.id}/accept`)}
                                            className={buttonClass('primary', 'sm')}
                                        >
                                            Accept
                                        </ActionButton>
                                        <ActionButton
                                            type="button"
                                            onClick={() => actions.delete(`/invitations/${invitation.id}`)}
                                            className={buttonClass(
                                                'ghost',
                                                'sm',
                                                'text-danger hover:bg-danger-soft hover:text-danger',
                                            )}
                                        >
                                            Decline
                                        </ActionButton>
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </Card>
                </section>
            )}

            {organizations.length === 0 ? (
                <EmptyState
                    title="No organizations yet"
                    description="An organization groups repositories, members and teams under one name."
                />
            ) : (
                <ul className="grid gap-3 sm:grid-cols-2">
                    {organizations.map((organization) => (
                        <li key={organization.slug}>
                            <Card hover className="h-full p-4">
                                <div className="flex items-start gap-3">
                                    <Avatar name={organization.name} src={organization.avatar_url} size="lg" />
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
                                </div>
                            </Card>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
