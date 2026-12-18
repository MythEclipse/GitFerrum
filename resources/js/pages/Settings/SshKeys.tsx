import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton, Textarea } from '../../components/Form';
import SettingsLayout from '../../layouts/SettingsLayout';
import { SharedProps, SshKey, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    keys: SshKey[];
}

export default function SettingsSshKeys({ keys }: Props) {
    useShared<Props>();
    const form = useForm({ title: '', public_key: '' });

    function add(event: FormEvent) {
        event.preventDefault();
        form.post('/settings/ssh-keys', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    }

    return (
        <SettingsLayout title="SSH keys">
            <Head title="SSH keys" />
            <div className="max-w-2xl space-y-6">
                <p className="text-sm text-pretty text-muted">
                    SSH keys are stored with their fingerprint. Copy your public key (for example{' '}
                    <code className="rounded bg-sunken px-1 font-mono text-xs">~/.ssh/id_ed25519.pub</code>) and paste
                    it below.
                </p>

                <section className="rounded-lg border border-line bg-panel p-4 sm:p-5">
                    <h2 className="mb-3 text-sm font-semibold">Add a key</h2>
                    <form onSubmit={add} className="space-y-4">
                        <Field label="Title" error={form.errors.title}>
                            <Input
                                value={form.data.title}
                                onChange={(event) => form.setData('title', event.target.value)}
                                placeholder="work laptop"
                                required
                            />
                        </Field>
                        <Field label="Public key" error={form.errors.public_key}>
                            <Textarea
                                rows={3}
                                value={form.data.public_key}
                                onChange={(event) => form.setData('public_key', event.target.value)}
                                placeholder="ssh-ed25519 AAAA… you@example.com"
                                className="font-mono text-xs"
                                required
                            />
                        </Field>
                        <SubmitButton type="submit" disabled={form.processing}>
                            Add SSH key
                        </SubmitButton>
                    </form>
                </section>

                <div className="overflow-hidden rounded-lg border border-line bg-panel">
                    {keys.length === 0 ? (
                        <p className="px-4 py-8 text-center text-sm text-muted">No SSH keys yet.</p>
                    ) : (
                        <ul className="divide-y divide-line">
                            {keys.map((key) => (
                                <li
                                    key={key.id}
                                    className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                                >
                                    <div className="min-w-0">
                                        <div className="font-medium">{key.title}</div>
                                        <div className="truncate font-mono text-xs text-muted">{key.fingerprint}</div>
                                        <div className="text-xs text-faint">added {formatDate(key.created_at)}</div>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.delete(`/settings/ssh-keys/${key.id}`, { preserveScroll: true })
                                        }
                                        className="inline-flex min-h-9 shrink-0 items-center rounded-md px-2 text-xs font-medium text-danger hover:bg-danger-soft"
                                    >
                                        Remove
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
