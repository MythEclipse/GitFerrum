import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { OrganizationRow, SharedProps, TeamMemberRow, TeamRepositoryRow, TeamRow } from '../../types';

interface Props extends SharedProps {
    organization: OrganizationRow;
    team: TeamRow;
    members: TeamMemberRow[];
    repositories: TeamRepositoryRow[];
    organization_repositories: string[];
    can_manage: boolean;
    is_owner: boolean;
    viewer_username: string | null;
}

export default function TeamShow({
    organization,
    team,
    members,
    repositories,
    organization_repositories,
    can_manage,
    is_owner,
    viewer_username,
}: Props) {
    const teamBase = `/organizations/${organization.slug}/teams/${team.slug}`;
    const editForm = useForm({ name: team.name, description: team.description ?? '' });
    const memberForm = useForm({ username: '', role: 'member' });
    const grantForm = useForm({
        repository: organization_repositories[0] ?? '',
        role: 'read',
    });
    const [confirmDelete, setConfirmDelete] = useState(false);

    function saveTeam(event: FormEvent) {
        event.preventDefault();
        editForm.put(teamBase);
    }

    function addMember(event: FormEvent) {
        event.preventDefault();
        memberForm.post(`${teamBase}/members`, {
            preserveScroll: true,
            onSuccess: () => memberForm.reset('username'),
        });
    }

    function changeRole(username: string, role: string) {
        router.put(`${teamBase}/members/${username}`, { role }, { preserveScroll: true });
    }

    function removeMember(username: string) {
        if (confirm(`Remove ${username} from ${team.name}?`)) {
            router.delete(`${teamBase}/members/${username}`, { preserveScroll: true });
        }
    }

    function grantRepository(event: FormEvent) {
        event.preventDefault();
        grantForm.post(`${teamBase}/repositories`, { preserveScroll: true });
    }

    function changeRepositoryRole(repository: string, role: string) {
        router.post(`${teamBase}/repositories`, { repository, role }, { preserveScroll: true });
    }

    function revokeRepository(repository: string) {
        if (confirm(`Remove team access to ${repository}?`)) {
            router.delete(`${teamBase}/repositories/${repository}`, { preserveScroll: true });
        }
    }

    function destroyTeam() {
        if (!confirmDelete) {
            setConfirmDelete(true);
            return;
        }
        router.delete(teamBase);
    }

    return (
        <AppLayout>
            <Head title={`${team.name} · ${organization.name}`} />
            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                <Link href={`/organizations/${organization.slug}`} className="hover:underline">
                    {organization.name}
                </Link>{' '}
                /{' '}
                <Link href={`/organizations/${organization.slug}/teams`} className="hover:underline">
                    Teams
                </Link>{' '}
                / {team.name}
            </p>
            <h1 className="mt-1 text-lg font-medium">{team.name}</h1>
            {team.description && <p className="mt-2 text-sm">{team.description}</p>}

            {can_manage && (
                <form onSubmit={saveTeam} className="mt-4 flex max-w-2xl flex-wrap items-end gap-2">
                    <div className="min-w-48 flex-1">
                        <Field label="Name" error={editForm.errors.name}>
                            <Input
                                value={editForm.data.name}
                                onChange={(event) => editForm.setData('name', event.target.value)}
                            />
                        </Field>
                    </div>
                    <div className="min-w-48 flex-1">
                        <Field label="Description" error={editForm.errors.description}>
                            <Input
                                value={editForm.data.description}
                                onChange={(event) => editForm.setData('description', event.target.value)}
                            />
                        </Field>
                    </div>
                    <SubmitButton disabled={editForm.processing}>Save team</SubmitButton>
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
                                    <option value="maintainer">Maintainer</option>
                                    <option value="member">Member</option>
                                </select>
                            ) : (
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">{member.role_label}</span>
                            )}
                            {(can_manage || member.username === viewer_username) && (
                                <button
                                    type="button"
                                    onClick={() => removeMember(member.username)}
                                    className="text-xs text-red-600 hover:underline"
                                >
                                    {member.username === viewer_username && !can_manage ? 'Leave' : 'Remove'}
                                </button>
                            )}
                        </span>
                    </li>
                ))}
            </ul>

            {can_manage && (
                <form onSubmit={addMember} className="mt-4 flex max-w-xl flex-wrap items-end gap-2">
                    <div className="min-w-48 flex-1">
                        <Field label="Add member" error={memberForm.errors.username}>
                            <Input
                                value={memberForm.data.username}
                                onChange={(event) => memberForm.setData('username', event.target.value)}
                                placeholder="username"
                            />
                        </Field>
                    </div>
                    <select
                        value={memberForm.data.role}
                        aria-label="Team role"
                        onChange={(event) => memberForm.setData('role', event.target.value)}
                        className="rounded-md border border-[#e3e3e0] bg-white px-2 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    >
                        <option value="member">Member</option>
                        <option value="maintainer">Maintainer</option>
                    </select>
                    <SubmitButton disabled={memberForm.processing}>Add</SubmitButton>
                </form>
            )}

            <h2 className="mt-8 mb-3 text-base font-medium">Repositories</h2>
            {repositories.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No repository access granted yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {repositories.map((repository) => (
                        <li key={repository.id} className="flex items-center gap-3 px-4 py-2">
                            <Link href={repository.url} className="font-medium hover:underline">
                                {repository.name}
                            </Link>
                            <span className="ml-auto flex items-center gap-2">
                                {is_owner ? (
                                    <select
                                        value={repository.role}
                                        aria-label={`Team role on ${repository.name}`}
                                        onChange={(event) => changeRepositoryRole(repository.name, event.target.value)}
                                        className="rounded-md border border-[#e3e3e0] bg-white px-2 py-1 text-xs dark:border-[#3E3E3A] dark:bg-[#161615]"
                                    >
                                        <option value="read">Read</option>
                                        <option value="write">Write</option>
                                        <option value="admin">Admin</option>
                                    </select>
                                ) : (
                                    <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {repository.role_label}
                                    </span>
                                )}
                                {is_owner && (
                                    <button
                                        type="button"
                                        onClick={() => revokeRepository(repository.name)}
                                        className="text-xs text-red-600 hover:underline"
                                    >
                                        Revoke
                                    </button>
                                )}
                            </span>
                        </li>
                    ))}
                </ul>
            )}

            {is_owner && organization_repositories.length > 0 && (
                <form onSubmit={grantRepository} className="mt-4 flex max-w-xl flex-wrap items-end gap-2">
                    <div className="min-w-48 flex-1">
                        <Field label="Grant access" error={grantForm.errors.repository}>
                            <select
                                value={grantForm.data.repository}
                                onChange={(event) => grantForm.setData('repository', event.target.value)}
                                className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                            >
                                {organization_repositories.map((name) => (
                                    <option key={name} value={name}>
                                        {name}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>
                    <select
                        value={grantForm.data.role}
                        aria-label="Permission"
                        onChange={(event) => grantForm.setData('role', event.target.value)}
                        className="rounded-md border border-[#e3e3e0] bg-white px-2 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    >
                        <option value="read">Read</option>
                        <option value="write">Write</option>
                        <option value="admin">Admin</option>
                    </select>
                    <SubmitButton disabled={grantForm.processing}>Grant</SubmitButton>
                </form>
            )}

            {is_owner && (
                <p className="mt-8 text-sm">
                    <button type="button" onClick={destroyTeam} className="text-red-600 hover:underline">
                        {confirmDelete ? 'Click again to delete the team' : 'Delete team'}
                    </button>
                </p>
            )}
        </AppLayout>
    );
}
