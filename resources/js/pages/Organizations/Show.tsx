import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ActivityFeed from '../../components/ActivityFeed';
import {
    ActionSelect,
    ActionButton,
    Avatar,
    Badge,
    Card,
    EmptyState,
    Field,
    Input,
    SubmitButton,
    buttonClass,
} from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import {
    ActivityItem,
    InvitationRow,
    OrganizationMemberRow,
    OrganizationRepositoryRow,
    OrganizationRow,
    SharedProps,
} from '../../types';

interface Props extends SharedProps {
    organization: OrganizationRow;
    members: OrganizationMemberRow[];
    invitations: InvitationRow[];
    activity: ActivityItem[];
    repositories: OrganizationRepositoryRow[];
    stats: {
        members: number;
        repositories: number;
        teams: number;
        open_issues: number;
        open_pull_requests: number;
    };
    can_manage: boolean;
    viewer_role: 'owner' | 'member' | null;
    viewer_username: string | null;
}

const selectClass =
    'min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none transition-[border-color,box-shadow] hover:border-line-strong focus:border-accent focus:ring-2 focus:ring-accent-ring';
const inlineSelect =
    'min-h-10 rounded-md border border-line bg-panel px-2 py-1 text-xs text-ink outline-none transition-[border-color,box-shadow] hover:border-line-strong focus:border-accent focus:ring-2 focus:ring-accent-ring';
const rowAction = buttonClass('ghost', 'sm', 'text-danger hover:bg-danger-soft hover:text-danger');

