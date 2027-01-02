import { actions } from '../../support/actions';
import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Badge,
    Card,
    EmptyState,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    buttonClass,
} from '../../components/Form';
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
            return actions.delete(`${base}/settings/branches/${protection.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-4">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap items-center gap-2">
                    <span className="font-mono text-sm font-medium text-ink">{protection.pattern}</span>
                    <Badge tone="neutral">
                        <span className="gf-tabular">{protection.required_approvals}</span> approval
                        {protection.required_approvals === 1 ? '' : 's'}
                    </Badge>
                    {protection.restrict_pushes && <Badge tone="warn">admin-only pushes</Badge>}
                    {protection.allow_deletions && <Badge tone="neutral">deletions allowed</Badge>}
                    {protection.required_checks.length > 0 && (
                        <span className="font-mono text-xs text-muted">
                            checks: {protection.required_checks.join(', ')}
                        </span>
                    )}
                </div>
                <ActionButton type="button" onClick={remove} className={buttonClass('danger', 'sm')}>
                    Delete
                </ActionButton>
            </div>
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
                    <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                        Save
                    </SubmitButton>
                </div>
                <div className="flex flex-wrap gap-x-4 gap-y-1 text-sm">
                    <label className="flex min-h-10 items-center gap-1.5">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={form.data.restrict_pushes}
                            onChange={(event) => form.setData('restrict_pushes', event.target.checked)}
                        />
                        Only administrators can push and merge
                    </label>
                    <label className="flex min-h-10 items-center gap-1.5">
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

            <PageHeader
                eyebrow="Settings"
                title="Protected branches"
                description={
                    <>
                        Matching branches need the listed number of approving reviews before a pull request can merge,
                        and deletions and force-pushes are refused. Only administrators can push to admin-only branches.
                        Use <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">*</code> as a wildcard,
                        like <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">release/*</code>.
                    </>
                }
            />

            <Card className="mb-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Add protection</h2>
                <form onSubmit={create} className="mt-4 space-y-3">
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
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Add protection
                        </SubmitButton>
                    </div>
                    <div className="flex flex-wrap gap-x-4 gap-y-1 text-sm">
                        <label className="flex min-h-10 items-center gap-1.5">
                            <input
                                type="checkbox"
                                className="size-4 accent-accent"
                                checked={form.data.restrict_pushes}
                                onChange={(event) => form.setData('restrict_pushes', event.target.checked)}
                            />
                            Only administrators can push and merge
                        </label>
                        <label className="flex min-h-10 items-center gap-1.5">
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
            </Card>

            {protections.length === 0 ? (
                <EmptyState
                    title="No protected branches yet."
                    description="Add a pattern above to require approvals or restrict pushes."
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {protections.map((protection) => (
                        <ProtectionEditor key={protection.id} base={base} protection={protection} />
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
