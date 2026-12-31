import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Field, Input, PageHeader, SubmitButton, Textarea, buttonClass } from '../../components/Form';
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
        <AppLayout>
            <Head title={`Edit discussion #${discussion.number} · ${owner.username}/${repository.name}`} />
            <RepoHeader
                owner={owner.username}
                repository={repository}
                active="discussions"
                canAdmin={auth.user?.is_admin}
            />

            <PageHeader
                eyebrow="Discussions"
                title={
                    <span className="inline-flex flex-wrap items-baseline gap-2">
                        <span>Edit discussion</span>
                        <span className="font-mono text-lg font-normal text-muted">#{discussion.number}</span>
                    </span>
                }
            />

            <Card className="max-w-3xl p-4 sm:p-6">
                <form onSubmit={save} className="space-y-4">
                    <Field label="Title" error={form.errors.title}>
                        <Input
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                    </Field>
                    <Field label="Body" error={form.errors.body}>
                        <Textarea
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                            rows={10}
                        />
                    </Field>
                    <div className="flex flex-wrap items-center gap-2">
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Save changes
                        </SubmitButton>
                        <Link href={`${base}/discussions/${discussion.number}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
