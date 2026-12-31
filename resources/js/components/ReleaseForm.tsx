import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton, Textarea, buttonClass, inputClass } from './Form';

interface Props {
    action: string;
    method: 'post' | 'patch';
    submitLabel: string;
    cancelHref: string;
    tags: string[];
    initial?: {
        tag_name: string;
        name: string;
        body: string | null;
        prerelease: boolean;
        draft: boolean;
    };
}

/** The shared create/edit form for a release: tag, title, notes, prerelease and draft flags. */
export default function ReleaseForm({ action, method, submitLabel, cancelHref, tags, initial }: Props) {
    const form = useForm({
        tag_name: initial?.tag_name ?? tags[0] ?? '',
        name: initial?.name ?? '',
        body: initial?.body ?? '',
        prerelease: initial?.prerelease ?? false,
        draft: initial?.draft ?? false,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        if (method === 'patch') {
            form.patch(action);
        } else {
            form.post(action);
        }
    }

    return (
        <form onSubmit={submit} className="gf-card max-w-3xl space-y-5 p-5 sm:p-6">
            {tags.length === 0 ? (
                <Alert tone="info">
                    This repository has no tags yet. Push a tag first, then create its release here.
                </Alert>
            ) : (
                <>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label="Tag" error={form.errors.tag_name}>
                            <select
                                className={inputClass}
                                value={form.data.tag_name}
                                onChange={(event) => form.setData('tag_name', event.target.value)}
                            >
                                {[...new Set([form.data.tag_name, ...tags])]
                                    .filter((tag) => tag !== '')
                                    .map((tag) => (
                                        <option key={tag} value={tag}>
                                            {tag}
                                        </option>
                                    ))}
                            </select>
                        </Field>
                        <Field label="Title" error={form.errors.name}>
                            <Input
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                placeholder="v1.0.0"
                            />
                        </Field>
                    </div>
                    <Field label="Release notes" error={form.errors.body} hint="Markdown is supported.">
                        <Textarea
                            rows={10}
                            value={form.data.body}
                            onChange={(event) => form.setData('body', event.target.value)}
                        />
                    </Field>
                    <div className="flex flex-wrap gap-x-5 gap-y-1 rounded-md border border-line bg-ground/50 px-3.5 py-1.5 text-sm">
                        <label className="flex min-h-10 cursor-pointer items-center gap-2 text-ink">
                            <input
                                type="checkbox"
                                className="size-4 accent-accent"
                                checked={form.data.prerelease}
                                onChange={(event) => form.setData('prerelease', event.target.checked)}
                            />
                            Mark as a pre-release
                        </label>
                        <label className="flex min-h-10 cursor-pointer items-center gap-2 text-ink">
                            <input
                                type="checkbox"
                                className="size-4 accent-accent"
                                checked={form.data.draft}
                                onChange={(event) => form.setData('draft', event.target.checked)}
                            />
                            Save as draft
                        </label>
                    </div>
                    <div className="flex flex-wrap items-center gap-2 border-t border-line pt-4">
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            {submitLabel}
                        </SubmitButton>
                        <Link href={cancelHref} className={buttonClass('ghost')}>
                            Cancel
                        </Link>
                    </div>
                </>
            )}
        </form>
    );
}
