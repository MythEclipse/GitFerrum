import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton, Textarea } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, PullRequestFields, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    pull_request: PullRequestFields;
}

export default function PullRequestEdit({ repository, owner, pull_request: pull }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ title: pull.title, body: pull.body ?? '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/pulls/${pull.number}`);
    }

    return (
        <AppLayout>
            <Head title={`Edit #${pull.number} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" />

            <form onSubmit={submit} className="max-w-3xl space-y-4 rounded-lg border border-line bg-panel p-4 sm:p-6">
                <h1 className="text-2xl font-semibold">Edit pull request #{pull.number}</h1>
                <Field label="Title" error={form.errors.title}>
                    <Input value={form.data.title} onChange={(event) => form.setData('title', event.target.value)} />
                </Field>
                <Field label="Description" error={form.errors.body} hint="Markdown is supported.">
                    <Textarea
                        rows={10}
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                    />
                </Field>
                <div className="flex gap-3">
                    <SubmitButton disabled={form.processing}>Save changes</SubmitButton>
                    <Link
                        href={`${base}/pulls/${pull.number}`}
                        className="px-3 py-2 text-sm text-muted hover:underline"
                    >
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
