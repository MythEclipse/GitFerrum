import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

import {
    ActionSelect,
    ActionButton,
    Avatar,
    Badge,
    Card,
    EmptyState,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    buttonClass,
} from '../../components/Form';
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

const selectClass =
    'min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none transition-[border-color,box-shadow] hover:border-line-strong focus:border-accent focus:ring-2 focus:ring-accent-ring';
const inlineSelect =
    'min-h-10 rounded-md border border-line bg-panel px-2 py-1 text-xs text-ink outline-none transition-[border-color,box-shadow] hover:border-line-strong focus:border-accent focus:ring-2 focus:ring-accent-ring';
const dangerLink = buttonClass('ghost', 'sm', 'text-danger hover:bg-danger-soft hover:text-danger');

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
        return actions.put(`${teamBase}/members/${username}`, { role }, { preserveScroll: true });
    }

    function removeMember(username: string) {
        if (confirm(`Remove ${username} from ${team.name}?`)) {
            return actions.delete(`${teamBase}/members/${username}`, { preserveScroll: true });
        }
    }

    function grantRepository(event: FormEvent) {
        event.preventDefault();
        grantForm.post(`${teamBase}/repositories`, { preserveScroll: true });
    }

    function changeRepositoryRole(repository: string, role: string) {
        return actions.post(`${teamBase}/repositories`, { repository, role }, { preserveScroll: true });
    }

    function revokeRepository(repository: string) {
        if (confirm(`Remove team access to ${repository}?`)) {
            return actions.delete(`${teamBase}/repositories/${repository}`, { preserveScroll: true });
        }
    }

    function destroyTeam() {
        if (!confirmDelete) {
            setConfirmDelete(true);
            return;
        }
        return actions.delete(teamBase);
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
            <PageHeader eyebrow={organization.name} title={team.name} description={team.description ?? undefined} />

            {can_manage && (
                <Card className="mt-4 p-4 sm:p-5">
                    <h2 className="gf-section-title mb-3">Team details</h2>
                    <form
                        onSubmit={saveTeam}
                        className="flex flex-wrap items-end gap-3"
                        aria-busy={editForm.processing}
                    >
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
                        <SubmitButton type="submit" disabled={editForm.processing} aria-busy={editForm.processing}>
                            Save team
                        </SubmitButton>
                    </form>
                </Card>
            )}

            <Card className="mt-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Members</h2>
                {members.length === 0 ? (
                    <EmptyState
                        className="mt-3"
                        title="No team members yet"
                        description="Add organization members to this team below."
                    />
                ) : (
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
                                            <option value="maintainer">Maintainer</option>
                                            <option value="member">Member</option>
                                        </ActionSelect>
                                    ) : (
                                        <Badge tone={member.role === 'maintainer' ? 'accent' : 'neutral'}>
                                            {member.role_label}
                                        </Badge>
                                    )}
                                    {(can_manage || member.username === viewer_username) && (
                                        <ActionButton
                                            type="button"
                                            onClick={() => removeMember(member.username)}
                                            className={dangerLink}
                                        >
                                            {member.username === viewer_username && !can_manage ? 'Leave' : 'Remove'}
                                        </ActionButton>
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}

                {can_manage && (
                    <form
                        onSubmit={addMember}
                        className="mt-4 flex flex-wrap items-end gap-3"
                        aria-busy={memberForm.processing}
                    >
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
                        <SubmitButton type="submit" disabled={memberForm.processing} aria-busy={memberForm.processing}>
                            Add
                        </SubmitButton>
                    </form>
                )}
            </Card>

            <Card className="mt-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Repositories</h2>
                {repositories.length === 0 ? (
                    <EmptyState
                        className="mt-3"
                        title="No repository access granted yet"
                        description="Grant this team access to an organization repository below."
                    />
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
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
                                        <ActionSelect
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
                                        </ActionSelect>
                                    ) : (
                                        <Badge
                                            tone={
                                                repository.role === 'admin'
                                                    ? 'accent'
                                                    : repository.role === 'write'
                                                      ? 'info'
                                                      : 'neutral'
                                            }
                                        >
                                            {repository.role_label}
                                        </Badge>
                                    )}
                                    {is_owner && (
                                        <ActionButton
                                            type="button"
                                            onClick={() => revokeRepository(repository.name)}
                                            className={dangerLink}
                                        >
                                            Revoke
                                        </ActionButton>
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}

                {is_owner && organization_repositories.length > 0 && (
                    <form
                        onSubmit={grantRepository}
                        className="mt-4 flex flex-wrap items-end gap-3"
                        aria-busy={grantForm.processing}
                    >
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
                        <SubmitButton type="submit" disabled={grantForm.processing} aria-busy={grantForm.processing}>
                            Grant
                        </SubmitButton>
                    </form>
                )}
            </Card>

            {is_owner && (
                <Card className="mt-6 border-danger/40 bg-danger-soft/40 p-4 sm:p-5">
                    <h2 className="gf-section-title text-danger">Delete team</h2>
                    <p className="mt-1 mb-3 text-sm text-muted">
                        Members lose this team's repository access immediately.
                    </p>
                    <ActionButton type="button" onClick={destroyTeam} className={buttonClass('danger')}>
                        {confirmDelete ? 'Click again to delete the team' : 'Delete team'}
                    </ActionButton>
                </Card>
            )}
        </AppLayout>
    );
}
