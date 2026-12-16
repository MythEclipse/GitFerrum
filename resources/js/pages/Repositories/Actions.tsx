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

            <h1 className="mb-4 text-lg font-medium">Actions</h1>

            <section className="mb-6">
                <h2 className="mb-2 text-base font-medium">Workflows</h2>
                {definitions.length === 0 ? (
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        No workflow definitions. Add <code className="font-mono">.gitferrum/workflows/ci.json</code> on
                        the default branch with{' '}
                        <code className="font-mono">
                            {'{"name": "CI", "jobs": ["build", "test"], "on": ["manual", "push"]}'}
                        </code>
                        .
                    </p>
                ) : (
                    <ul className="mb-3 divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                        {definitions.map((definition) => (
                            <li key={definition.path} className="px-4 py-2">
                                <span className="font-medium">{definition.name}</span>{' '}
                                <span className="font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {definition.path}
                                </span>{' '}
                                <span className="text-xs">jobs: {definition.jobs.join(', ')}</span>{' '}
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    on: {definition.events.join(', ')}
                                    {definition.schedule ? ` (${definition.schedule} UTC)` : ''}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
                {can_write && definitions.length > 0 && (
                    <form onSubmit={trigger} className="flex max-w-xl flex-wrap items-end gap-2">
                        <div className="min-w-40 flex-1">
                            <Field label="Workflow" error={form.errors.workflow}>
                                <select
                                    value={form.data.workflow}
                                    onChange={(event) => form.setData('workflow', event.target.value)}
                                    className="w-full rounded-md border border-[#e3e3e0] bg-white px-2 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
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
                        <div className="pb-1">
                            <SubmitButton disabled={form.processing}>Run workflow</SubmitButton>
                        </div>
                    </form>
                )}
            </section>

            <section className="mb-6">
                <h2 className="mb-2 text-base font-medium">Runs</h2>
                {runs.length === 0 ? (
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No workflow runs yet.</p>
                ) : (
                    <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                        {runs.map((run) => (
                            <li key={run.id} className="flex flex-wrap items-center gap-2 px-4 py-2">
                                <Link href={`${base}/actions/runs/${run.id}`} className="font-medium hover:underline">
                                    {run.workflow_name}
                                </Link>
                                <span className="font-mono text-xs">{run.sha.slice(0, 7)}</span>
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    on {run.reference} · {run.status_label}
                                    {run.actor ? ` · by ${run.actor}` : ''}
                                </span>
                                {can_write && !['success', 'failure', 'cancelled'].includes(run.status) && (
                                    <button
                                        type="button"
                                        onClick={() => cancel(run.id)}
                                        className="ml-auto text-xs text-red-600 hover:underline"
                                    >
                                        Cancel
                                    </button>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <section>
                <h2 className="mb-2 text-base font-medium">Runners</h2>
                {runners.length === 0 ? (
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        No runners registered. Register one with{' '}
                        <code className="font-mono">
                            POST /api/repositories/{owner.username}/{repository.name}/runners
                        </code>{' '}
                        and a write token.
                    </p>
                ) : (
                    <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                        {runners.map((runner) => (
                            <li key={runner.id} className="flex items-center gap-2 px-4 py-2">
                                <span className="font-medium">{runner.name}</span>
                                <span className="font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {runner.token_prefix}…
                                </span>
                                <span className="ml-auto text-xs text-[#706f6c] dark:text-[#A1A09A]">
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
