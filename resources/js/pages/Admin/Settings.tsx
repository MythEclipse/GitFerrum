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

            <form onSubmit={save} className="max-w-xl space-y-4">
                <label className="flex items-start gap-2">
                    <input
                        type="checkbox"
                        checked={form.data.registration_enabled}
                        onChange={(event) => form.setData('registration_enabled', event.target.checked)}
                    />
                    <span>
                        <span className="block text-sm font-medium">Open registration</span>
                        <span className="block text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            When off, neither the password form nor social sign-in can create new accounts.
                        </span>
                    </span>
                </label>
                <label className="flex items-start gap-2">
                    <input
                        type="checkbox"
                        checked={form.data.maintenance_mode}
                        onChange={(event) => form.setData('maintenance_mode', event.target.checked)}
                    />
                    <span>
                        <span className="block text-sm font-medium">Maintenance mode</span>
                        <span className="block text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            Every request except /up, /metrics, login/logout and /admin answers 503.
                        </span>
                    </span>
                </label>
                <label className="block">
                    <span className="block text-sm font-medium">Repository storage quota (MiB)</span>
                    <input
                        type="number"
                        min={0}
                        value={form.data.max_repository_storage_mb}
                        onChange={(event) => form.setData('max_repository_storage_mb', Number(event.target.value) || 0)}
                        className="mt-1 w-40 rounded-md border border-[#e3e3e0] px-2 py-1 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    />
                    <span className="mt-1 block text-xs text-[#706f6c] dark:text-[#A1A09A]">
                        Per-repository directory size limit; pushes are refused with 413 once the repository reaches it.
                        0 means unlimited.
                    </span>
                </label>
                <SubmitButton disabled={form.processing}>Save settings</SubmitButton>
            </form>
        </AppLayout>
    );
}
