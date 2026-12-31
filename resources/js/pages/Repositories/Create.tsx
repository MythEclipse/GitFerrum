import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    Alert,
    Avatar,
    Card,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    Textarea,
    inputClass,
} from '../../components/Form';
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
            <PageHeader
                eyebrow="Create"
                title="New repository"
                description="A repository starts empty. Push an initial commit to fill it."
            />
            <Card>
                <form onSubmit={submit} className="max-w-2xl space-y-5 p-4 sm:p-6">
                    {(errors.name || errors.description || errors.visibility) && (
                        <Alert>Please fix the highlighted fields and try again.</Alert>
                    )}
                    <Field label="Owner">
                        <div className="flex min-h-10 items-center gap-2 text-sm font-medium">
                            <Avatar name={owner.username} size="sm" />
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
                            className={inputClass}
                            value={data.visibility}
                            onChange={(event) => setData('visibility', event.target.value)}
                        >
                            <option value="public">Public — anyone can read it</option>
                            <option value="private">Private — only you and collaborators</option>
                        </select>
                    </Field>
                    <SubmitButton type="submit" disabled={processing} aria-busy={processing}>
                        {processing ? 'Creating…' : 'Create repository'}
                    </SubmitButton>
                </form>
            </Card>
        </AppLayout>
    );
}
