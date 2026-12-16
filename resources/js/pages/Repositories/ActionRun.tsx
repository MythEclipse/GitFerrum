import { Head, Link, router } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WorkflowArtifactRow, WorkflowRunRow } from '../../types';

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

export default function ActionRun({ repository, owner, run, logs, artifacts, can_write }: Props) {
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`${run.workflow_name} run #${run.id} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="actions" />

            <p className="mb-1 text-sm">
                <Link href={`${base}/actions`} className="hover:underline">
                    Actions
                </Link>{' '}
                / {run.workflow_name} #{run.id}
            </p>
            <h1 className="mb-2 text-lg font-medium">
                {run.workflow_name} #{run.id} — {run.status_label}
            </h1>
            <p className="mb-4 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                on <span className="font-mono">{run.reference}</span> at{' '}
                <span className="font-mono">{run.sha.slice(0, 12)}</span> · {run.event}
                {run.actor ? ` · by ${run.actor}` : ''}
                {can_write && !['success', 'failure', 'cancelled'].includes(run.status) && (
                    <>
                        {' · '}
                        <button
                            type="button"
                            onClick={() => router.post(`${base}/actions/runs/${run.id}/cancel`)}
                            className="text-red-600 hover:underline"
                        >
                            Cancel run
                        </button>
                    </>
                )}
            </p>

            <ol className="mb-6 space-y-2 text-sm">
                {run.jobs.map((job) => (
                    <li
                        key={job.id}
                        className="flex flex-wrap items-center gap-2 rounded-md border border-[#e3e3e0] px-3 py-2 dark:border-[#3E3E3A]"
                    >
                        <span className="font-medium">{job.name}</span>
                        <span className="text-xs">{job.status_label}</span>
                        {job.runner && (
                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">runner: {job.runner}</span>
                        )}
                        <span className="ml-auto font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            job #{job.id}
                        </span>
                    </li>
                ))}
            </ol>

            {artifacts.length > 0 && (
                <section className="mb-6">
                    <h2 className="mb-2 text-sm font-medium">Artifacts</h2>
                    <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                        {artifacts.map((artifact) => (
                            <li key={artifact.name} className="flex flex-wrap items-center gap-2 px-4 py-2">
                                <span className="font-medium">{artifact.name}</span>
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {artifact.filename} · {artifact.size_bytes} bytes · sha256{' '}
                                    <span className="font-mono">{artifact.sha256.slice(0, 12)}</span>
                                </span>
                                <a
                                    href={`/api/repositories/${owner.username}/${repository.name}/actions/runs/${run.id}/artifacts/${artifact.name}`}
                                    className="ml-auto text-xs underline"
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
                    <h2 className="mb-1 text-sm font-medium">Logs · {log.name}</h2>
                    <pre className="max-h-96 overflow-auto rounded-md border border-[#e3e3e0] bg-[#FAFAF9] p-3 text-xs whitespace-pre-wrap dark:border-[#3E3E3A] dark:bg-[#1f1f1e]">
                        {log.content || 'No output yet.'}
                    </pre>
                </section>
            ))}
        </AppLayout>
    );
}
