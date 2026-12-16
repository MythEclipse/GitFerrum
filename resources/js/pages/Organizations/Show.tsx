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
        <AppLayout>
            <Head title={organization.name} />
            <div className="flex items-start gap-4">
                {organization.avatar_url ? (
                    <img src={organization.avatar_url} alt="" className="h-16 w-16 rounded-md object-cover" />
                ) : (
                    <span className="flex h-16 w-16 items-center justify-center rounded-md bg-[#f1f1ef] text-2xl font-medium uppercase dark:bg-[#262625]">
                        {organization.name.slice(0, 1)}
                    </span>
                )}
                <div className="min-w-0 flex-1">
                    <h1 className="text-lg font-medium">{organization.name}</h1>
                    <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">@{organization.slug}</p>
                    {organization.description && (
                        <p className="mt-2 whitespace-pre-line text-sm">{organization.description}</p>
                    )}
                </div>
                <div className="flex shrink-0 items-center gap-3 text-sm">
                    <Link href={`/organizations/${organization.slug}/teams`} className="hover:underline">
                        Teams
                    </Link>
                    {can_manage && (
                        <>
                            <Link href={`/organizations/${organization.slug}/edit`} className="hover:underline">
                                Edit
                            </Link>
                            <button
                                type="button"
                                onClick={() => {
                                    if (confirm(`Delete ${organization.name}?`)) {
                                        router.delete(`/organizations/${organization.slug}`);
                                    }
                                }}
                                className="text-red-600 hover:underline"
                            >
                                Delete
                            </button>
                        </>
                    )}
                </div>
            </div>

            <dl className="mt-6 grid grid-cols-2 gap-3 text-sm sm:grid-cols-5">
                {[
                    ['Members', stats.members],
                    ['Repositories', stats.repositories],
                    ['Teams', stats.teams],
                    ['Open issues', stats.open_issues],
                    ['Open pull requests', stats.open_pull_requests],
                ].map(([label, value]) => (
                    <div key={label} className="rounded-md border border-[#e3e3e0] px-3 py-2 dark:border-[#3E3E3A]">
                        <dt className="text-xs text-[#706f6c] dark:text-[#A1A09A]">{label}</dt>
                        <dd className="text-lg font-semibold">{value}</dd>
                    </div>
                ))}
            </dl>

            <h2 className="mt-8 mb-3 text-base font-medium">Repositories</h2>
            {repositories.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No repositories yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {repositories.map((repository) => (
                        <li key={repository.name} className="flex items-start gap-3 px-4 py-2">
                            <div className="min-w-0 flex-1">
                                <Link href={repository.url} className="font-medium hover:underline">
                                    {repository.name}
                                </Link>
                                <span className="ml-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {repository.visibility}
                                </span>
                                {repository.description && (
                                    <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {repository.description}
                                    </p>
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}

            {can_manage && (
                <form onSubmit={createRepository} className="mt-4 flex max-w-2xl flex-wrap items-end gap-2">
                    <div className="min-w-48 flex-1">
                        <Field label="New repository" error={repositoryForm.errors.name}>
                            <Input
                                value={repositoryForm.data.name}
                                onChange={(event) => repositoryForm.setData('name', event.target.value)}
                                placeholder="repository-name"
                            />
                        </Field>
                    </div>
                    <div className="min-w-48 flex-1">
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
                        className="rounded-md border border-[#e3e3e0] bg-white px-2 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    >
                        <option value="public">Public</option>
                        <option value="private">Private</option>
                    </select>
                    <SubmitButton disabled={repositoryForm.processing}>Create</SubmitButton>
                </form>
            )}

            <h2 className="mt-8 mb-3 text-base font-medium">Members</h2>
            <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                {members.map((member) => (
                    <li key={member.id} className="flex items-center gap-3 px-4 py-2">
                        <Link href={`/users/${member.username}`} className="font-medium hover:underline">
                            {member.username}
                        </Link>
                        {member.username === viewer_username && (
                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">you</span>
                        )}
                        <span className="ml-auto flex items-center gap-2">
                            {can_manage ? (
                                <select
                                    value={member.role}
                                    aria-label={`Role for ${member.username}`}
                                    onChange={(event) => changeRole(member.username, event.target.value)}
                                    className="rounded-md border border-[#e3e3e0] bg-white px-2 py-1 text-xs dark:border-[#3E3E3A] dark:bg-[#161615]"
                                >
                                    <option value="owner">Owner</option>
                                    <option value="member">Member</option>
                                </select>
                            ) : (
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">{member.role_label}</span>
                            )}
                            {can_manage && (
                                <button
                                    type="button"
                                    onClick={() => removeMember(member.username)}
                                    className="text-xs text-red-600 hover:underline"
                                >
                                    Remove
                                </button>
                            )}
                        </span>
                    </li>
                ))}
            </ul>

            {can_manage && (
                <form onSubmit={addMember} className="mt-4 flex max-w-xl flex-wrap items-end gap-2">
                    <div className="min-w-48 flex-1">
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
                        className="rounded-md border border-[#e3e3e0] bg-white px-2 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    >
                        <option value="member">Member</option>
                        <option value="owner">Owner</option>
                    </select>
                    <SubmitButton disabled={form.processing}>Add</SubmitButton>
                </form>
            )}

            {can_manage && (
                <div className="mt-6">
                    <h2 className="mb-3 text-base font-medium">Pending invitations</h2>
                    {invitations.length === 0 ? (
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No pending invitations.</p>
                    ) : (
                        <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                            {invitations.map((invitation) => (
                                <li key={invitation.id} className="flex items-center gap-2 px-4 py-2">
                                    <span className="font-medium">{invitation.username}</span>
                                    <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {invitation.role_label.toLowerCase()} · invited by {invitation.invited_by}
                                    </span>
                                    <button
                                        type="button"
                                        onClick={() => revokeInvitation(invitation.id)}
                                        className="ml-auto text-xs text-red-600 hover:underline"
                                    >
                                        Revoke
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                    <form onSubmit={invite} className="mt-4 flex max-w-xl flex-wrap items-end gap-2">
                        <div className="min-w-48 flex-1">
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
                            className="rounded-md border border-[#e3e3e0] bg-white px-2 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                        >
                            <option value="member">Member</option>
                            <option value="owner">Owner</option>
                        </select>
                        <SubmitButton disabled={invitationForm.processing}>Invite</SubmitButton>
                    </form>
                </div>
            )}

            <h2 className="mt-8 mb-3 text-base font-medium">Activity</h2>
            <ActivityFeed items={activity} />

            {canLeave && viewer_username && (
                <p className="mt-6 text-sm">
                    <button
                        type="button"
                        onClick={() => removeMember(viewer_username)}
                        className="text-red-600 hover:underline"
                    >
                        Leave organization
                    </button>
                </p>
            )}
        </AppLayout>
    );
}
