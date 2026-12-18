import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import ActivityFeed from '../../components/ActivityFeed';
import { Field, Input, SubmitButton } from '../../components/Form';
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

const card = 'rounded-lg border border-line bg-panel p-4 sm:p-5';
const selectClass =
    'min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none focus:border-accent';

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
        router.delete(`/organizations/${organization.slug}/invitations/${id}`, { preserveScroll: true });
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
        router.put(`/organizations/${organization.slug}/members/${username}`, { role }, { preserveScroll: true });
    }

    function removeMember(username: string) {
        if (confirm(`Remove ${username} from ${organization.name}?`)) {
            router.delete(`/organizations/${organization.slug}/members/${username}`, { preserveScroll: true });
        }
    }

    const owners = members.filter((member) => member.role === 'owner').length;
    const canLeave = viewer_role !== null && !(viewer_role === 'owner' && owners <= 1);

    return (
        <AppLayout wide>
            <Head title={organization.name} />
            <div className="mb-6 flex flex-wrap items-start gap-4">
                {organization.avatar_url ? (
                    <img
                        src={organization.avatar_url}
                        alt=""
                        className="size-16 shrink-0 rounded-lg border border-line object-cover"
                    />
                ) : (
                    <span className="grid size-16 shrink-0 place-items-center rounded-lg bg-sunken text-2xl font-semibold text-muted uppercase">
                        {organization.name.slice(0, 1)}
                    </span>
                )}
                <div className="min-w-0 flex-1">
                    <h1 className="text-2xl font-semibold break-words">{organization.name}</h1>
                    <p className="font-mono text-xs text-faint">@{organization.slug}</p>
                    {organization.description && (
                        <p className="mt-2 text-sm whitespace-pre-line text-pretty text-muted">
                            {organization.description}
                        </p>
                    )}
                </div>
                <div className="flex shrink-0 flex-wrap items-center gap-2 text-sm">
                    <Link
                        href={`/organizations/${organization.slug}/teams`}
                        className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                    >
                        Teams
                    </Link>
                    {can_manage && (
                        <>
                            <Link
                                href={`/organizations/${organization.slug}/edit`}
                                className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                Edit
                            </Link>
                            <button
                                type="button"
                                onClick={() => {
                                    if (confirm(`Delete ${organization.name}?`)) {
                                        router.delete(`/organizations/${organization.slug}`);
                                    }
                                }}
                                className="inline-flex min-h-10 items-center rounded-md px-3 font-medium text-danger hover:bg-danger-soft"
                            >
                                Delete
                            </button>
                        </>
                    )}
                </div>
            </div>

            <dl className="mb-8 grid grid-cols-2 gap-px overflow-hidden rounded-lg border border-line bg-line sm:grid-cols-5">
                {[
                    ['Members', stats.members],
                    ['Repositories', stats.repositories],
                    ['Teams', stats.teams],
                    ['Open issues', stats.open_issues],
                    ['Open pull requests', stats.open_pull_requests],
                ].map(([label, value]) => (
                    <div key={label} className="bg-panel px-4 py-3">
                        <dt className="text-xs text-muted">{label}</dt>
                        <dd className="mt-0.5 text-xl font-semibold tabular-nums">{value}</dd>
                    </div>
                ))}
            </dl>

            <div className="grid gap-6 lg:grid-cols-2">
                <section className={card}>
                    <h2 className="text-base font-semibold">Repositories</h2>
                    {repositories.length === 0 ? (
                        <p className="mt-3 rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                            No repositories yet.
                        </p>
                    ) : (
                        <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                            {repositories.map((repository) => (
                                <li key={repository.name} className="px-4 py-3">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Link
                                            href={repository.url}
                                            className="font-medium text-ink hover:text-accent hover:underline"
                                        >
                                            {repository.name}
                                        </Link>
                                        <span className="rounded-full border border-line px-2 py-0.5 text-xs text-muted">
                                            {repository.visibility}
                                        </span>
                                    </div>
                                    {repository.description && (
                                        <p className="mt-0.5 text-xs text-muted">{repository.description}</p>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                    {can_manage && (
                        <form onSubmit={createRepository} className="mt-4 flex flex-wrap items-end gap-3">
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
                            <SubmitButton disabled={repositoryForm.processing}>Create</SubmitButton>
                        </form>
                    )}
                </section>

                <section className={card}>
                    <h2 className="text-base font-semibold">Members</h2>
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                        {members.map((member) => (
                            <li key={member.id} className="flex flex-wrap items-center gap-2 px-4 py-2.5">
                                <Link
                                    href={`/users/${member.username}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {member.username}
                                </Link>
                                {member.username === viewer_username && (
                                    <span className="rounded-full bg-accent-soft px-2 py-0.5 text-xs font-medium text-accent">
                                        you
                                    </span>
                                )}
                                <span className="ml-auto flex items-center gap-2">
                                    {can_manage ? (
                                        <select
                                            value={member.role}
                                            aria-label={`Role for ${member.username}`}
                                            onChange={(event) => changeRole(member.username, event.target.value)}
                                            className="min-h-8 rounded-md border border-line bg-panel px-2 py-1 text-xs text-ink outline-none focus:border-accent"
                                        >
                                            <option value="owner">Owner</option>
                                            <option value="member">Member</option>
                                        </select>
                                    ) : (
                                        <span className="text-xs text-muted">{member.role_label}</span>
                                    )}
                                    {can_manage && (
                                        <button
                                            type="button"
                                            onClick={() => removeMember(member.username)}
                                            className="inline-flex min-h-8 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft"
                                        >
                                            Remove
                                        </button>
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                    {can_manage && (
                        <form onSubmit={addMember} className="mt-4 flex flex-wrap items-end gap-3">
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
                            <SubmitButton disabled={form.processing}>Add</SubmitButton>
                        </form>
                    )}
                </section>
            </div>

            {can_manage && (
                <section className={`mt-6 ${card}`}>
                    <h2 className="text-base font-semibold">Pending invitations</h2>
                    {invitations.length === 0 ? (
                        <p className="mt-3 rounded-lg border border-dashed border-line px-4 py-6 text-center text-sm text-muted">
                            No pending invitations.
                        </p>
                    ) : (
                        <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                            {invitations.map((invitation) => (
                                <li key={invitation.id} className="flex flex-wrap items-center gap-2 px-4 py-2.5">
                                    <span className="font-medium">{invitation.username}</span>
                                    <span className="text-xs text-muted">
                                        {invitation.role_label.toLowerCase()} · invited by {invitation.invited_by}
                                    </span>
                                    <button
                                        type="button"
                                        onClick={() => revokeInvitation(invitation.id)}
                                        className="ml-auto inline-flex min-h-8 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft"
                                    >
                                        Revoke
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                    <form onSubmit={invite} className="mt-4 flex flex-wrap items-end gap-3">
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
                        <SubmitButton disabled={invitationForm.processing}>Invite</SubmitButton>
                    </form>
                </section>
            )}

            <section className={`mt-6 ${card}`}>
                <h2 className="text-base font-semibold">Activity</h2>
                <div className="mt-3">
                    <ActivityFeed items={activity} />
                </div>
            </section>

            {canLeave && viewer_username && (
                <p className="mt-6">
                    <button
                        type="button"
                        onClick={() => removeMember(viewer_username)}
                        className="inline-flex min-h-10 items-center rounded-md border border-danger/40 bg-panel px-4 text-sm font-medium text-danger hover:bg-danger-soft"
                    >
                        Leave organization
                    </button>
                </p>
            )}
        </AppLayout>
    );
}
