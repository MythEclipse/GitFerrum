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
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No workflow runs yet.</p>
            ) : (
                <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                    <table className="w-full text-sm">
                        <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                            <tr>
                                <th className="px-3 py-2">Run</th>
                                <th className="px-3 py-2">Repository</th>
                                <th className="px-3 py-2">Event</th>
                                <th className="px-3 py-2">Ref</th>
                                <th className="px-3 py-2">Status</th>
                                <th className="px-3 py-2">Jobs</th>
                                <th className="px-3 py-2">Created</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                            {runs.map((run) => (
                                <tr key={run.id}>
                                    <td className="px-3 py-2">
                                        <span className="font-medium">{run.workflow_name}</span>
                                        <span className="ml-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                            #{run.id}
                                        </span>
                                    </td>
                                    <td className="px-3 py-2">{run.repository}</td>
                                    <td className="px-3 py-2 text-xs">{run.event}</td>
                                    <td className="px-3 py-2 font-mono text-xs">{run.reference}</td>
                                    <td className="px-3 py-2 text-xs">{run.status_label}</td>
                                    <td className="px-3 py-2 text-xs">
                                        {run.jobs_done}/{run.jobs_total}
                                    </td>
                                    <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {formatDateTime(run.created_at)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
