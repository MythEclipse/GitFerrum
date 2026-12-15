import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton, Textarea } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { MilestoneRow, Profile, Repository, SharedProps, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    milestones: MilestoneRow[];
    can_write: boolean;
    can_admin: boolean;
}

function MilestoneEditor({ base, milestone }: { base: string; milestone: MilestoneRow }) {
    const form = useForm({
        title: milestone.title,
        description: milestone.description ?? '',
        due_on: milestone.due_on ?? '',
        closed: milestone.closed,
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/milestones/${milestone.id}`, { preserveScroll: true });
    }

    function remove() {
        if (confirm(`Delete the milestone "${milestone.title}"?`)) {
            router.delete(`${base}/milestones/${milestone.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-3">
            <div className="mb-2 flex items-center gap-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                <span
                    className={`rounded-full px-2 py-0.5 ${
                        milestone.closed
                            ? 'bg-[#ededeb] dark:bg-[#262625]'
                            : 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200'
                    }`}
                >
                    {milestone.closed ? 'closed' : 'open'}
                </span>
                <span>
                    {milestone.issue_count} {milestone.issue_count === 1 ? 'issue' : 'issues'}
                </span>
            </div>
            <form onSubmit={save} className="space-y-3">
                <div className="flex flex-wrap items-end gap-3">
                    <div className="min-w-56 flex-1">
                        <Field label="Title" error={form.errors.title}>
                            <Input
                                value={form.data.title}
                                onChange={(event) => form.setData('title', event.target.value)}
                            />
                        </Field>
                    </div>
                    <Field label="Due on" error={form.errors.due_on}>
                        <Input
                            type="date"
                            value={form.data.due_on}
                            onChange={(event) => form.setData('due_on', event.target.value)}
                        />
                    </Field>
                    <label className="flex items-center gap-1.5 pb-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data.closed}
                            onChange={(event) => form.setData('closed', event.target.checked)}
                        />
                        Closed
                    </label>
                    <div className="flex gap-2 pb-1">
                        <SubmitButton disabled={form.processing}>Save</SubmitButton>
                        <button
                            type="button"
                            onClick={remove}
                            className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                        >
                            Delete
                        </button>
                    </div>
                </div>
                <Field label="Description" error={form.errors.description}>
                    <Textarea
                        rows={2}
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                    />
                </Field>
            </form>
        </li>
    );
}

export default function Milestones({ repository, owner, milestones, can_write }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ title: '', description: '', due_on: '' });

    function create(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/milestones`, {
            preserveScroll: true,
            onSuccess: () => form.reset('title', 'description', 'due_on'),
        });
    }

    return (
        <AppLayout wide>
            <Head title={`Milestones · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <h1 className="mb-4 text-lg font-medium">Milestones</h1>

            {can_write && (
                <form onSubmit={create} className="mb-6 max-w-2xl space-y-3">
                    <div className="grid gap-3 sm:grid-cols-[1.5fr_10rem]">
                        <Field label="Title" error={form.errors.title}>
                            <Input
                                value={form.data.title}
                                onChange={(event) => form.setData('title', event.target.value)}
                                placeholder="v1.0"
                            />
                        </Field>
                        <Field label="Due on" error={form.errors.due_on}>
                            <Input
                                type="date"
                                value={form.data.due_on}
                                onChange={(event) => form.setData('due_on', event.target.value)}
                            />
                        </Field>
                    </div>
                    <Field label="Description" error={form.errors.description}>
                        <Textarea
                            rows={2}
                            value={form.data.description}
                            onChange={(event) => form.setData('description', event.target.value)}
                        />
                    </Field>
                    <SubmitButton disabled={form.processing}>Create milestone</SubmitButton>
                </form>
            )}

            {milestones.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No milestones yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {milestones.map((milestone) =>
                        can_write ? (
                            <MilestoneEditor key={milestone.id} base={base} milestone={milestone} />
                        ) : (
                            <li key={milestone.id} className="px-4 py-3">
                                <div className="flex flex-wrap items-center gap-2">
                                    <span className="font-medium">{milestone.title}</span>
                                    <span
                                        className={`rounded-full px-2 py-0.5 text-xs ${
                                            milestone.closed
                                                ? 'bg-[#ededeb] text-[#706f6c] dark:bg-[#262625] dark:text-[#A1A09A]'
                                                : 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200'
                                        }`}
                                    >
                                        {milestone.closed ? 'closed' : 'open'}
                                    </span>
                                    {milestone.due_on && (
                                        <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                            due {formatDate(milestone.due_on)}
                                        </span>
                                    )}
                                    <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {milestone.issue_count} {milestone.issue_count === 1 ? 'issue' : 'issues'}
                                    </span>
                                </div>
                                {milestone.description && (
                                    <p className="mt-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                        {milestone.description}
                                    </p>
                                )}
                            </li>
                        ),
                    )}
                </ul>
            )}
        </AppLayout>
    );
}
