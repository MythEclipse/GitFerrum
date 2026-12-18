import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import AppLayout from '../../layouts/AppLayout';
import { AdminJobRunRow, SharedProps, formatDateTime } from '../../types';

interface Props extends SharedProps {
    runs: AdminJobRunRow[];
    queued_jobs: number;
    running_jobs: number;
}

export default function AdminJobs({ runs, queued_jobs, running_jobs }: Props) {
    return (
        <AppLayout wide>
            <Head title="Admin jobs" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="jobs" />

            <p className="mb-4 text-sm">
                Queued jobs: <strong>{queued_jobs}</strong> · Running jobs: <strong>{running_jobs}</strong>
            </p>

            {runs.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No workflow runs yet.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                    <table className="w-full text-sm whitespace-nowrap">
                        <thead className="bg-sunken text-left text-xs text-muted">
                            <tr>
                                <th className="px-4 py-2.5">Run</th>
                                <th className="px-4 py-2.5">Repository</th>
                                <th className="px-4 py-2.5">Event</th>
                                <th className="px-4 py-2.5">Ref</th>
                                <th className="px-4 py-2.5">Status</th>
                                <th className="px-4 py-2.5">Jobs</th>
                                <th className="px-4 py-2.5">Created</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {runs.map((run) => (
                                <tr key={run.id}>
                                    <td className="px-4 py-2.5">
                                        <span className="font-medium">{run.workflow_name}</span>
                                        <span className="ml-1 text-xs text-muted">#{run.id}</span>
                                    </td>
                                    <td className="px-4 py-2.5">{run.repository}</td>
                                    <td className="px-4 py-2.5 text-xs">{run.event}</td>
                                    <td className="px-4 py-2.5 font-mono text-xs">{run.reference}</td>
                                    <td className="px-4 py-2.5 text-xs">{run.status_label}</td>
                                    <td className="px-4 py-2.5 text-xs">
                                        {run.jobs_done}/{run.jobs_total}
                                    </td>
                                    <td className="px-4 py-2.5 text-xs text-muted">{formatDateTime(run.created_at)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
