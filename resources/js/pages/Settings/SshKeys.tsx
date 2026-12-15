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
        <SettingsLayout title="Settings">
            <Head title="SSH keys" />
            <p className="mb-4 max-w-2xl text-sm text-[#706f6c] dark:text-[#A1A09A]">
                SSH keys are stored with their fingerprint. Copy your public key (for example{' '}
                <code className="rounded bg-[#f1f1ef] px-1 dark:bg-[#1f1f1e]">~/.ssh/id_ed25519.pub</code>) and paste it
                below.
            </p>

            <form onSubmit={add} className="mb-6 max-w-lg space-y-4">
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
                        required
                    />
                </Field>
                <SubmitButton type="submit" disabled={form.processing}>
                    Add SSH key
                </SubmitButton>
            </form>

            <div className="overflow-hidden rounded-lg border border-[#e3e3e0] dark:border-[#3E3E3A]">
                {keys.length === 0 ? (
                    <p className="px-4 py-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">No SSH keys yet.</p>
                ) : (
                    <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                        {keys.map((key) => (
                            <li key={key.id} className="flex items-center justify-between gap-4 px-4 py-3 text-sm">
                                <div className="min-w-0">
                                    <div className="font-medium">{key.title}</div>
                                    <div className="truncate font-mono text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {key.fingerprint}
                                    </div>
                                    <div className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        added {formatDate(key.created_at)}
                                    </div>
                                </div>
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.delete(`/settings/ssh-keys/${key.id}`, { preserveScroll: true })
                                    }
                                    className="shrink-0 text-xs text-red-600 hover:underline dark:text-red-400"
                                >
                                    Remove
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </SettingsLayout>
    );
}