export default function OrganizationShow({
    organization,
    members,
    invitations,
    activity,
    repositories,
    stats,
    can_manage,
    viewer_role,
    viewer_username,
}: Props) {
    const form = useForm({ username: '', role: 'member' });
    const repositoryForm = useForm({ name: '', description: '', visibility: 'public' });
    const invitationForm = useForm({ username: '', role: 'member' });

    function invite(event: FormEvent) {
        event.preventDefault();
        invitationForm.post(`/organizations/${organization.slug}/invitations`, {
            preserveScroll: true,
            onSuccess: () => invitationForm.reset('username'),
        });
    }

    function revokeInvitation(id: number) {
        return actions.delete(`/organizations/${organization.slug}/invitations/${id}`, { preserveScroll: true });
    }

    function createRepository(event: FormEvent) {
        event.preventDefault();
        repositoryForm.post(`/organizations/${organization.slug}/repositories`, {
            preserveScroll: true,
            onSuccess: () => repositoryForm.reset(),
        });
    }

    function addMember(event: FormEvent) {
        event.preventDefault();
        form.post(`/organizations/${organization.slug}/members`, {
            preserveScroll: true,
            onSuccess: () => form.reset('username'),
        });
    }

    function changeRole(username: string, role: string) {
        return actions.put(
            `/organizations/${organization.slug}/members/${username}`,
            { role },
            { preserveScroll: true },
        );
    }

    function removeMember(username: string) {
        if (confirm(`Remove ${username} from ${organization.name}?`)) {
            return actions.delete(`/organizations/${organization.slug}/members/${username}`, { preserveScroll: true });
        }
    }

    const owners = members.filter((member) => member.role === 'owner').length;
    const canLeave = viewer_role !== null && !(viewer_role === 'owner' && owners <= 1);

    return (
        <AppLayout wide>
            <Head title={organization.name} />
            <header className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                <div className="flex min-w-0 items-start gap-4">
                    <Avatar name={organization.name} src={organization.avatar_url} size="lg" />
                    <div className="min-w-0 flex-1">
                        <h1 className="gf-page-title break-words">{organization.name}</h1>
                        <p className="font-mono text-xs text-faint">@{organization.slug}</p>
                        {organization.description && (
                            <p className="mt-2 text-sm whitespace-pre-line text-pretty text-muted">
                                {organization.description}
                            </p>
                        )}
                    </div>
                </div>
                <div className="flex shrink-0 flex-wrap items-center gap-2">
                    <Link href={`/organizations/${organization.slug}/teams`} className={buttonClass('secondary')}>
                        Teams
                    </Link>
                    {can_manage && (
                        <>
                            <Link
                                href={`/organizations/${organization.slug}/edit`}
                                className={buttonClass('secondary')}
                            >
                                Edit
                            </Link>
                            <ActionButton
                                type="button"
                                onClick={() => {
                                    if (confirm(`Delete ${organization.name}?`)) {
                                        return actions.delete(`/organizations/${organization.slug}`);
                                    }
                                }}
                                className={buttonClass('danger')}
                            >
                                Delete
                            </ActionButton>
                        </>
                    )}
                </div>
            </header>

            <dl className="mb-8 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
                {[
                    ['Members', stats.members],
                    ['Repositories', stats.repositories],
                    ['Teams', stats.teams],
                    ['Open issues', stats.open_issues],
                    ['Open pull requests', stats.open_pull_requests],
                ].map(([label, value]) => (
                    <Card key={label} className="p-4">
                        <dt className="gf-eyebrow">{label}</dt>
                        <dd className="mt-1 text-2xl font-semibold gf-tabular">{value}</dd>
                    </Card>
                ))}
            </dl>

            <div className="grid gap-6 lg:grid-cols-2">
                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">Repositories</h2>
                    {repositories.length === 0 ? (
                        <EmptyState
                            className="mt-3"
                            title="No repositories yet"
                            description="Create the first repository for this organization below."
                        />
                    ) : (
                        <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
                            {repositories.map((repository) => (
                                <li key={repository.name} className="px-4 py-3">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Link
                                            href={repository.url}
                                            className="font-medium text-ink hover:text-accent hover:underline"
                                        >
                                            {repository.name}
                                        </Link>
                                        <Badge tone={repository.visibility === 'public' ? 'ok' : 'neutral'}>
                                            {repository.visibility}
                                        </Badge>
                                    </div>
                                    {repository.description && (
                                        <p className="mt-0.5 text-xs text-muted">{repository.description}</p>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                    {can_manage && (
                        <form
                            onSubmit={createRepository}
                            className="mt-4 flex flex-wrap items-end gap-3"
                            aria-busy={repositoryForm.processing}
                        >
                            <div className="min-w-40 flex-1">
                                <Field label="New repository" error={repositoryForm.errors.name}>
                                    <Input
                                        value={repositoryForm.data.name}
                                        onChange={(event) => repositoryForm.setData('name', event.target.value)}
                                        placeholder="repository-name"
                                    />
                                </Field>
                            </div>
                            <div className="min-w-40 flex-1">
                                <Field label="Description" error={repositoryForm.errors.description}>
                                    <Input
                                        value={repositoryForm.data.description}
                                        onChange={(event) => repositoryForm.setData('description', event.target.value)}
                                    />
                                </Field>
                            </div>
                            <select
                                value={repositoryForm.data.visibility}
                                aria-label="Repository visibility"
                                onChange={(event) => repositoryForm.setData('visibility', event.target.value)}
                                className={selectClass}
                            >
                                <option value="public">Public</option>
                                <option value="private">Private</option>
                            </select>
                            <SubmitButton
                                type="submit"
                                disabled={repositoryForm.processing}
                                aria-busy={repositoryForm.processing}
                            >
                                Create
                            </SubmitButton>
                        </form>
                    )}
                </Card>

                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">Members</h2>
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
                        {members.map((member) => (
                            <li key={member.id} className="flex flex-wrap items-center gap-2 px-4 py-2.5">
                                <Avatar name={member.username} size="sm" />
                                <Link
                                    href={`/users/${member.username}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {member.username}
                                </Link>
                                {member.username === viewer_username && <Badge tone="accent">you</Badge>}
                                <span className="ml-auto flex items-center gap-2">
                                    {can_manage ? (
                                        <ActionSelect
                                            value={member.role}
                                            aria-label={`Role for ${member.username}`}
                                            onChange={(event) => changeRole(member.username, event.target.value)}
                                            className={inlineSelect}
                                        >
                                            <option value="owner">Owner</option>
                                            <option value="member">Member</option>
                                        </ActionSelect>
                                    ) : (
                                        <Badge tone={member.role === 'owner' ? 'accent' : 'neutral'}>
                                            {member.role_label}
                                        </Badge>
                                    )}
                                    {can_manage && (
                                        <ActionButton
                                            type="button"
                                            onClick={() => removeMember(member.username)}
                                            className={rowAction}
                                        >
                                            Remove
                                        </ActionButton>
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                    {can_manage && (
                        <form
                            onSubmit={addMember}
                            className="mt-4 flex flex-wrap items-end gap-3"
                            aria-busy={form.processing}
                        >
                            <div className="min-w-40 flex-1">
                                <Field label="Add member" error={form.errors.username}>
                                    <Input
                                        value={form.data.username}
                                        onChange={(event) => form.setData('username', event.target.value)}
                                        placeholder="username"
                                    />
                                </Field>
                            </div>
                            <select
                                value={form.data.role}
                                aria-label="Member role"
                                onChange={(event) => form.setData('role', event.target.value)}
                                className={selectClass}
                            >
                                <option value="member">Member</option>
                                <option value="owner">Owner</option>
                            </select>
                            <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                                Add
                            </SubmitButton>
                        </form>
                    )}
                </Card>
            </div>

            {can_manage && (
                <Card className="mt-6 p-4 sm:p-5">
                    <h2 className="gf-section-title">Pending invitations</h2>
                    {invitations.length === 0 ? (
                        <EmptyState
                            className="mt-3"
                            title="No pending invitations"
                            description="Invite a user by username below."
                        />
                    ) : (
                        <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
                            {invitations.map((invitation) => (
                                <li key={invitation.id} className="flex flex-wrap items-center gap-2 px-4 py-2.5">
                                    <Avatar name={invitation.username} size="sm" />
                                    <span className="font-medium">{invitation.username}</span>
                                    <Badge tone={invitation.role === 'owner' ? 'accent' : 'neutral'}>
                                        {invitation.role_label}
                                    </Badge>
                                    <span className="text-xs text-muted">invited by {invitation.invited_by}</span>
                                    <ActionButton
                                        type="button"
                                        onClick={() => revokeInvitation(invitation.id)}
                                        className={`ml-auto ${rowAction}`}
                                    >
                                        Revoke
                                    </ActionButton>
                                </li>
                            ))}
                        </ul>
                    )}
                    <form
                        onSubmit={invite}
                        className="mt-4 flex flex-wrap items-end gap-3"
                        aria-busy={invitationForm.processing}
                    >
                        <div className="min-w-40 flex-1">
                            <Field label="Invite user" error={invitationForm.errors.username}>
                                <Input
                                    value={invitationForm.data.username}
                                    onChange={(event) => invitationForm.setData('username', event.target.value)}
                                    placeholder="username"
                                />
                            </Field>
                        </div>
                        <select
                            value={invitationForm.data.role}
                            aria-label="Invitation role"
                            onChange={(event) => invitationForm.setData('role', event.target.value)}
                            className={selectClass}
                        >
                            <option value="member">Member</option>
                            <option value="owner">Owner</option>
                        </select>
                        <SubmitButton
                            type="submit"
                            disabled={invitationForm.processing}
                            aria-busy={invitationForm.processing}
                        >
                            Invite
                        </SubmitButton>
                    </form>
                </Card>
            )}

            <Card className="mt-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Activity</h2>
                <div className="mt-3">
                    <ActivityFeed items={activity} />
                </div>
            </Card>

            {canLeave && viewer_username && (
                <div className="mt-6">
                    <ActionButton
                        type="button"
                        onClick={() => removeMember(viewer_username)}
                        className={buttonClass('danger')}
                    >
                        Leave organization
                    </ActionButton>
                </div>
            )}
        </AppLayout>
    );
}
