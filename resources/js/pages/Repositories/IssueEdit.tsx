import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton, Textarea, inputClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import {
    IssueFields,
    LabelChip,
    MilestoneChip,
    Profile,
    Repository,
    SharedProps,
    UserChip,
    useShared,
} from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    issue: IssueFields;
    labels: LabelChip[];
    milestones: MilestoneChip[];
    assignees: UserChip[];
    can_admin: boolean;
}

export default function IssueEdit({ repository, owner, issue, labels, milestones, assignees }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({
        title: issue.title,
        body: issue.body ?? '',
        label_ids: issue.label_ids,
        assignee_ids: issue.assignee_ids,
        milestone_id: issue.milestone_id,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/issues/${issue.number}`);
    }

    function toggle(field: 'label_ids' | 'assignee_ids', id: number) {
        const current = form.data[field];
        form.setData(field, current.includes(id) ? current.filter((value) => value !== id) : [...current, id]);
    }

    return (
        <AppLayout wide>
            <Head title={`Edit #${issue.number} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <form onSubmit={submit} className="max-w-3xl space-y-5">
                <h1 className="text-lg font-medium">Edit issue #{issue.number}</h1>
                <Field label="Title" error={form.errors.title}>
                    <Input value={form.data.title} onChange={(event) => form.setData('title', event.target.value)} />
                </Field>
                <Field label="Description" error={form.errors.body}>
                    <Textarea
                        rows={10}
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                    />
                </Field>

                <fieldset>
                    <legend className="mb-1 text-sm font-medium">Labels</legend>
                    {form.errors.label_ids && (
                        <p className="mb-1 text-xs text-red-600 dark:text-red-400">{form.errors.label_ids}</p>
                    )}
                    {labels.length === 0 ? (
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            This repository has no labels yet.{' '}
                            <Link href={`${base}/labels`} className="underline">
                                Create one
                            </Link>
                            .
                        </p>
                    ) : (
                        <div className="flex flex-wrap gap-3">
                            {labels.map((label) => (
                                <label key={label.id} className="flex items-center gap-1.5 text-sm">
                                    <input
                                        type="checkbox"
                                        checked={form.data.label_ids.includes(label.id)}
                                        onChange={() => toggle('label_ids', label.id)}
                                    />
                                    {label.name}
                                </label>
                            ))}
                        </div>
                    )}
                </fieldset>

                <fieldset>
                    <legend className="mb-1 text-sm font-medium">Assignees</legend>
                    {form.errors.assignee_ids && (
                        <p className="mb-1 text-xs text-red-600 dark:text-red-400">{form.errors.assignee_ids}</p>
                    )}
                    <div className="flex flex-wrap gap-3">
                        {assignees.map((user) => (
                            <label key={user.id} className="flex items-center gap-1.5 text-sm">
                                <input
                                    type="checkbox"
                                    checked={form.data.assignee_ids.includes(user.id)}
                                    onChange={() => toggle('assignee_ids', user.id)}
                                />
                                {user.username}
                            </label>
                        ))}
                    </div>
                </fieldset>

                <Field label="Milestone" error={form.errors.milestone_id}>
                    <select
                        className={inputClass}
                        value={form.data.milestone_id ?? ''}
                        onChange={(event) =>
                            form.setData('milestone_id', event.target.value ? Number(event.target.value) : null)
                        }
                    >
                        <option value="">No milestone</option>
                        {milestones.map((milestone) => (
                            <option key={milestone.id} value={milestone.id}>
                                {milestone.title}
                                {milestone.closed ? ' (closed)' : ''}
                            </option>
                        ))}
                    </select>
                </Field>

                {form.errors.milestone_id && (
                    <p className="text-xs text-red-600 dark:text-red-400">{form.errors.milestone_id}</p>
                )}

                <div className="flex gap-3">
                    <SubmitButton disabled={form.processing}>Save changes</SubmitButton>
                    <Link
                        href={`${base}/issues/${issue.number}`}
                        className="px-3 py-2 text-sm text-[#706f6c] hover:underline dark:text-[#A1A09A]"
                    >
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
