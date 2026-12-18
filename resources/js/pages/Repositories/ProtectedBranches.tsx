import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { BranchProtectionRow, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    protections: BranchProtectionRow[];
    can_admin: boolean;
}

function ProtectionEditor({ base, protection }: { base: string; protection: BranchProtectionRow }) {
    const form = useForm({
        pattern: protection.pattern,
        required_approvals: protection.required_approvals,
        restrict_pushes: protection.restrict_pushes,
        allow_deletions: protection.allow_deletions,
        required_checks: protection.required_checks.join(', '),
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/settings/branches/${protection.id}`, { preserveScroll: true });
    }

    function remove() {
        if (confirm(`Remove protection for "${protection.pattern}"?`)) {
            router.delete(`${base}/settings/branches/${protection.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-3">
            <form onSubmit={save} className="space-y-3">
                <div className="flex flex-wrap items-end gap-3">
                    <div className="min-w-48 flex-1">
                        <Field label="Branch or pattern" error={form.errors.pattern}>
                            <Input
                                value={form.data.pattern}
                                onChange={(event) => form.setData('pattern', event.target.value)}
                                placeholder="main or release/*"
                            />
                        </Field>
                    </div>
                    <div className="w-40">
                        <Field label="Required approvals" error={form.errors.required_approvals}>
                            <Input
                                type="number"
                                min={0}
                                max={10}
                                value={form.data.required_approvals}
                                onChange={(event) => form.setData('required_approvals', Number(event.target.value))}
                            />
                        </Field>
                    </div>
                    <div className="flex gap-2 pb-1">
                        <SubmitButton disabled={form.processing}>Save</SubmitButton>
                        <button type="button" onClick={remove} className="text-xs text-muted hover:text-danger">
                            Delete
                        </button>
                    </div>
                </div>
                <div className="flex flex-wrap gap-4 text-sm">
                    <label className="flex items-center gap-1.5">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={form.data.restrict_pushes}
                            onChange={(event) => form.setData('restrict_pushes', event.target.checked)}
                        />
                        Only administrators can push and merge
                    </label>
                    <label className="flex items-center gap-1.5">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={form.data.allow_deletions}
                            onChange={(event) => form.setData('allow_deletions', event.target.checked)}
                        />
                        Allow deleting the branch
                    </label>
                </div>
                <Field label="Required status checks (comma separated)" error={form.errors.required_checks}>
                    <Input
                        value={form.data.required_checks}
                        onChange={(event) => form.setData('required_checks', event.target.value)}
                        placeholder="ci/build, ci/test"
                    />
                </Field>
            </form>
        </li>
    );
}

export default function ProtectedBranches({ repository, owner, protections }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({
        pattern: '',
        required_approvals: 1,
        restrict_pushes: false,
        allow_deletions: false,
        required_checks: '',
    });

    function create(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/settings/branches`, {
            preserveScroll: true,
            onSuccess: () => form.reset('pattern'),
        });
    }

    return (
        <AppLayout wide>
            <Head title={`Protected branches · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="settings" canAdmin />

            <h1 className="mb-1 text-2xl font-semibold">Protected branches</h1>
            <p className="mb-4 max-w-2xl text-sm text-muted">
                Matching branches need the listed number of approving reviews before a pull request can merge, and
                deletions and force-pushes are refused. Only administrators can push to admin-only branches. Use{' '}
                <code>*</code> as a wildcard, like <code>release/*</code>.
            </p>

            <form onSubmit={create} className="mb-6 space-y-3 rounded-lg border border-line bg-panel p-4">
                <div className="flex flex-wrap items-end gap-3">
                    <div className="min-w-48 flex-1">
                        <Field label="Branch or pattern" error={form.errors.pattern}>
                            <Input
                                value={form.data.pattern}
                                onChange={(event) => form.setData('pattern', event.target.value)}
                                placeholder="main"
                            />
                        </Field>
                    </div>
                    <div className="w-40">
                        <Field label="Required approvals" error={form.errors.required_approvals}>
                            <Input
                                type="number"
                                min={0}
                                max={10}
                                value={form.data.required_approvals}
                                onChange={(event) => form.setData('required_approvals', Number(event.target.value))}
                            />
                        </Field>
                    </div>
                    <div className="pb-1">
                        <SubmitButton disabled={form.processing}>Add protection</SubmitButton>
                    </div>
                </div>
                <div className="flex flex-wrap gap-4 text-sm">
                    <label className="flex items-center gap-1.5">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={form.data.restrict_pushes}
                            onChange={(event) => form.setData('restrict_pushes', event.target.checked)}
                        />
                        Only administrators can push and merge
                    </label>
                    <label className="flex items-center gap-1.5">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={form.data.allow_deletions}
                            onChange={(event) => form.setData('allow_deletions', event.target.checked)}
                        />
                        Allow deleting the branch
                    </label>
                </div>
                <Field label="Required status checks (comma separated)" error={form.errors.required_checks}>
                    <Input
                        value={form.data.required_checks}
                        onChange={(event) => form.setData('required_checks', event.target.value)}
                        placeholder="ci/build, ci/test"
                    />
                </Field>
            </form>

            {protections.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No protected branches yet.
                </p>
            ) : (
                <ul className="divide-y divide-line rounded-lg border border-line bg-panel">
                    {protections.map((protection) => (
                        <ProtectionEditor key={protection.id} base={base} protection={protection} />
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
