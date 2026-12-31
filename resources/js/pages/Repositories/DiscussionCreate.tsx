import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Card, Field, Input, PageHeader, SubmitButton, Textarea, buttonClass } from '../../components/Form';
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

            <PageHeader eyebrow="Discussions" title="New discussion" />

            <Card className="max-w-3xl p-4 sm:p-6">
                <form onSubmit={save} className="space-y-4">
                    <Field label="Title" error={form.errors.title}>
                        <Input
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                            placeholder="What should we talk about?"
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
                            Start discussion
                        </SubmitButton>
                        <Link href={`${base}/discussions`} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </form>
            </Card>
        </AppLayout>
    );
}
