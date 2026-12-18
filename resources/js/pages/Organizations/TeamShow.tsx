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

const card = 'rounded-lg border border-line bg-panel p-4 sm:p-5';
const selectClass =
    'min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none focus:border-accent';
const inlineSelect =
    'min-h-8 rounded-md border border-line bg-panel px-2 py-1 text-xs text-ink outline-none focus:border-accent';
const dangerLink =
    'inline-flex min-h-8 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft';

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
            <nav aria-label="Breadcrumb" className="mb-3 flex flex-wrap items-center gap-1.5 text-sm text-muted">
                <Link href={`/organizations/${organization.slug}`} className="hover:text-ink hover:underline">
                    {organization.name}
                </Link>
                <span className="text-faint">/</span>
                <Link href={`/organizations/${organization.slug}/teams`} className="hover:text-ink hover:underline">
                    Teams
                </Link>
                <span className="text-faint">/</span>
                <span className="text-ink">{team.name}</span>
            </nav>
            <h1 className="text-2xl font-semibold">{team.name}</h1>
            {team.description && <p className="mt-1.5 text-sm text-muted">{team.description}</p>}

            {can_manage && (
                <form onSubmit={saveTeam} className={`mt-4 ${card}`}>
                    <h2 className="mb-3 text-sm font-semibold">Team details</h2>
                    <div className="flex flex-wrap items-end gap-3">
                        <div className="min-w-40 flex-1">
                            <Field label="Name" error={editForm.errors.name}>
                                <Input
                                    value={editForm.data.name}
                                    onChange={(event) => editForm.setData('name', event.target.value)}
                                />
                            </Field>
                        </div>
                        <div className="min-w-40 flex-1">
                            <Field label="Description" error={editForm.errors.description}>
                                <Input
                                    value={editForm.data.description}
                                    onChange={(event) => editForm.setData('description', event.target.value)}
                                />
                            </Field>
                        </div>
                        <SubmitButton disabled={editForm.processing}>Save team</SubmitButton>
                    </div>
                </form>
            )}

            <section className={`mt-6 ${card}`}>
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
                                        className={inlineSelect}
                                    >
                                        <option value="maintainer">Maintainer</option>
                                        <option value="member">Member</option>
                                    </select>
                                ) : (
                                    <span className="text-xs text-muted">{member.role_label}</span>
                                )}
                                {(can_manage || member.username === viewer_username) && (
                                    <button
                                        type="button"
                                        onClick={() => removeMember(member.username)}
                                        className={dangerLink}
                                    >
                                        {member.username === viewer_username && !can_manage ? 'Leave' : 'Remove'}
                                    </button>
                                )}
                            </span>
                        </li>
                    ))}
                </ul>

                {can_manage && (
                    <form onSubmit={addMember} className="mt-4 flex flex-wrap items-end gap-3">
                        <div className="min-w-40 flex-1">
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
                            className={selectClass}
                        >
                            <option value="member">Member</option>
                            <option value="maintainer">Maintainer</option>
                        </select>
                        <SubmitButton disabled={memberForm.processing}>Add</SubmitButton>
                    </form>
                )}
            </section>

            <section className={`mt-6 ${card}`}>
                <h2 className="text-base font-semibold">Repositories</h2>
                {repositories.length === 0 ? (
                    <p className="mt-3 rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                        No repository access granted yet.
                    </p>
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                        {repositories.map((repository) => (
                            <li key={repository.id} className="flex flex-wrap items-center gap-2 px-4 py-2.5">
                                <Link
                                    href={repository.url}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {repository.name}
                                </Link>
                                <span className="ml-auto flex items-center gap-2">
                                    {is_owner ? (
                                        <select
                                            value={repository.role}
                                            aria-label={`Team role on ${repository.name}`}
                                            onChange={(event) =>
                                                changeRepositoryRole(repository.name, event.target.value)
                                            }
                                            className={inlineSelect}
                                        >
                                            <option value="read">Read</option>
                                            <option value="write">Write</option>
                                            <option value="admin">Admin</option>
                                        </select>
                                    ) : (
                                        <span className="text-xs text-muted">{repository.role_label}</span>
                                    )}
                                    {is_owner && (
                                        <button
                                            type="button"
                                            onClick={() => revokeRepository(repository.name)}
                                            className={dangerLink}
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
                    <form onSubmit={grantRepository} className="mt-4 flex flex-wrap items-end gap-3">
                        <div className="min-w-40 flex-1">
                            <Field label="Grant access" error={grantForm.errors.repository}>
                                <select
                                    value={grantForm.data.repository}
                                    onChange={(event) => grantForm.setData('repository', event.target.value)}
                                    className={`w-full ${selectClass}`}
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
                            className={selectClass}
                        >
                            <option value="read">Read</option>
                            <option value="write">Write</option>
                            <option value="admin">Admin</option>
                        </select>
                        <SubmitButton disabled={grantForm.processing}>Grant</SubmitButton>
                    </form>
                )}
            </section>

            {is_owner && (
                <section className="mt-6 rounded-lg border border-danger/40 bg-danger-soft/40 p-4 sm:p-5">
                    <h2 className="text-base font-semibold text-danger">Delete team</h2>
                    <p className="mt-1 mb-3 text-sm text-muted">
                        Members lose this team's repository access immediately.
                    </p>
                    <button
                        type="button"
                        onClick={destroyTeam}
                        className="inline-flex min-h-10 items-center rounded-md border border-danger/50 bg-panel px-4 text-sm font-medium text-danger transition-colors hover:bg-danger-soft"
                    >
                        {confirmDelete ? 'Click again to delete the team' : 'Delete team'}
                    </button>
                </section>
            )}
        </AppLayout>
    );
}
