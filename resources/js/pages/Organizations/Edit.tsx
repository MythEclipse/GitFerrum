import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Card,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    Textarea,
    buttonClass,
} from '../../components/Form';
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
            return actions.delete(`/organizations/${organization.slug}`);
        }
    }

    return (
        <AppLayout>
            <Head title={`Edit ${organization.name}`} />
            <PageHeader eyebrow="Teams" title={`Edit ${organization.name}`} />
            <Card className="max-w-2xl p-4 sm:p-6">
                <form onSubmit={save} className="space-y-4" aria-busy={form.processing}>
                    <Field label="Name" error={form.errors.name}>
                        <Input value={form.data.name} onChange={(event) => form.setData('name', event.target.value)} />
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
                    <p className="text-xs text-muted">
                        The URL slug <span className="font-mono text-ink">{organization.slug}</span> cannot be changed.
                    </p>
                    <div className="flex flex-wrap items-center gap-3 border-t border-line pt-4">
                        <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                            Save changes
                        </SubmitButton>
                        <Link href={`/organizations/${organization.slug}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                        <ActionButton
                            type="button"
                            onClick={destroy}
                            className={buttonClass('danger', 'md', 'ml-auto')}
                        >
                            Delete organization
                        </ActionButton>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
