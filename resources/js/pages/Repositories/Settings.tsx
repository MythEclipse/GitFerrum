import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton, Textarea } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { BranchRef, CollaboratorRow, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    collaborators: CollaboratorRow[];
    branches: BranchRef[];
}

export default function RepositorySettings({ repository, owner, collaborators, branches }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    const settings = useForm({
        description: repository.description ?? '',
        visibility: repository.visibility,
        default_branch: repository.default_branch,
        archived: repository.archived_at !== null,
    });
    const collaboratorForm = useForm({ username: '', role: 'read' });

    function saveSettings(event: FormEvent) {
        event.preventDefault();
        settings.patch(`${base}/settings`);
    }

    function addCollaborator(event: FormEvent) {
        event.preventDefault();
        collaboratorForm.post(`${base}/settings/collaborators`, {
            preserveScroll: true,
            onSuccess: () => collaboratorForm.reset('username'),
        });
    }

    function removeRepository() {
        if (confirm(`Delete ${owner.username}/${repository.name}? This cannot be undone.`)) {
            router.delete(base);
        }
    }

    return (
        <AppLayout wide>
            <Head title={`Settings · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="settings" canAdmin />

            <p className="mb-6 text-sm">
                <Link href={`${base}/settings/branches`} className="underline">
                    Protected branches
                </Link>{' '}
                — approval rules, admin-only pushes and deletion limits.
            </p>
            <p className="mb-6 text-sm">
                <Link href={`${base}/settings/webhooks`} className="underline">
                    Webhooks
                </Link>{' '}
                — POST repository events to an external URL.
            </p>

            <section className="mb-8">
                <h2 className="mb-3 text-lg font-medium">General</h2>
                <form onSubmit={saveSettings} className="max-w-xl space-y-4">
                    <Field label="Description" error={settings.errors.description}>
                        <Textarea
                            rows={2}
                            value={settings.data.description}
                            onChange={(event) => settings.setData('description', event.target.value)}
                        />
                    </Field>
                    <Field label="Visibility" error={settings.errors.visibility}>
                        <select
                            className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                            value={settings.data.visibility}
                            onChange={(event) =>
                                settings.setData('visibility', event.target.value as 'public' | 'private')
                            }
                        >
                            <option value="public">Public</option>
                            <option value="private">Private</option>
                        </select>
                    </Field>
                    <Field label="Default branch" error={settings.errors.default_branch}>
                        {branches.length > 0 ? (
                            <select
                                className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                                value={settings.data.default_branch}
                                onChange={(event) => settings.setData('default_branch', event.target.value)}
                            >
                                {branches.map((branch) => (
                                    <option key={branch.name} value={branch.name}>
                                        {branch.name}
                                    </option>
                                ))}
                            </select>
                        ) : (
                            <Input
                                value={settings.data.default_branch}
                                onChange={(event) => settings.setData('default_branch', event.target.value)}
                            />
                        )}
                    </Field>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={settings.data.archived}
                            onChange={(event) => settings.setData('archived', event.target.checked)}
                        />
                        Archive this repository (read-only: pushes are refused)
                    </label>
                    <SubmitButton type="submit" disabled={settings.processing}>
                        Save settings
                    </SubmitButton>
                </form>
            </section>

            <section className="mb-8">
                <h2 className="mb-3 text-lg font-medium">Collaborators</h2>
                <div className="mb-4 overflow-hidden rounded-lg border border-[#e3e3e0] dark:border-[#3E3E3A]">
                    {collaborators.length === 0 ? (
                        <p className="px-4 py-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">No collaborators yet.</p>
                    ) : (
                        <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                            {collaborators.map((row) => (
                                <li key={row.id} className="flex items-center justify-between px-4 py-2.5 text-sm">
                                    <span>
                                        <span className="font-medium">{row.username}</span>{' '}
                                        <span className="text-[#706f6c] dark:text-[#A1A09A]">({row.role})</span>
                                    </span>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.delete(`${base}/settings/collaborators/${row.id}`, {
                                                preserveScroll: true,
                                            })
                                        }
                                        className="text-xs text-red-600 hover:underline dark:text-red-400"
                                    >
                                        Remove
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
                <form onSubmit={addCollaborator} className="flex max-w-xl flex-wrap items-end gap-3">
                    <div className="min-w-40 flex-1">
                        <Field label="Username" error={collaboratorForm.errors.username}>
                            <Input
                                value={collaboratorForm.data.username}
                                onChange={(event) => collaboratorForm.setData('username', event.target.value)}
                                required
                            />
                        </Field>
                    </div>
                    <div>
                        <Field label="Role" error={collaboratorForm.errors.role}>
                            <select
                                className="rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                                value={collaboratorForm.data.role}
                                onChange={(event) => collaboratorForm.setData('role', event.target.value)}
                            >
                                <option value="read">Read</option>
                                <option value="write">Write</option>
                                <option value="admin">Admin</option>
                            </select>
                        </Field>
                    </div>
                    <SubmitButton type="submit" disabled={collaboratorForm.processing}>
                        Add
                    </SubmitButton>
                </form>
            </section>

            <section className="rounded-lg border border-red-200 p-4 dark:border-red-900">
                <h2 className="mb-1 text-base font-medium text-red-700 dark:text-red-300">Danger zone</h2>
                <p className="mb-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Deleting the repository removes its Git storage and collaborators permanently.
                </p>
                <button
                    type="button"
                    onClick={removeRepository}
                    className="rounded-md border border-red-300 px-4 py-2 text-sm font-medium text-red-700 hover:bg-red-50 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950"
                >
                    Delete repository
                </button>
            </section>
        </AppLayout>
    );
}
