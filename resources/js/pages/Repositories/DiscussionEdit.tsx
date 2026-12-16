import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { DiscussionEditView, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    discussion: DiscussionEditView;
    can_admin: boolean;
}

export default function DiscussionEdit({ repository, owner, discussion }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({
        title: discussion.title,
        body: discussion.body ?? '',
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/discussions/${discussion.number}`, { preserveScroll: true });
    }

    return (
        <AppLayout wide>
            <Head title={`Edit discussion #${discussion.number} · ${owner.username}/${repository.name}`} />
            <RepoHeader
                owner={owner.username}
                repository={repository}
                active="discussions"
                canAdmin={auth.user?.is_admin}
            />

            <h1 className="mb-4 text-lg font-medium">Edit discussion #{discussion.number}</h1>
            <form onSubmit={save} className="max-w-3xl space-y-3">
                <Field label="Title" error={form.errors.title}>
                    <Input value={form.data.title} onChange={(event) => form.setData('title', event.target.value)} />
                </Field>
                <Field label="Body" error={form.errors.body}>
                    <textarea
                        value={form.data.body}
                        onChange={(event) => form.setData('body', event.target.value)}
                        rows={10}
                        className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    />
                </Field>
                <div className="flex items-center gap-3">
                    <SubmitButton disabled={form.processing}>Save changes</SubmitButton>
                    <Link
                        href={`${base}/discussions/${discussion.number}`}
                        className="text-sm text-[#706f6c] hover:underline dark:text-[#A1A09A]"
                    >
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
