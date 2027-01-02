import { actions } from '../../support/actions';
import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { ActionButton, Card, EmptyState, Field, Input, SubmitButton, buttonClass } from '../../components/Form';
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

                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">Create a token</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">Give it a name that reminds you where it is used.</p>
                    <form
                        onSubmit={create}
                        className="flex flex-col gap-3 sm:flex-row sm:items-end"
                        aria-busy={form.processing}
                    >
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
                        <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                            Create token
                        </SubmitButton>
                    </form>
                </Card>

                <Card className="overflow-hidden">
                    <div className="border-b border-line px-4 py-3">
                        <h2 className="gf-section-title">Your tokens</h2>
                    </div>
                    {tokens.length === 0 ? (
                        <EmptyState
                            className="m-4 border-0"
                            title="No tokens yet"
                            description="Create a personal access token above to use Git over HTTP or the API."
                        />
                    ) : (
                        <ul className="divide-y divide-line">
                            {tokens.map((token) => (
                                <li
                                    key={token.id}
                                    className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                                >
                                    <div className="min-w-0">
                                        <div className="font-medium">{token.name}</div>
                                        <div className="mt-0.5 flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-xs text-muted gf-tabular">
                                            <code className="rounded-sm border border-line bg-code-bg px-1.5 py-0.5 font-mono text-xs text-ink">
                                                {token.token_prefix}…
                                            </code>
                                            <span>created {formatDate(token.created_at)}</span>
                                            {token.last_used_at ? (
                                                <span>· last used {formatDate(token.last_used_at)}</span>
                                            ) : (
                                                <span>· never used</span>
                                            )}
                                        </div>
                                    </div>
                                    <ActionButton
                                        type="button"
                                        onClick={() =>
                                            actions.delete(`/settings/tokens/${token.id}`, { preserveScroll: true })
                                        }
                                        className={buttonClass(
                                            'ghost',
                                            'sm',
                                            'text-danger hover:bg-danger-soft hover:text-danger',
                                        )}
                                    >
                                        Revoke
                                    </ActionButton>
                                </li>
                            ))}
                        </ul>
                    )}
                </Card>
            </div>
        </SettingsLayout>
    );
}
