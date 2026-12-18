import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    can_admin: boolean;
}

export default function DiscussionCreate({ repository, owner }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ title: '', body: '' });

    function save(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/discussions`, { preserveScroll: true });
    }

    return (
        <AppLayout>
            <Head title={`New discussion · ${owner.username}/${repository.name}`} />
            <RepoHeader
                owner={owner.username}
                repository={repository}
                active="discussions"
                canAdmin={auth.user?.is_admin}
            />

            <h1 className="mb-4 text-2xl font-semibold">New discussion</h1>
            <form onSubmit={save} className="max-w-3xl space-y-3 rounded-lg border border-line bg-panel p-4 sm:p-6">
                <Field label="Title" error={form.errors.title}>
                    <Input
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                        placeholder="What should we talk about?"
                    />
                </Field>
                <Field label="Body" error={form.errors.body}>
                    <textarea
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                        rows={10}
                        className="w-full min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none transition-colors focus:border-accent focus:ring-2 focus:ring-accent/20"
                    />
                </Field>
                <div className="flex items-center gap-3">
                    <SubmitButton disabled={form.processing}>Start discussion</SubmitButton>
                    <Link href={`${base}/discussions`} className="text-sm text-muted hover:underline">
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
