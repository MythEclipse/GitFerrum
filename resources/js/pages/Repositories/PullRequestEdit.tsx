import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Field, Input, PageHeader, SubmitButton, Textarea, buttonClass } from '../../components/Form';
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

            <PageHeader
                eyebrow="Pull requests"
                title={
                    <span className="inline-flex flex-wrap items-baseline gap-2">
                        <span>Edit pull request</span>
                        <span className="font-mono text-lg font-normal text-muted">#{pull.number}</span>
                    </span>
                }
            />

            <Card className="max-w-3xl p-4 sm:p-6">
                <form onSubmit={submit} className="space-y-4">
                    <Field label="Title" error={form.errors.title}>
                        <Input
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                        />
                    </Field>
                    <Field label="Description" error={form.errors.body} hint="Markdown is supported.">
                        <Textarea
                            rows={10}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                        />
                    </Field>
                    <div className="flex flex-wrap items-center gap-2">
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Save changes
                        </SubmitButton>
                        <Link href={`${base}/pulls/${pull.number}`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
