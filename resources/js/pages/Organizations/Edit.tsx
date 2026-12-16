import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { OrganizationRow, SharedProps } from '../../types';

interface Props extends SharedProps {
    organization: OrganizationRow;
}

export default function OrganizationEdit({ organization }: Props) {
    const form = useForm({
        name: organization.name,
        description: organization.description ?? '',
        avatar_url: organization.avatar_url ?? '',
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.put(`/organizations/${organization.slug}`);
    }

    function destroy() {
        if (confirm(`Delete ${organization.name}?`)) {
            router.delete(`/organizations/${organization.slug}`);
        }
    }

    return (
        <AppLayout>
            <Head title={`Edit ${organization.name}`} />
            <h1 className="mb-4 text-lg font-medium">Edit {organization.name}</h1>
            <form onSubmit={save} className="max-w-2xl space-y-3">
                <Field label="Name" error={form.errors.name}>
                    <Input value={form.data.name} onChange={(event) => form.setData('name', event.target.value)} />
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
                <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    The URL slug <span className="font-mono">{organization.slug}</span> cannot be changed.
                </p>
                <div className="flex items-center gap-3">
                    <SubmitButton disabled={form.processing}>Save changes</SubmitButton>
                    <Link
                        href={`/organizations/${organization.slug}`}
                        className="text-sm text-[#706f6c] hover:underline dark:text-[#A1A09A]"
                    >
                        Cancel
                    </Link>
                    <button type="button" onClick={destroy} className="ml-auto text-sm text-red-600 hover:underline">
                        Delete organization
                    </button>
                </div>
            </form>
        </AppLayout>
    );
}
