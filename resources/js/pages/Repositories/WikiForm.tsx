import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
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
        <AppLayout wide>
            <Head title={`${page ? 'Edit' : 'New'} wiki page · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="wiki" canAdmin={auth.user?.is_admin} />

            <h1 className="mb-4 text-lg font-medium">{page ? 'Edit wiki page' : 'New wiki page'}</h1>

            <form onSubmit={save} className="max-w-3xl space-y-3">
                <Field label="Title" error={form.errors.title}>
                    <Input
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                        placeholder="Getting started"
                    />
                </Field>
                <Field label="Body" error={form.errors.body}>
                    <textarea
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                        rows={16}
                        className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 font-mono text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    />
                </Field>
                <div className="flex items-center gap-3">
                    <SubmitButton disabled={form.processing}>{page ? 'Save page' : 'Create page'}</SubmitButton>
                    <Link
                        href={page ? `${base}/wiki/${page.slug}` : `${base}/wiki`}
                        className="text-sm text-[#706f6c] hover:underline dark:text-[#A1A09A]"
                    >
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
