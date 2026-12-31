import { Head, Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

import {
    Alert,
    Card,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    Textarea,
    buttonClass,
    inputClass,
} from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { IssueTemplate, LabelChip, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    labels: LabelChip[];
    templates: IssueTemplate[];
    can_admin: boolean;
}

export default function IssueCreate({ repository, owner, labels, templates }: Props) {
    const { auth } = useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ title: '', body: '' });
    const [templateId, setTemplateId] = useState('');

    function applyTemplate(id: string) {
        setTemplateId(id);
        const template = templates.find((candidate) => candidate.id === id);
        if (!template) return;
        if (template.title) {
            form.setData('title', template.title);
        }
        form.setData('body', template.body);
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/issues`);
    }

    return (
        <AppLayout>
            <Head title={`New issue · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <PageHeader eyebrow="Issues" title="New issue" />

            {!auth.user ? (
                <Alert tone="info">
                    <Link href="/login" className="underline">
                        Log in
                    </Link>{' '}
                    to open an issue.
                </Alert>
            ) : (
                <Card className="max-w-3xl p-4 sm:p-6">
                    <form onSubmit={submit} className="space-y-4">
                        {templates.length > 0 && (
                            <Field label="Template">
                                <select
                                    value={templateId}
                                    onChange={(event) => applyTemplate(event.target.value)}
                                    className={inputClass}
                                >
                                    <option value="">Blank issue</option>
                                    {templates.map((template) => (
                                        <option key={template.id} value={template.id}>
                                            {template.name}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        )}
                        <Field label="Title" error={form.errors.title}>
                            <Input
                                value={form.data.title}
                                onChange={(event) => form.setData('title', event.target.value)}
                                placeholder="Something is broken"
                                autoFocus
                            />
                        </Field>
                        <Field
                            label="Description"
                            error={form.errors.body}
                            hint={
                                labels.length > 0
                                    ? `Markdown is supported. Labels: ${labels.map((label) => label.name).join(', ')}`
                                    : 'Markdown is supported.'
                            }
                        >
                            <Textarea
                                rows={10}
                                value={form.data.body}
                                onChange={(event) => form.setData('body', event.target.value)}
                            />
                        </Field>
                        <div className="flex flex-wrap items-center gap-2">
                            <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                                Open issue
                            </SubmitButton>
                            <Link href={`${base}/issues`} className={buttonClass('ghost')}>
                                Cancel
                            </Link>
                        </div>
                    </form>
                </Card>
            )}
        </AppLayout>
    );
}
