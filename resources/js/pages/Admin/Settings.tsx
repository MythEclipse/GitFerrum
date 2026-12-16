import { FormEvent } from 'react';
import { Head, useForm } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { SharedProps } from '../../types';

interface Props extends SharedProps {
    registration_enabled: boolean;
    maintenance_mode: boolean;
}

export default function AdminSettings({ registration_enabled, maintenance_mode }: Props) {
    const form = useForm({
        registration_enabled,
        maintenance_mode,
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
                            When off, the registration form refuses new accounts.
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
                <SubmitButton disabled={form.processing}>Save settings</SubmitButton>
            </form>
        </AppLayout>
    );
}
