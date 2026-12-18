import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton, Textarea } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { Profile, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    owner: Profile;
}

export default function RepositoryCreate({ owner }: Props) {
    useShared<Props>();
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        description: '',
        visibility: 'public',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/repositories');
    }

    return (
        <AppLayout>
            <Head title="New repository" />
            <div className="mb-6">
                <p className="text-xs font-medium tracking-wide text-faint uppercase">Create</p>
                <h1 className="mt-1 text-2xl font-semibold">New repository</h1>
                <p className="mt-1.5 text-sm text-muted">
                    A repository starts empty. Push an initial commit to fill it.
                </p>
            </div>
            <form onSubmit={submit} className="max-w-2xl space-y-5 rounded-lg border border-line bg-panel p-4 sm:p-6">
                <Field label="Owner">
                    <div className="flex min-h-10 items-center gap-2 text-sm font-medium">
                        <span className="grid size-6 place-items-center rounded-full bg-sunken text-xs font-semibold uppercase">
                            {owner.username.slice(0, 1)}
                        </span>
                        {owner.username}
                    </div>
                </Field>
                <Field
                    label="Repository name"
                    error={errors.name}
                    hint="Lowercase letters, numbers, dashes, dots and underscores."
                >
                    <Input
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        placeholder="my-project"
                        required
                        autoFocus
                    />
                </Field>
                <Field label="Description" error={errors.description}>
                    <Textarea
                        rows={3}
                        value={data.description}
                        onChange={(event) => setData('description', event.target.value)}
                        placeholder="What is this repository for?"
                    />
                </Field>
                <Field label="Visibility" error={errors.visibility}>
                    <select
                        className="w-full min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none focus:border-accent"
                        value={data.visibility}
                        onChange={(event) => setData('visibility', event.target.value)}
                    >
                        <option value="public">Public — anyone can read it</option>
                        <option value="private">Private — only you and collaborators</option>
                    </select>
                </Field>
                <SubmitButton type="submit" disabled={processing}>
                    {processing ? 'Creating…' : 'Create repository'}
                </SubmitButton>
            </form>
        </AppLayout>
    );
}
