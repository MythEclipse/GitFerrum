import { actions } from '../../support/actions';
import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Alert,
    Card,
    EmptyState,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    buttonClass,
} from '../../components/Form';
import LabelPill from '../../components/LabelPill';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { LabelRow, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    labels: LabelRow[];
    can_write: boolean;
    can_admin: boolean;
}

function LabelEditor({ base, label }: { base: string; label: LabelRow }) {
    const form = useForm({
        name: label.name,
        color: label.color,
        description: label.description ?? '',
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/labels/${label.id}`, { preserveScroll: true });
    }

    function remove() {
        if (confirm(`Delete the label "${label.name}"?`)) {
            return actions.delete(`${base}/labels/${label.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-3">
            <div className="mb-2 flex items-center justify-between gap-2">
                <LabelPill label={label} />
                <ActionButton type="button" onClick={remove} className={buttonClass('danger', 'sm')}>
                    Delete
                </ActionButton>
            </div>
            <form onSubmit={save} className="grid gap-2 sm:grid-cols-[1fr_8rem_1.5fr_auto]">
                <Input
                    aria-label="Name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                />
                <Input
                    aria-label="Colour"
                    value={form.data.color}
                    onChange={(event) => form.setData('color', event.target.value)}
                    placeholder="d73a4a"
                />
                <Input
                    aria-label="Description"
                    value={form.data.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                    placeholder="Description"
                />
                <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                    Save
                </SubmitButton>
            </form>
            {(form.errors.name || form.errors.color || form.errors.description) && (
                <div className="mt-2">
                    <Alert tone="error">{form.errors.name ?? form.errors.color ?? form.errors.description}</Alert>
                </div>
            )}
        </li>
    );
}

export default function Labels({ repository, owner, labels, can_write }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ name: '', color: 'ededed', description: '' });

    function create(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/labels`, {
            preserveScroll: true,
            onSuccess: () => form.reset('name', 'description'),
        });
    }

    return (
        <AppLayout wide>
            <Head title={`Labels · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <PageHeader
                eyebrow="Issues"
                title="Labels"
                description="Categorise issues and pull requests to make them easier to find."
            />

            {can_write && (
                <Card className="mb-6 max-w-3xl p-4 sm:p-5">
                    <h2 className="gf-section-title">New label</h2>
                    <form onSubmit={create} className="mt-4 grid gap-3 sm:grid-cols-[1fr_8rem_1.5fr_auto]">
                        <Field label="Name" error={form.errors.name}>
                            <Input
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                placeholder="bug"
                            />
                        </Field>
                        <Field label="Colour" error={form.errors.color}>
                            <Input
                                value={form.data.color}
                                onChange={(event) => form.setData('color', event.target.value)}
                                placeholder="d73a4a"
                            />
                        </Field>
                        <Field label="Description" error={form.errors.description}>
                            <Input
                                value={form.data.description}
                                onChange={(event) => form.setData('description', event.target.value)}
                            />
                        </Field>
                        <div className="self-end">
                            <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                                Create
                            </SubmitButton>
                        </div>
                    </form>
                </Card>
            )}

            {labels.length === 0 ? (
                <EmptyState title="No labels yet." description="Labels help group issues by type, priority, or area." />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {labels.map((label) =>
                        can_write ? (
                            <LabelEditor key={label.id} base={base} label={label} />
                        ) : (
                            <li key={label.id} className="flex flex-wrap items-center gap-3 px-4 py-3 text-sm">
                                <span
                                    aria-hidden="true"
                                    className="size-3 shrink-0 rounded-full ring-1 ring-black/10 ring-inset dark:ring-white/15"
                                    style={{ backgroundColor: `#${label.color}` }}
                                />
                                <span className="font-medium text-ink">{label.name}</span>
                                {label.description && <span className="text-muted">{label.description}</span>}
                            </li>
                        ),
                    )}
                </ul>
            )}
        </AppLayout>
    );
}
