import { useEffect } from 'react';
import { Spinner } from '../../components/Loading';
import { actions } from '../../support/actions';
import { Head, Link, usePoll } from '@inertiajs/react';

import { ActionButton, Badge, PageHeader, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WorkflowArtifactRow, WorkflowRunRow, WorkflowStatus } from '../../types';

interface JobLog {
    job: number;
    name: string;
    content: string;
}

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    run: WorkflowRunRow;
    logs: JobLog[];
    artifacts: WorkflowArtifactRow[];
    can_write: boolean;
}

const statusTone: Record<WorkflowStatus, 'ok' | 'danger' | 'neutral' | 'info' | 'warn'> = {
    queued: 'warn',
    in_progress: 'info',
    success: 'ok',
    failure: 'danger',
    cancelled: 'neutral',
};

const statusDot: Record<WorkflowStatus, string> = {
    queued: 'bg-warn',
    in_progress: 'bg-info',
    success: 'bg-ok',
    failure: 'bg-danger',
    cancelled: 'bg-faint',
};

export default function ActionRun({ repository, owner, run, logs, artifacts, can_write }: Props) {
    const base = `/${owner.username}/${repository.name}`;
    const active = run.status === 'queued' || run.status === 'in_progress';
    const { start, stop } = usePoll(3000, { only: ['run', 'logs', 'artifacts'] }, { autoStart: false });

    useEffect(() => {
        if (active) start();
        else stop();
    }, [active, start, stop]);

    return (
        <AppLayout wide>
            <Head title={`${run.workflow_name} run #${run.id} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="actions" />

            <nav aria-label="Breadcrumb" className="mb-2 flex flex-wrap items-center gap-1 text-sm text-muted">
                <Link href={`${base}/actions`} className="hover:text-ink hover:underline">
                    Actions
                </Link>
                <span aria-hidden="true">/</span>
                <span>
                    {run.workflow_name} #{run.id}
                </span>
            </nav>

            <PageHeader
                title={
                    <span className="flex flex-wrap items-center gap-2">
                        <span>
                            {run.workflow_name} #{run.id}
                        </span>
                        <Badge tone={statusTone[run.status]}>{run.status_label}</Badge>
                    </span>
                }
                description={
                    <>
                        on <span className="font-mono">{run.reference}</span> at{' '}
                        <span className="font-mono">{run.sha.slice(0, 12)}</span> · {run.event}
                        {run.actor ? ` · by ${run.actor}` : ''}
                    </>
                }
                actions={
                    can_write && !['success', 'failure', 'cancelled'].includes(run.status) ? (
                        <ActionButton
                            type="button"
                            onClick={() => actions.post(`${base}/actions/runs/${run.id}/cancel`)}
                            className={buttonClass('danger', 'sm')}
                        >
                            Cancel run
                        </ActionButton>
                    ) : undefined
                }
            />

            <p role="status" className="mb-3 flex items-center gap-2 text-sm text-muted">
                {active ? (
                    <>
                        <Spinner />
                        {run.status === 'queued' ? 'Waiting for a runner…' : 'Workflow in progress…'} Logs update
                        automatically.
                    </>
                ) : (
                    `Run ${run.status_label.toLowerCase()}.`
                )}
            </p>

            <ol className="gf-card mb-6 divide-y divide-line overflow-hidden text-sm">
                {run.jobs.map((job) => (
                    <li key={job.id} className="flex flex-wrap items-center gap-2 px-4 py-3">
                        <span
                            aria-hidden="true"
                            className={`size-2.5 shrink-0 rounded-full ${statusDot[job.status]}`}
                        />
                        <span className="font-medium">{job.name}</span>
                        {(job.status === 'queued' || job.status === 'in_progress') && <Spinner />}
                        <Badge tone={statusTone[job.status]}>{job.status_label}</Badge>
                        {job.runner && <span className="text-xs text-muted">runner: {job.runner}</span>}
                        <span className="gf-tabular ml-auto font-mono text-xs text-muted">job #{job.id}</span>
                    </li>
                ))}
            </ol>

            {artifacts.length > 0 && (
                <section className="mb-6">
                    <h2 className="gf-section-title mb-3">Artifacts</h2>
                    <ul className="gf-card divide-y divide-line overflow-hidden text-sm">
                        {artifacts.map((artifact) => (
                            <li
                                key={artifact.name}
                                className="flex min-h-10 flex-wrap items-center gap-2 px-4 py-2 transition-colors hover:bg-panel-hover"
                            >
                                <span className="font-medium">{artifact.name}</span>
                                <span className="text-xs text-muted">
                                    {artifact.filename} ·{' '}
                                    <span className="gf-tabular">{artifact.size_bytes} bytes</span> · sha256{' '}
                                    <span className="font-mono">{artifact.sha256.slice(0, 12)}</span>
                                </span>
                                <a
                                    href={`/api/repositories/${owner.username}/${repository.name}/actions/runs/${run.id}/artifacts/${artifact.name}`}
                                    className={buttonClass('secondary', 'sm', 'ml-auto')}
                                >
                                    Download
                                </a>
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {logs.map((log) => (
                <section key={log.job} className="mb-5">
                    <h2 className="gf-eyebrow mb-2">Logs · {log.name}</h2>
                    <pre className="max-h-96 overflow-auto rounded-lg border border-line bg-code-bg p-3 font-mono text-xs leading-5 whitespace-pre-wrap text-ink">
                        {log.content || 'No output yet.'}
                    </pre>
                </section>
            ))}
        </AppLayout>
    );
}
