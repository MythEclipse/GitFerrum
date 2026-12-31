import { FormEvent } from 'react';
import { Head, useForm } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { Card, Field, Input, PageHeader, SubmitButton } from '../../components/Form';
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
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="settings" />

            <Card className="max-w-2xl p-4 sm:p-6">
                <form onSubmit={save} className="space-y-5" aria-busy={form.processing}>
                    <h2 className="gf-section-title">Site settings</h2>

                    <label className="flex min-h-10 cursor-pointer items-start gap-3 py-1">
                        <input
                            type="checkbox"
                            className="mt-0.5 size-4 accent-accent"
                            checked={form.data.registration_enabled}
                            onChange={(event) => form.setData('registration_enabled', event.target.checked)}
                        />
                        <span>
                            <span className="block text-sm font-medium text-ink">Open registration</span>
                            <span className="block text-xs text-muted">
                                When off, neither the password form nor social sign-in can create new accounts.
                            </span>
                        </span>
                    </label>

                    <label className="flex min-h-10 cursor-pointer items-start gap-3 border-t border-line pt-4">
                        <input
                            type="checkbox"
                            className="mt-0.5 size-4 accent-accent"
                            checked={form.data.maintenance_mode}
                            onChange={(event) => form.setData('maintenance_mode', event.target.checked)}
                        />
                        <span>
                            <span className="block text-sm font-medium text-ink">Maintenance mode</span>
                            <span className="block text-xs text-muted">
                                Every request except /up, /metrics, login/logout and /admin answers 503.
                            </span>
                        </span>
                    </label>

                    <div className="border-t border-line pt-4">
                        <Field
                            label="Repository storage quota (MiB)"
                            hint="Per-repository directory size limit; pushes are refused with 413 once the repository reaches it. 0 means unlimited."
                        >
                            <Input
                                type="number"
                                min={0}
                                value={form.data.max_repository_storage_mb}
                                onChange={(event) =>
                                    form.setData('max_repository_storage_mb', Number(event.target.value) || 0)
                                }
                                className="w-40"
                            />
                        </Field>
                    </div>

                    <div className="border-t border-line pt-4">
                        <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                            Save settings
                        </SubmitButton>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
