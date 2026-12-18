import { FormEvent } from 'react';
import { Head, Link, router, useForm } from '@inertiajs/react';

import { Field, Input, SubmitButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, RunnerRow, SharedProps, WorkflowDefinitionRow, WorkflowRunRow } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    definitions: WorkflowDefinitionRow[];
    runs: WorkflowRunRow[];
    runners: RunnerRow[];
    can_admin: boolean;
    can_write: boolean;
}

const card = 'rounded-lg border border-line bg-panel p-4 sm:p-5';

export default function Actions({ repository, owner, definitions, runs, runners, can_write }: Props) {
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ workflow: definitions[0]?.name ?? '', reference: '' });

    function trigger(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/actions/runs`);
    }

    function cancel(run: number) {
        router.post(`${base}/actions/runs/${run}/cancel`, {}, { preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Actions · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="actions" />

            <h1 className="mb-5 text-2xl font-semibold">Actions</h1>

            <section className={`mb-6 ${card}`}>
                <h2 className="text-base font-semibold">Workflows</h2>
                {definitions.length === 0 ? (
                    <div className="mt-3">
                        <p className="text-sm text-muted">
                            No workflow definitions yet. Add{' '}
                            <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">
                                .gitferrum/workflows/ci.json
                            </code>{' '}
                            on the default branch:
                        </p>
                        <pre className="mt-2 overflow-x-auto rounded-md bg-sunken p-3 font-mono text-xs">
                            {'{"name": "CI", "jobs": ["build", "test"], "on": ["manual", "push"]}'}
                        </pre>
                    </div>
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                        {definitions.map((definition) => (
                            <li
                                key={definition.path}
                                className="flex flex-wrap items-center gap-x-2 gap-y-0.5 px-4 py-2.5"
                            >
                                <span className="font-medium">{definition.name}</span>
                                <span className="font-mono text-xs text-muted">{definition.path}</span>
                                <span className="text-xs text-muted">
                                    jobs: {definition.jobs.join(', ')} · on: {definition.events.join(', ')}
                                    {definition.schedule ? ` (${definition.schedule} UTC)` : ''}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
                {can_write && definitions.length > 0 && (
                    <form onSubmit={trigger} className="mt-4 flex flex-wrap items-end gap-3">
                        <div className="min-w-40 flex-1">
                            <Field label="Workflow" error={form.errors.workflow}>
                                <select
                                    value={form.data.workflow}
                                    onChange={(event) => form.setData('workflow', event.target.value)}
                                    className="min-h-10 w-full rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none focus:border-accent"
                                >
                                    {definitions.map((definition) => (
                                        <option key={definition.path} value={definition.name}>
                                            {definition.name}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        </div>
                        <div className="min-w-40 flex-1">
                            <Field label="Branch (default branch when empty)" error={form.errors.reference}>
                                <Input
                                    value={form.data.reference}
                                    onChange={(event) => form.setData('reference', event.target.value)}
                                    placeholder={repository.default_branch}
                                />
                            </Field>
                        </div>
                        <SubmitButton disabled={form.processing}>Run workflow</SubmitButton>
                    </form>
                )}
            </section>

            <section className={`mb-6 ${card}`}>
                <h2 className="text-base font-semibold">Runs</h2>
                {runs.length === 0 ? (
                    <p className="mt-3 rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                        No workflow runs yet.
                    </p>
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                        {runs.map((run) => (
                            <li
                                key={run.id}
                                className="flex flex-wrap items-center gap-x-2 gap-y-0.5 px-4 py-2.5 transition-colors hover:bg-sunken/60"
                            >
                                <Link
                                    href={`${base}/actions/runs/${run.id}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {run.workflow_name}
                                </Link>
                                <span className="rounded bg-sunken px-1.5 font-mono text-xs">
                                    {run.sha.slice(0, 7)}
                                </span>
                                <span className="text-xs text-muted">
                                    on {run.reference} · {run.status_label}
                                    {run.actor ? ` · by ${run.actor}` : ''}
                                </span>
                                {can_write && !['success', 'failure', 'cancelled'].includes(run.status) && (
                                    <button
                                        type="button"
                                        onClick={() => cancel(run.id)}
                                        className="ml-auto inline-flex min-h-8 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft"
                                    >
                                        Cancel
                                    </button>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <section className={card}>
                <h2 className="text-base font-semibold">Runners</h2>
                {runners.length === 0 ? (
                    <div className="mt-3">
                        <p className="text-sm text-muted">No runners registered. Register one with a write token:</p>
                        <pre className="mt-2 overflow-x-auto rounded-md bg-sunken p-3 font-mono text-xs">
                            {`POST /api/repositories/${owner.username}/${repository.name}/runners`}
                        </pre>
                    </div>
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-lg border border-line text-sm">
                        {runners.map((runner) => (
                            <li key={runner.id} className="flex flex-wrap items-center gap-2 px-4 py-2.5">
                                <span className="font-medium">{runner.name}</span>
                                <span className="font-mono text-xs text-muted">{runner.token_prefix}…</span>
                                <span className="ml-auto text-xs text-faint">
                                    {runner.last_seen_at ? `last seen ${runner.last_seen_at}` : 'never seen'}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AppLayout>
    );
}
