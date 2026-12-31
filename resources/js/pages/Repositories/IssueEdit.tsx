import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    Alert,
    Avatar,
    Card,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    Textarea,
    buttonClass,
    inputClass,
} from '../../components/Form';
import LabelPill from '../../components/LabelPill';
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
        <AppLayout>
            <Head title={`Edit #${issue.number} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <PageHeader
                eyebrow="Issues"
                title={
                    <span className="inline-flex flex-wrap items-baseline gap-2">
                        <span>Edit issue</span>
                        <span className="font-mono text-lg font-normal text-muted">#{issue.number}</span>
                    </span>
                }
            />

            <Card className="max-w-3xl p-4 sm:p-6">
                <form onSubmit={submit} className="space-y-5">
                    <Field label="Title" error={form.errors.title}>
                        <Input
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                    </Field>
                    <Field label="Description" error={form.errors.body}>
                        <Textarea
                            rows={10}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                        />
                    </Field>

                    <fieldset>
                        <legend className="mb-1.5 text-sm font-medium text-ink">Labels</legend>
                        {form.errors.label_ids && (
                            <div className="mb-2">
                                <Alert tone="error">{form.errors.label_ids}</Alert>
                            </div>
                        )}
                        {labels.length === 0 ? (
                            <p className="text-sm text-muted">
                                This repository has no labels yet.{' '}
                                <Link href={`${base}/labels`} className="underline">
                                    Create one
                                </Link>
                                .
                            </p>
                        ) : (
                            <div className="flex flex-wrap gap-2">
                                {labels.map((label) => (
                                    <label
                                        key={label.id}
                                        className="inline-flex min-h-10 cursor-pointer items-center gap-2 rounded-md border border-line bg-panel px-3 text-sm transition-colors hover:border-line-strong has-[:checked]:border-accent/50 has-[:checked]:bg-accent-soft"
                                    >
                                        <input
                                            type="checkbox"
                                            className="size-4 accent-accent"
                                            checked={form.data.label_ids.includes(label.id)}
                                            onChange={() => toggle('label_ids', label.id)}
                                        />
                                        <LabelPill label={label} />
                                    </label>
                                ))}
                            </div>
                        )}
                    </fieldset>

                    <fieldset>
                        <legend className="mb-1.5 text-sm font-medium text-ink">Assignees</legend>
                        {form.errors.assignee_ids && (
                            <div className="mb-2">
                                <Alert tone="error">{form.errors.assignee_ids}</Alert>
                            </div>
                        )}
                        <div className="flex flex-wrap gap-2">
                            {assignees.map((user) => (
                                <label
                                    key={user.id}
                                    className="inline-flex min-h-10 cursor-pointer items-center gap-2 rounded-md border border-line bg-panel px-3 text-sm transition-colors hover:border-line-strong has-[:checked]:border-accent/50 has-[:checked]:bg-accent-soft"
                                >
                                    <input
                                        type="checkbox"
                                        className="size-4 accent-accent"
                                        checked={form.data.assignee_ids.includes(user.id)}
                                        onChange={() => toggle('assignee_ids', user.id)}
                                    />
                                    <Avatar name={user.name || user.username} size="sm" />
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

                    <div className="flex flex-wrap items-center gap-2">
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Save changes
                        </SubmitButton>
                        <Link href={`${base}/issues/${issue.number}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
