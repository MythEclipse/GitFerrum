import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SecondaryButton, SubmitButton, Textarea } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { BranchRef, CollaboratorRow, Profile, Repository, SharedProps, useShared } from '../../types';

interface DeployKeyRow {
    id: number;
    title: string;
    fingerprint: string;
    can_write: boolean;
    last_used_at: string | null;
    created_at: string;
}

interface MirrorRow {
    source_path: string;
    last_synced_at: string | null;
    last_error: string | null;
}

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    collaborators: CollaboratorRow[];
    branches: BranchRef[];
    topics: string[];
    is_owner: boolean;
    lfs_usage_bytes: number;
    lfs_quota_bytes: number | null;
    organizations: string[];
    deploy_keys: DeployKeyRow[];
    mirror: MirrorRow | null;
}

function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export default function RepositorySettings({
    repository,
    owner,
    collaborators,
    branches,
    topics,
    is_owner,
    lfs_usage_bytes,
    lfs_quota_bytes,
    organizations,
    deploy_keys,
    mirror,
}: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    const settings = useForm({
        description: repository.description ?? '',
        visibility: repository.visibility,
        default_branch: repository.default_branch,
        archived: repository.archived_at !== null,
        topics: topics,
    });
    const collaboratorForm = useForm({ username: '', role: 'read' });
    const renameForm = useForm({ name: repository.name });
    const transferForm = useForm({ username: '' });
    const orgTransferForm = useForm({ organization: '' });
    const quotaForm = useForm({ quota_mb: lfs_quota_bytes === null ? '' : String(lfs_quota_bytes / (1024 * 1024)) });
    const deployKeyForm = useForm({ title: '', public_key: '', can_write: false });
    const mirrorForm = useForm({ source_path: mirror?.source_path ?? '' });

    function saveQuota(event: FormEvent) {
        event.preventDefault();
        quotaForm.transform((data) => ({
            quota_mb: data.quota_mb.trim() === '' ? null : Number(data.quota_mb),
        }));
        quotaForm.patch(`${base}/lfs-quota`, { preserveScroll: true });
    }

    function rename(event: FormEvent) {
        event.preventDefault();
        renameForm.patch(`/${owner.username}/${repository.name}/rename`);
    }

    function transfer(event: FormEvent) {
        event.preventDefault();
        if (confirm(`Transfer ${owner.username}/${repository.name} to ${transferForm.data.username}?`)) {
            transferForm.post(`/${owner.username}/${repository.name}/transfer`);
        }
    }

    function transferToOrganization(event: FormEvent) {
        event.preventDefault();
        if (confirm(`Transfer ${owner.username}/${repository.name} to ${orgTransferForm.data.organization}?`)) {
            orgTransferForm.post(`/${owner.username}/${repository.name}/transfer`);
        }
    }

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
                    <Field
                        label="Topics"
                        error={settings.errors.topics}
                        hint="Comma separated, lowercase letters, digits and hyphens."
                    >
                        <Input
                            value={settings.data.topics.join(', ')}
                            onChange={(event) => settings.setData('topics', event.target.value.split(','))}
                            placeholder="rust, self-hosted"
                        />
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
                <h2 className="mb-3 text-lg font-medium">Git LFS</h2>
                <p className="mb-2 max-w-xl text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Using {formatBytes(lfs_usage_bytes)} of storage
                    {lfs_quota_bytes === null ? ' (no quota)' : ` (quota ${formatBytes(lfs_quota_bytes)})`}. Leave the
                    quota blank for unlimited.
                </p>
                <form onSubmit={saveQuota} className="flex max-w-xl items-end gap-3">
                    <div className="w-48">
                        <Field label="Quota (MB)" error={quotaForm.errors.quota_mb}>
                            <Input
                                value={quotaForm.data.quota_mb}
                                onChange={(event) => quotaForm.setData('quota_mb', event.target.value)}
                                placeholder="unlimited"
                            />
                        </Field>
                    </div>
                    <div className="pb-1">
                        <SubmitButton disabled={quotaForm.processing}>Save quota</SubmitButton>
                    </div>
                </form>
            </section>

            <section className="mb-8">
                <h2 className="mb-3 text-lg font-medium">Rename repository</h2>
                <form onSubmit={rename} className="flex max-w-xl items-end gap-3">
                    <div className="flex-1">
                        <Field label="Repository name" error={renameForm.errors.name}>
                            <Input
                                value={renameForm.data.name}
                                onChange={(event) => renameForm.setData('name', event.target.value)}
                            />
                        </Field>
                    </div>
                    <div className="pb-1">
                        <SubmitButton disabled={renameForm.processing}>Rename</SubmitButton>
                    </div>
                </form>
            </section>

            {is_owner && (
                <section className="mb-8">
                    <h2 className="mb-3 text-lg font-medium">Transfer ownership</h2>
                    <p className="mb-2 max-w-xl text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        Move this repository to another user's account. Collaborators stay; the new owner gets full
                        control and can transfer it again.
                    </p>
                    <form onSubmit={transfer} className="flex max-w-xl items-end gap-3">
                        <div className="flex-1">
                            <Field label="New owner's username" error={transferForm.errors.username}>
                                <Input
                                    value={transferForm.data.username}
                                    onChange={(event) => transferForm.setData('username', event.target.value)}
                                />
                            </Field>
                        </div>
                        <div className="pb-1">
                            <SubmitButton disabled={transferForm.processing}>Transfer</SubmitButton>
                        </div>
                    </form>
                    {organizations.length > 0 && (
                        <form onSubmit={transferToOrganization} className="mt-3 flex max-w-xl items-end gap-3">
                            <div className="flex-1">
                                <Field
                                    label="Or to an organization you own"
                                    error={orgTransferForm.errors.organization}
                                >
                                    <select
                                        value={orgTransferForm.data.organization}
                                        onChange={(event) =>
                                            orgTransferForm.setData('organization', event.target.value)
                                        }
                                        className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                                    >
                                        <option value="">Choose an organization</option>
                                        {organizations.map((slug) => (
                                            <option key={slug} value={slug}>
                                                {slug}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                            </div>
                            <div className="pb-1">
                                <SubmitButton disabled={orgTransferForm.processing}>Transfer</SubmitButton>
                            </div>
                        </form>
                    )}
                </section>
            )}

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
                <h2 className="mb-3 text-lg font-medium">Mirroring</h2>
                <p className="mb-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Pull branches and tags from a local bare repository path or a remote Git URL (https://, ssh://,
                    git@host:path). The scheduler syncs every mirror every 15 minutes; Sync now runs it immediately.
                </p>
                {mirror && (
                    <p className="mb-3 text-sm">
                        {mirror.last_synced_at
                            ? `Last synced ${new Date(mirror.last_synced_at).toLocaleString()}`
                            : 'Never synced.'}
                        {mirror.last_error && (
                            <span className="block text-red-700 dark:text-red-300">
                                Last error: {mirror.last_error}
                            </span>
                        )}
                    </p>
                )}
                <form
                    className="max-w-xl space-y-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        mirrorForm.patch(`${base}/mirror`, { preserveScroll: true });
                    }}
                >
                    <Field
                        label="Source"
                        error={mirrorForm.errors.source_path}
                        hint="A path on the server to a bare Git repository, or a Git URL."
                    >
                        <Input
                            value={mirrorForm.data.source_path}
                            onChange={(event) => mirrorForm.setData('source_path', event.target.value)}
                            placeholder="https://github.com/org/project.git"
                        />
                    </Field>
                    <div className="flex gap-2">
                        <SubmitButton disabled={mirrorForm.processing}>Save mirror</SubmitButton>
                        {mirror && (
                            <SecondaryButton
                                type="button"
                                disabled={mirrorForm.processing}
                                onClick={() => router.post(`${base}/mirror/sync`, {}, { preserveScroll: true })}
                            >
                                Sync now
                            </SecondaryButton>
                        )}
                        {mirror && (
                            <SecondaryButton
                                type="button"
                                disabled={mirrorForm.processing}
                                onClick={() => router.delete(`${base}/mirror`, { preserveScroll: true })}
                            >
                                Remove mirror
                            </SecondaryButton>
                        )}
                    </div>
                </form>

                <h2 className="mb-3 text-lg font-medium">Deploy keys</h2>
                <p className="mb-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    SSH keys attached to this repository instead of an account. Read-only unless write access is
                    checked.
                </p>
                {deploy_keys.length > 0 && (
                    <ul className="mb-4 divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] dark:divide-[#3E3E3A] dark:border-[#3E3E3A]">
                        {deploy_keys.map((key) => (
                            <li key={key.id} className="flex items-center justify-between gap-3 px-3 py-2 text-sm">
                                <div>
                                    <div className="font-medium">
                                        {key.title}{' '}
                                        <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                            ({key.can_write ? 'read/write' : 'read-only'})
                                        </span>
                                    </div>
                                    <div className="font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {key.fingerprint}
                                    </div>
                                </div>
                                <button
                                    type="button"
                                    className="text-sm text-red-700 hover:underline dark:text-red-300"
                                    onClick={() =>
                                        router.delete(`${base}/deploy-keys/${key.id}`, { preserveScroll: true })
                                    }
                                >
                                    Remove
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
                <form
                    className="max-w-xl space-y-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        deployKeyForm.post(`${base}/deploy-keys`, {
                            preserveScroll: true,
                            onSuccess: () => deployKeyForm.reset(),
                        });
                    }}
                >
                    <Field label="Title" error={deployKeyForm.errors.title}>
                        <Input
                            value={deployKeyForm.data.title}
                            onChange={(event) => deployKeyForm.setData('title', event.target.value)}
                            placeholder="Deployment server"
                        />
                    </Field>
                    <Field
                        label="Public key"
                        error={deployKeyForm.errors.public_key}
                        hint="ssh-ed25519 or ssh-rsa single-line public key."
                    >
                        <Textarea
                            rows={2}
                            value={deployKeyForm.data.public_key}
                            onChange={(event) => deployKeyForm.setData('public_key', event.target.value)}
                        />
                    </Field>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={deployKeyForm.data.can_write}
                            onChange={(event) => deployKeyForm.setData('can_write', event.target.checked)}
                        />
                        Allow write access
                    </label>
                    <SubmitButton disabled={deployKeyForm.processing}>Add deploy key</SubmitButton>
                </form>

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
