import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import SettingsLayout from '../../layouts/SettingsLayout';
import { SharedProps, Token, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    tokens: Token[];
}

export default function SettingsTokens({ tokens }: Props) {
    useShared<Props>();
    const form = useForm({ name: '' });

    function create(event: FormEvent) {
        event.preventDefault();
        form.post('/settings/tokens', {
            preserveScroll: true,
            onSuccess: () => form.reset('name'),
        });
    }

    return (
        <SettingsLayout title="Access tokens">
            <Head title="Access tokens" />
            <div className="max-w-2xl space-y-6">
                <p className="text-sm text-pretty text-muted">
                    Personal access tokens work as the password for Git over HTTP and as Bearer tokens for the API. The
                    token is shown once, right after it is created.
                </p>

                <section className="rounded-lg border border-line bg-panel p-4 sm:p-5">
                    <h2 className="mb-3 text-sm font-semibold">Create a token</h2>
                    <form onSubmit={create} className="flex flex-col gap-3 sm:flex-row sm:items-end">
                        <div className="flex-1">
                            <Field label="Token name" error={form.errors.name}>
                                <Input
                                    value={form.data.name}
                                    onChange={(event) => form.setData('name', event.target.value)}
                                    placeholder="laptop"
                                    required
                                />
                            </Field>
                        </div>
                        <SubmitButton type="submit" disabled={form.processing}>
                            Create token
                        </SubmitButton>
                    </form>
                </section>

                <div className="overflow-hidden rounded-lg border border-line bg-panel">
                    {tokens.length === 0 ? (
                        <p className="px-4 py-8 text-center text-sm text-muted">No tokens yet.</p>
                    ) : (
                        <ul className="divide-y divide-line">
                            {tokens.map((token) => (
                                <li
                                    key={token.id}
                                    className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                                >
                                    <div className="min-w-0">
                                        <div className="font-medium">{token.name}</div>
                                        <div className="mt-0.5 text-xs text-muted">
                                            <span className="font-mono">{token.token_prefix}…</span> · created{' '}
                                            {formatDate(token.created_at)}
                                            {token.last_used_at
                                                ? ` · last used ${formatDate(token.last_used_at)}`
                                                : ' · never used'}
                                        </div>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.delete(`/settings/tokens/${token.id}`, { preserveScroll: true })
                                        }
                                        className="inline-flex min-h-9 shrink-0 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft"
                                    >
                                        Revoke
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            </div>
        </SettingsLayout>
    );
}
