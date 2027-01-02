import { useEffect } from 'react';
import { Spinner } from '../../components/Loading';
import { actions } from '../../support/actions';
import { FormEvent } from 'react';
import { Head, Link, useForm, usePoll } from '@inertiajs/react';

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
    inputClass,
} from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import {
    Profile,
    Repository,
    RunnerRow,
    SharedProps,
    WorkflowDefinitionRow,
    WorkflowRunRow,
    WorkflowStatus,
} from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    definitions: WorkflowDefinitionRow[];
    runs: WorkflowRunRow[];
    runners: RunnerRow[];
    can_admin: boolean;
    can_write: boolean;
}

const statusTone: Record<WorkflowStatus, 'ok' | 'danger' | 'neutral' | 'info' | 'warn'> = {
    queued: 'warn',
    in_progress: 'info',
    success: 'ok',
    failure: 'danger',
    cancelled: 'neutral',
};

export default function Actions({ repository, owner, definitions, runs, runners, can_write }: Props) {
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ workflow: definitions[0]?.name ?? '', reference: '' });
    const active = runs.some((run) => run.status === 'queued' || run.status === 'in_progress');
    const { start, stop } = usePoll(5000, { only: ['runs', 'runners'] }, { autoStart: false });

    useEffect(() => {
        if (active) start();
        else stop();
    }, [active, start, stop]);

    function trigger(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/actions/runs`);
    }

    function cancel(run: number) {
        return actions.post(`${base}/actions/runs/${run}/cancel`, {}, { preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Actions · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="actions" />

            <PageHeader eyebrow="CI" title="Actions" />

            <Card className="mb-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Workflows</h2>
                {definitions.length === 0 ? (
                    <div className="mt-3">
                        <p className="text-sm text-muted">
                            No workflow definitions yet. Add{' '}
                            <code className="rounded bg-code-bg px-1 font-mono text-xs text-ink">
                                .gitferrum/workflows/ci.json
                            </code>{' '}
                            on the default branch:
                        </p>
                        <pre className="mt-2 overflow-x-auto rounded-md border border-line bg-code-bg p-3 font-mono text-xs">
                            {'{"name": "CI", "jobs": ["build", "test"], "on": ["manual", "push"]}'}
                        </pre>
                    </div>
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
                        {definitions.map((definition) => (
                            <li
                                key={definition.path}
                                className="flex flex-wrap items-center gap-x-2 gap-y-0.5 px-4 py-2.5 transition-colors hover:bg-panel-hover"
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
                                    className={inputClass}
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
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Run workflow
                        </SubmitButton>
                    </form>
                )}
            </Card>

            <Card className="mb-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Runs</h2>
                {active && (
                    <p role="status" className="mt-2 flex items-center gap-2 text-xs text-muted">
                        <Spinner />
                        Workflows are running or queued. Status updates automatically.
                    </p>
                )}
                {runs.length === 0 ? (
                    <EmptyState className="mt-3" title="No workflow runs yet." />
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
                        {runs.map((run) => (
                            <li
                                key={run.id}
                                className="flex flex-wrap items-center gap-x-2 gap-y-1 px-4 py-2.5 transition-colors hover:bg-panel-hover"
                            >
                                <Link
                                    href={`${base}/actions/runs/${run.id}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {run.workflow_name}
                                </Link>
                                <Badge tone={statusTone[run.status]}>{run.status_label}</Badge>
                                <Badge mono>{run.sha.slice(0, 7)}</Badge>
                                <span className="text-xs text-muted">
                                    on {run.reference}
                                    {run.actor ? ` · by ${run.actor}` : ''}
                                </span>
                                {can_write && !['success', 'failure', 'cancelled'].includes(run.status) && (
                                    <ActionButton
                                        type="button"
                                        onClick={() => cancel(run.id)}
                                        className={buttonClass('danger', 'sm', 'ml-auto')}
                                    >
                                        Cancel
                                    </ActionButton>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </Card>

            <Card className="p-4 sm:p-5">
                <h2 className="gf-section-title">Runners</h2>
                {runners.length === 0 ? (
                    <EmptyState
                        className="mt-3"
                        title="No runners registered."
                        description="Register one with a write token:"
                        action={
                            <pre className="mx-auto inline-block max-w-full overflow-x-auto rounded-md border border-line bg-code-bg p-3 text-left font-mono text-xs text-ink">
                                {`POST /api/repositories/${owner.username}/${repository.name}/runners`}
                            </pre>
                        }
                    />
                ) : (
                    <ul className="mt-3 divide-y divide-line overflow-hidden rounded-md border border-line text-sm">
                        {runners.map((runner) => (
                            <li
                                key={runner.id}
                                className="flex flex-wrap items-center gap-2 px-4 py-2.5 transition-colors hover:bg-panel-hover"
                            >
                                <span className="font-medium">{runner.name}</span>
                                <span className="font-mono text-xs text-muted">{runner.token_prefix}…</span>
                                <span className="ml-auto text-xs text-faint">
                                    {runner.last_seen_at ? `last seen ${runner.last_seen_at}` : 'never seen'}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </Card>
        </AppLayout>
    );
}
