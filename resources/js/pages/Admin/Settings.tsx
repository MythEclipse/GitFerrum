import { FormEvent } from 'react';
import { Head, useForm } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { SharedProps } from '../../types';

interface Props extends SharedProps {
    registration_enabled: boolean;
    maintenance_mode: boolean;
    max_repository_storage_mb: number;
}

export default function AdminSettings({ registration_enabled, maintenance_mode, max_repository_storage_mb }: Props) {
    const form = useForm({
        registration_enabled,
        maintenance_mode,
        max_repository_storage_mb,
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.patch('/admin/settings');
    }

    return (
        <AppLayout wide>
            <Head title="Admin settings" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="settings" />

            <form onSubmit={save} className="max-w-2xl space-y-5 rounded-lg border border-line bg-panel p-4 sm:p-6">
                <h2 className="text-base font-semibold">Site settings</h2>

                <label className="flex items-start gap-3">
                    <input
                        type="checkbox"
                        className="mt-0.5 size-4 accent-accent"
                        checked={form.data.registration_enabled}
                        onChange={(event) => form.setData('registration_enabled', event.target.checked)}
                    />
                    <span>
                        <span className="block text-sm font-medium">Open registration</span>
                        <span className="block text-xs text-muted">
                            When off, neither the password form nor social sign-in can create new accounts.
                        </span>
                    </span>
                </label>

                <label className="flex items-start gap-3 border-t border-line pt-4">
                    <input
                        type="checkbox"
                        className="mt-0.5 size-4 accent-accent"
                        checked={form.data.maintenance_mode}
                        onChange={(event) => form.setData('maintenance_mode', event.target.checked)}
                    />
                    <span>
                        <span className="block text-sm font-medium">Maintenance mode</span>
                        <span className="block text-xs text-muted">
                            Every request except /up, /metrics, login/logout and /admin answers 503.
                        </span>
                    </span>
                </label>

                <label className="block border-t border-line pt-4">
                    <span className="block text-sm font-medium">Repository storage quota (MiB)</span>
                    <input
                        type="number"
                        min={0}
                        value={form.data.max_repository_storage_mb}
                        onChange={(event) => form.setData('max_repository_storage_mb', Number(event.target.value) || 0)}
                        className="mt-1.5 min-h-10 w-40 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none focus:border-accent focus:ring-2 focus:ring-accent/20"
                    />
                    <span className="mt-1.5 block text-xs text-muted">
                        Per-repository directory size limit; pushes are refused with 413 once the repository reaches it.
                        0 means unlimited.
                    </span>
                </label>

                <div className="border-t border-line pt-4">
                    <SubmitButton disabled={form.processing}>Save settings</SubmitButton>
                </div>
            </form>
        </AppLayout>
    );
}
