import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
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
            router.delete(`${base}/labels/${label.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-3">
            <div className="mb-2 flex items-center justify-between">
                <LabelPill label={label} />
                <button
                    type="button"
                    onClick={remove}
                    className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                >
                    Delete
                </button>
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
                <SubmitButton disabled={form.processing}>Save</SubmitButton>
            </form>
            {(form.errors.name || form.errors.color || form.errors.description) && (
                <p className="mt-1 text-xs text-red-600 dark:text-red-400">
                    {form.errors.name ?? form.errors.color ?? form.errors.description}
                </p>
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

            <h1 className="mb-4 text-lg font-medium">Labels</h1>

            {can_write && (
                <form onSubmit={create} className="mb-6 grid max-w-3xl gap-2 sm:grid-cols-[1fr_8rem_1.5fr_auto]">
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
                        <SubmitButton disabled={form.processing}>Create</SubmitButton>
                    </div>
                </form>
            )}

            {labels.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No labels yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {labels.map((label) =>
                        can_write ? (
                            <LabelEditor key={label.id} base={base} label={label} />
                        ) : (
                            <li key={label.id} className="flex items-center gap-3 px-4 py-2 text-sm">
                                <LabelPill label={label} />
                                {label.description && (
                                    <span className="text-[#706f6c] dark:text-[#A1A09A]">{label.description}</span>
                                )}
                            </li>
                        ),
                    )}
                </ul>
            )}
        </AppLayout>
    );
}
