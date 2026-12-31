import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Field, Input, PageHeader, SubmitButton, Textarea, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WikiPageView, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    page: WikiPageView | null;
    can_admin: boolean;
}

export default function WikiForm({ repository, owner, page }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({
        title: page?.title ?? '',
        body: page?.body ?? '',
    });

    function save(event: FormEvent) {
        event.preventDefault();
        if (page) {
            form.patch(`${base}/wiki/${page.slug}`, { preserveScroll: true });
        } else {
            form.post(`${base}/wiki`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout>
            <Head title={`${page ? 'Edit' : 'New'} wiki page · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="wiki" canAdmin={auth.user?.is_admin} />

            <PageHeader eyebrow="Wiki" title={page ? 'Edit wiki page' : 'New wiki page'} />

            <Card className="max-w-3xl p-4 sm:p-6">
                <form onSubmit={save} className="space-y-4">
                    <Field label="Title" error={form.errors.title}>
                        <Input
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                            placeholder="Getting started"
                        />
                    </Field>
                    <Field label="Body" error={form.errors.body}>
                        <Textarea
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                            rows={16}
                            className="font-mono"
                        />
                    </Field>
                    <div className="flex flex-wrap items-center gap-2">
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            {page ? 'Save page' : 'Create page'}
                        </SubmitButton>
                        <Link
                            href={page ? `${base}/wiki/${page.slug}` : `${base}/wiki`}
                            className={buttonClass('ghost')}
                        >
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
