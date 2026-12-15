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
            <h1 className="mb-6 text-2xl font-semibold">New repository</h1>
            <form onSubmit={submit} className="space-y-5">
                <Field label="Owner">
                    <div className="text-sm text-[#706f6c] dark:text-[#A1A09A]">{owner.username}</div>
                </Field>
                <Field
                    label="Repository name"
                    error={errors.name}
                    hint="Lowercase letters, numbers, dashes, dots and underscores."
                >
                    <Input
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        required
                        autoFocus
                    />
                </Field>
                <Field label="Description" error={errors.description}>
                    <Textarea
                        rows={3}
                        value={data.description}
                        onChange={(event) => setData('description', event.target.value)}
                    />
                </Field>
                <Field label="Visibility" error={errors.visibility}>
                    <select
                        className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                        value={data.visibility}
                        onChange={(event) => setData('visibility', event.target.value)}
                    >
                        <option value="public">Public — anyone can read it</option>
                        <option value="private">Private — only you and collaborators</option>
                    </select>
                </Field>
                <SubmitButton type="submit" disabled={processing}>
                    Create repository
                </SubmitButton>
            </form>
        </AppLayout>
    );
}
