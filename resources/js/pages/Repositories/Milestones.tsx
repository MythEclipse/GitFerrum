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
    Textarea,
    buttonClass,
} from '../../components/Form';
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
            return actions.delete(`${base}/milestones/${milestone.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-4">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Badge tone={milestone.closed ? 'neutral' : 'ok'}>{milestone.closed ? 'closed' : 'open'}</Badge>
                    <span className="gf-tabular">
                        {milestone.issue_count} {milestone.issue_count === 1 ? 'issue' : 'issues'}
                    </span>
                    {milestone.due_on && (
                        <span>
                            due <span className="gf-tabular">{formatDate(milestone.due_on)}</span>
                        </span>
                    )}
                </div>
                <ActionButton type="button" onClick={remove} className={buttonClass('danger', 'sm')}>
                    Delete
                </ActionButton>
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
                    <label className="flex min-h-10 items-center gap-1.5 text-sm">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={form.data.closed}
                            onChange={(event) => form.setData('closed', event.target.checked)}
                        />
                        Closed
                    </label>
                    <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                        Save
                    </SubmitButton>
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

            <PageHeader eyebrow="Issues" title="Milestones" description="Track issues toward a version or a date." />

            {can_write && (
                <Card className="mb-6 max-w-2xl p-4 sm:p-5">
                    <h2 className="gf-section-title">New milestone</h2>
                    <form onSubmit={create} className="mt-4 space-y-3">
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
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Create milestone
                        </SubmitButton>
                    </form>
                </Card>
            )}

            {milestones.length === 0 ? (
                <EmptyState
                    title="No milestones yet."
                    description="Milestones group issues and pull requests toward a release."
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {milestones.map((milestone) =>
                        can_write ? (
                            <MilestoneEditor key={milestone.id} base={base} milestone={milestone} />
                        ) : (
                            <li key={milestone.id} className="px-4 py-3">
                                <div className="flex flex-wrap items-center gap-2">
                                    <span className="font-medium text-ink">{milestone.title}</span>
                                    <Badge tone={milestone.closed ? 'neutral' : 'ok'}>
                                        {milestone.closed ? 'closed' : 'open'}
                                    </Badge>
                                    {milestone.due_on && (
                                        <span className="text-xs text-muted">
                                            due <span className="gf-tabular">{formatDate(milestone.due_on)}</span>
                                        </span>
                                    )}
                                    <span className="gf-tabular text-xs text-muted">
                                        {milestone.issue_count} {milestone.issue_count === 1 ? 'issue' : 'issues'}
                                    </span>
                                </div>
                                {milestone.description && (
                                    <p className="mt-1 text-sm text-muted">{milestone.description}</p>
                                )}
                            </li>
                        ),
                    )}
                </ul>
            )}
        </AppLayout>
    );
}
