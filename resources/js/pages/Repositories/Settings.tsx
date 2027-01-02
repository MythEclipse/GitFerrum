import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Avatar,
    Badge,
    Card,
    DangerButton,
    EmptyState,
    Field,
    Input,
    PageHeader,
    SecondaryButton,
    SubmitButton,
    Textarea,
    buttonClass,
    inputClass,
} from '../../components/Form';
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
            return actions.delete(base);
        }
    }

    return (
        <AppLayout wide>
            <Head title={`Settings · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="settings" canAdmin />

            <PageHeader
                eyebrow="Repository"
                title="Settings"
                actions={
                    <>
                        <Link href={`${base}/settings/branches`} className={buttonClass('secondary')}>
                            Protected branches
                            <span className="text-xs font-normal text-muted">approval rules, admin-only pushes</span>
                        </Link>
                        <Link href={`${base}/settings/webhooks`} className={buttonClass('secondary')}>
                            Webhooks
                            <span className="text-xs font-normal text-muted">POST events to a URL</span>
                        </Link>
                    </>
                }
            />

            <div className="grid gap-6 lg:grid-cols-2">
                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">General</h2>
                    <form onSubmit={saveSettings} className="mt-4 space-y-4">
                        <Field label="Description" error={settings.errors.description}>
                            <Textarea
                                rows={2}
                                value={settings.data.description}
                                onChange={(event) => settings.setData('description', event.target.value)}
                            />
                        </Field>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label="Visibility" error={settings.errors.visibility}>
                                <select
                                    className={inputClass}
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
                                        className={inputClass}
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
                        </div>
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
                        <label className="flex min-h-10 items-start gap-2 py-1 text-sm">
                            <input
                                type="checkbox"
                                className="mt-0.5 size-4 accent-accent"
                                checked={settings.data.archived}
                                onChange={(event) => settings.setData('archived', event.target.checked)}
                            />
                            <span>
                                Archive this repository
                                <span className="block text-xs text-muted">Read-only: pushes are refused.</span>
                            </span>
                        </label>
                        <SubmitButton type="submit" disabled={settings.processing} aria-busy={settings.processing}>
                            Save settings
                        </SubmitButton>
                    </form>
                </Card>

                <div className="space-y-6">
                    <Card className="p-4 sm:p-5">
                        <h2 className="gf-section-title">Git LFS</h2>
                        <p className="mt-1 mb-4 text-sm text-muted">
                            Using{' '}
                            <span className="gf-tabular font-medium text-ink">{formatBytes(lfs_usage_bytes)}</span> of
                            storage
                            {lfs_quota_bytes === null ? ' (no quota)' : ` (quota ${formatBytes(lfs_quota_bytes)})`}.
                            Leave the quota blank for unlimited.
                        </p>
                        <form onSubmit={saveQuota} className="flex flex-wrap items-end gap-3">
                            <div className="w-40 flex-1">
                                <Field label="Quota (MB)" error={quotaForm.errors.quota_mb}>
                                    <Input
                                        value={quotaForm.data.quota_mb}
                                        onChange={(event) => quotaForm.setData('quota_mb', event.target.value)}
                                        placeholder="unlimited"
                                    />
                                </Field>
                            </div>
                            <SubmitButton disabled={quotaForm.processing} aria-busy={quotaForm.processing}>
                                Save quota
                            </SubmitButton>
                        </form>
                    </Card>

                    <Card className="p-4 sm:p-5">
                        <h2 className="gf-section-title">Rename repository</h2>
                        <form onSubmit={rename} className="mt-4 flex flex-wrap items-end gap-3">
                            <div className="min-w-40 flex-1">
                                <Field label="Repository name" error={renameForm.errors.name}>
                                    <Input
                                        value={renameForm.data.name}
                                        onChange={(event) => renameForm.setData('name', event.target.value)}
                                    />
                                </Field>
                            </div>
                            <SubmitButton disabled={renameForm.processing} aria-busy={renameForm.processing}>
                                Rename
                            </SubmitButton>
                        </form>
                    </Card>

                    {is_owner && (
                        <Card className="p-4 sm:p-5">
                            <h2 className="gf-section-title">Transfer ownership</h2>
                            <p className="mt-1 mb-4 text-sm text-muted">
                                Move this repository to another user's account. Collaborators stay; the new owner gets
                                full control and can transfer it again.
                            </p>
                            <form onSubmit={transfer} className="flex flex-wrap items-end gap-3">
                                <div className="min-w-40 flex-1">
                                    <Field label="New owner's username" error={transferForm.errors.username}>
                                        <Input
                                            value={transferForm.data.username}
                                            onChange={(event) => transferForm.setData('username', event.target.value)}
                                        />
                                    </Field>
                                </div>
                                <SubmitButton disabled={transferForm.processing} aria-busy={transferForm.processing}>
                                    Transfer
                                </SubmitButton>
                            </form>
                            {organizations.length > 0 && (
                                <form onSubmit={transferToOrganization} className="mt-3 flex flex-wrap items-end gap-3">
                                    <div className="min-w-40 flex-1">
                                        <Field
                                            label="Or to an organization you own"
                                            error={orgTransferForm.errors.organization}
                                        >
                                            <select
                                                value={orgTransferForm.data.organization}
                                                onChange={(event) =>
                                                    orgTransferForm.setData('organization', event.target.value)
                                                }
                                                className={inputClass}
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
                                    <SubmitButton
                                        disabled={orgTransferForm.processing}
                                        aria-busy={orgTransferForm.processing}
                                    >
                                        Transfer
                                    </SubmitButton>
                                </form>
                            )}
                        </Card>
                    )}
                </div>
            </div>

            <Card className="mt-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Collaborators</h2>
                {collaborators.length === 0 ? (
                    <EmptyState className="mt-3" title="No collaborators yet." />
                ) : (
                    <div className="mt-3 overflow-hidden rounded-md border border-line">
                        <ul className="divide-y divide-line">
                            {collaborators.map((row) => (
                                <li
                                    key={row.id}
                                    className="flex items-center justify-between gap-3 px-4 py-2.5 text-sm"
                                >
                                    <span className="flex min-w-0 items-center gap-2">
                                        <Avatar name={row.name || row.username} size="sm" />
                                        <span className="font-medium text-ink">{row.username}</span>
                                        <Badge tone="neutral">{row.role}</Badge>
                                    </span>
                                    <ActionButton
                                        type="button"
                                        onClick={() =>
                                            actions.delete(`${base}/settings/collaborators/${row.id}`, {
                                                preserveScroll: true,
                                            })
                                        }
                                        className={buttonClass('danger', 'sm')}
                                    >
                                        Remove
                                    </ActionButton>
                                </li>
                            ))}
                        </ul>
                    </div>
                )}
                <form onSubmit={addCollaborator} className="mt-4 flex flex-wrap items-end gap-3">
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
                                className={inputClass}
                                value={collaboratorForm.data.role}
                                onChange={(event) => collaboratorForm.setData('role', event.target.value)}
                            >
                                <option value="read">Read</option>
                                <option value="write">Write</option>
                                <option value="admin">Admin</option>
                            </select>
                        </Field>
                    </div>
                    <SubmitButton
                        type="submit"
                        disabled={collaboratorForm.processing}
                        aria-busy={collaboratorForm.processing}
                    >
                        Add
                    </SubmitButton>
                </form>
            </Card>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">Mirroring</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">
                        Pull branches and tags from a local bare repository (for example one kept in sync by a job on
                        the host) when you click Sync now.
                    </p>
                    {mirror && (
                        <p className="mb-3 text-sm">
                            {mirror.last_synced_at
                                ? `Last synced ${new Date(mirror.last_synced_at).toLocaleString()}`
                                : 'Never synced.'}
                            {mirror.last_error && (
                                <span className="block text-danger">Last error: {mirror.last_error}</span>
                            )}
                        </p>
                    )}
                    <form
                        className="space-y-4"
                        onSubmit={(event) => {
                            event.preventDefault();
                            mirrorForm.patch(`${base}/mirror`, { preserveScroll: true });
                        }}
                    >
                        <Field
                            label="Source path"
                            error={mirrorForm.errors.source_path}
                            hint="Path on the server to a bare Git repository."
                        >
                            <Input
                                value={mirrorForm.data.source_path}
                                onChange={(event) => mirrorForm.setData('source_path', event.target.value)}
                                placeholder="/srv/upstream/project.git"
                            />
                        </Field>
                        <div className="flex flex-wrap gap-2">
                            <SubmitButton disabled={mirrorForm.processing} aria-busy={mirrorForm.processing}>
                                Save mirror
                            </SubmitButton>
                            {mirror && (
                                <SecondaryButton
                                    type="button"
                                    disabled={mirrorForm.processing}
                                    aria-busy={mirrorForm.processing}
                                    onClick={() => actions.post(`${base}/mirror/sync`, {}, { preserveScroll: true })}
                                >
                                    Sync now
                                </SecondaryButton>
                            )}
                            {mirror && (
                                <SecondaryButton
                                    type="button"
                                    disabled={mirrorForm.processing}
                                    aria-busy={mirrorForm.processing}
                                    onClick={() => actions.delete(`${base}/mirror`, { preserveScroll: true })}
                                >
                                    Remove mirror
                                </SecondaryButton>
                            )}
                        </div>
                    </form>
                </Card>

                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">Deploy keys</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">
                        SSH keys attached to this repository instead of an account. Read-only unless write access is
                        checked.
                    </p>
                    {deploy_keys.length > 0 && (
                        <ul className="mb-4 divide-y divide-line overflow-hidden rounded-md border border-line">
                            {deploy_keys.map((key) => (
                                <li
                                    key={key.id}
                                    className="flex items-center justify-between gap-3 px-3 py-2.5 text-sm"
                                >
                                    <div className="min-w-0">
                                        <div className="flex flex-wrap items-center gap-2 font-medium text-ink">
                                            {key.title}
                                            <Badge tone="neutral">{key.can_write ? 'read/write' : 'read-only'}</Badge>
                                        </div>
                                        <div title={key.fingerprint} className="truncate font-mono text-xs text-muted">
                                            {key.fingerprint}
                                        </div>
                                    </div>
                                    <ActionButton
                                        type="button"
                                        className={buttonClass('danger', 'sm', 'shrink-0')}
                                        onClick={() =>
                                            actions.delete(`${base}/deploy-keys/${key.id}`, { preserveScroll: true })
                                        }
                                    >
                                        Remove
                                    </ActionButton>
                                </li>
                            ))}
                        </ul>
                    )}
                    <form
                        className="space-y-4"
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
                                className="font-mono text-xs"
                            />
                        </Field>
                        <label className="flex min-h-10 w-fit items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                className="size-4 accent-accent"
                                checked={deployKeyForm.data.can_write}
                                onChange={(event) => deployKeyForm.setData('can_write', event.target.checked)}
                            />
                            Allow write access
                        </label>
                        <SubmitButton disabled={deployKeyForm.processing} aria-busy={deployKeyForm.processing}>
                            Add deploy key
                        </SubmitButton>
                    </form>
                </Card>
            </div>

            <Card className="mt-6 border-danger/50 bg-danger-soft/40 p-4 sm:p-5">
                <h2 className="gf-section-title text-danger">Danger zone</h2>
                <p className="mt-1 mb-3 text-sm text-muted">
                    Deleting the repository removes its Git storage and collaborators permanently.
                </p>
                <DangerButton type="button" onClick={removeRepository}>
                    Delete repository
                </DangerButton>
            </Card>
        </AppLayout>
    );
}
