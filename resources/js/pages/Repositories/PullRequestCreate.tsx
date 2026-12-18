import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton, Textarea, inputClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    branches: string[];
    can_admin: boolean;
}

export default function PullRequestCreate({ repository, owner, branches, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const target = branches.includes(repository.default_branch) ? repository.default_branch : (branches[0] ?? '');
    const source = branches.find((branch) => branch !== target) ?? '';
    const form = useForm({ title: '', body: '', source_branch: source, target_branch: target });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/pulls`);
    }

    return (
        <AppLayout>
            <Head title={`New pull request · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" canAdmin={can_admin} />

            {branches.length < 2 ? (
                <Alert tone="info">
                    A pull request compares two branches, and this repository has{' '}
                    {branches.length === 0 ? 'no branches yet' : 'only one branch'}. Push a new branch first.
                </Alert>
            ) : (
                <form
                    onSubmit={submit}
                    className="max-w-3xl space-y-4 rounded-lg border border-line bg-panel p-4 sm:p-6"
                >
                    <h1 className="text-2xl font-semibold">New pull request</h1>
                    <div className="grid gap-3 sm:grid-cols-2">
                        <Field label="Source branch" error={form.errors.source_branch}>
                            <select
                                className={inputClass}
                                value={form.data.source_branch}
                                onChange={(event) => form.setData('source_branch', event.target.value)}
                            >
                                {branches
                                    .filter((branch) => branch !== form.data.target_branch)
                                    .map((branch) => (
                                        <option key={branch} value={branch}>
                                            {branch}
                                        </option>
                                    ))}
                            </select>
                        </Field>
                        <Field label="Target branch" error={form.errors.target_branch}>
                            <select
                                className={inputClass}
                                value={form.data.target_branch}
                                onChange={(event) => form.setData('target_branch', event.target.value)}
                            >
                                {branches
                                    .filter((branch) => branch !== form.data.source_branch)
                                    .map((branch) => (
                                        <option key={branch} value={branch}>
                                            {branch}
                                        </option>
                                    ))}
                            </select>
                        </Field>
                    </div>
                    <Field label="Title" error={form.errors.title}>
                        <Input
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                            placeholder="Add retry logic to the push handler"
                        />
                    </Field>
                    <Field label="Description" error={form.errors.body} hint="Markdown is supported.">
                        <Textarea
                            rows={8}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                        />
                    </Field>
                    <div className="flex gap-3">
                        <SubmitButton disabled={form.processing}>Open pull request</SubmitButton>
                        <Link href={`${base}/pulls`} className="px-3 py-2 text-sm text-muted hover:underline">
                            Cancel
                        </Link>
                    </div>
                </form>
            )}
        </AppLayout>
    );
}
