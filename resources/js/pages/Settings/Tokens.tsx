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
        <SettingsLayout title="Settings">
            <Head title="Access tokens" />
            <p className="mb-4 max-w-2xl text-sm text-[#706f6c] dark:text-[#A1A09A]">
                Personal access tokens work as the password for Git over HTTP and as Bearer tokens for the API. The
                token is shown once, right after it is created.
            </p>

            <form onSubmit={create} className="mb-6 flex max-w-lg items-end gap-3">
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

            <div className="overflow-hidden rounded-lg border border-[#e3e3e0] dark:border-[#3E3E3A]">
                {tokens.length === 0 ? (
                    <p className="px-4 py-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">No tokens yet.</p>
                ) : (
                    <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                        {tokens.map((token) => (
                            <li key={token.id} className="flex items-center justify-between gap-4 px-4 py-3 text-sm">
                                <div>
                                    <div className="font-medium">{token.name}</div>
                                    <div className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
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
                                    className="shrink-0 text-xs text-red-600 hover:underline dark:text-red-400"
                                >
                                    Revoke
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </SettingsLayout>
    );
}
