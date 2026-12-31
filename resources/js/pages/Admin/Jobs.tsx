import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { Badge, Card, EmptyState, PageHeader } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { AdminJobRunRow, SharedProps, WorkflowStatus, formatDateTime } from '../../types';

interface Props extends SharedProps {
    runs: AdminJobRunRow[];
    queued_jobs: number;
    running_jobs: number;
}

const statusTone: Record<WorkflowStatus, 'ok' | 'danger' | 'neutral' | 'info' | 'warn'> = {
    queued: 'warn',
    in_progress: 'info',
    success: 'ok',
    failure: 'danger',
    cancelled: 'neutral',
};

export default function AdminJobs({ runs, queued_jobs, running_jobs }: Props) {
    return (
        <AppLayout wide>
            <Head title="Admin jobs" />
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="jobs" />

            <div className="mb-6 grid grid-cols-2 gap-3 sm:max-w-md">
                <Card className="p-4">
                    <div className="gf-eyebrow">Queued jobs</div>
                    <div className="mt-1 text-2xl font-semibold gf-tabular">{queued_jobs}</div>
                </Card>
                <Card className="p-4">
                    <div className="gf-eyebrow">Running jobs</div>
                    <div className="mt-1 text-2xl font-semibold gf-tabular">{running_jobs}</div>
                </Card>
            </div>

            {runs.length === 0 ? (
                <EmptyState title="No workflow runs yet" description="Workflow runs will appear here as they start." />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">Run</th>
                                <th scope="col">Repository</th>
                                <th scope="col">Event</th>
                                <th scope="col">Ref</th>
                                <th scope="col">Status</th>
                                <th scope="col" data-numeric>
                                    Jobs
                                </th>
                                <th scope="col">Created</th>
                            </tr>
                        </thead>
                        <tbody>
                            {runs.map((run) => (
                                <tr key={run.id}>
                                    <td>
                                        <span className="font-medium">{run.workflow_name}</span>
                                        <span className="ml-1 text-xs text-muted gf-tabular">#{run.id}</span>
                                    </td>
                                    <td>{run.repository}</td>
                                    <td className="text-xs">{run.event}</td>
                                    <td className="font-mono text-xs">{run.reference}</td>
                                    <td>
                                        <Badge tone={statusTone[run.status]}>{run.status_label}</Badge>
                                    </td>
                                    <td data-numeric className="text-xs">
                                        {run.jobs_done}/{run.jobs_total}
                                    </td>
                                    <td className="text-xs text-muted gf-tabular">{formatDateTime(run.created_at)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
