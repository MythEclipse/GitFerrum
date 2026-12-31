import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Field, Input, PageHeader, SubmitButton, Textarea, buttonClass } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';

export default function OrganizationCreate() {
    const form = useForm({ name: '', description: '', avatar_url: '' });

    function save(event: FormEvent) {
        event.preventDefault();
        form.post('/organizations');
    }

    return (
        <AppLayout>
            <Head title="New organization" />
            <PageHeader eyebrow="Teams" title="New organization" />
            <Card className="max-w-2xl p-4 sm:p-6">
                <form onSubmit={save} className="space-y-4" aria-busy={form.processing}>
                    <Field label="Name" error={form.errors.name}>
                        <Input
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            placeholder="Acme Labs"
                        />
                    </Field>
                    <Field label="Description" error={form.errors.description}>
                        <Textarea
                            value={form.data.description}
                            onChange={(event) => form.setData('description', event.target.value)}
                            rows={3}
                        />
                    </Field>
                    <Field label="Avatar URL" error={form.errors.avatar_url}>
                        <Input
                            value={form.data.avatar_url}
                            onChange={(event) => form.setData('avatar_url', event.target.value)}
                            placeholder="https://example.com/avatar.png"
                        />
                    </Field>
                    <div className="flex flex-wrap items-center gap-3 pt-1">
                        <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                            Create organization
                        </SubmitButton>
                        <Link href="/organizations" className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
