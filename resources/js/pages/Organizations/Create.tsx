import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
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
            <h1 className="mb-4 text-lg font-medium">New organization</h1>
            <form onSubmit={save} className="max-w-2xl space-y-3">
                <Field label="Name" error={form.errors.name}>
                    <Input
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                        placeholder="Acme Labs"
                    />
                </Field>
                <Field label="Description" error={form.errors.description}>
                    <textarea
                        value={form.data.description}
                        onChange={(event) => form.setData('description', event.target.value)}
                        rows={3}
                        className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    />
                </Field>
                <Field label="Avatar URL" error={form.errors.avatar_url}>
                    <Input
                        value={form.data.avatar_url}
                        onChange={(event) => form.setData('avatar_url', event.target.value)}
                        placeholder="https://example.com/avatar.png"
                    />
                </Field>
                <div className="flex items-center gap-3">
                    <SubmitButton disabled={form.processing}>Create organization</SubmitButton>
                    <Link href="/organizations" className="text-sm text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
