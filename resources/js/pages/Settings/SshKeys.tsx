import { actions } from '../../support/actions';
import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Card,
    EmptyState,
    Field,
    Input,
    SubmitButton,
    Textarea,
    buttonClass,
} from '../../components/Form';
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
                    <code className="rounded-sm border border-line bg-code-bg px-1 font-mono text-xs text-ink">
                        ~/.ssh/id_ed25519.pub
                    </code>
                    ) and paste it below.
                </p>

                <Card className="p-4 sm:p-5">
                    <h2 className="gf-section-title">Add a key</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">
                        Only the public half of the key ever leaves your machine.
                    </p>
                    <form onSubmit={add} className="space-y-4" aria-busy={form.processing}>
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
                        <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                            Add SSH key
                        </SubmitButton>
                    </form>
                </Card>

                <Card className="overflow-hidden">
                    <div className="border-b border-line px-4 py-3">
                        <h2 className="gf-section-title">Your keys</h2>
                    </div>
                    {keys.length === 0 ? (
                        <EmptyState
                            className="m-4 border-0"
                            title="No SSH keys yet"
                            description="Add a public key above to clone and push over SSH."
                        />
                    ) : (
                        <ul className="divide-y divide-line">
                            {keys.map((key) => (
                                <li
                                    key={key.id}
                                    className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3 text-sm"
                                >
                                    <div className="min-w-0">
                                        <div className="font-medium">{key.title}</div>
                                        <div title={key.fingerprint} className="truncate font-mono text-xs text-muted">
                                            {key.fingerprint}
                                        </div>
                                        <div className="text-xs text-faint gf-tabular">
                                            added {formatDate(key.created_at)}
                                        </div>
                                    </div>
                                    <ActionButton
                                        type="button"
                                        onClick={() =>
                                            actions.delete(`/settings/ssh-keys/${key.id}`, { preserveScroll: true })
                                        }
                                        className={buttonClass(
                                            'ghost',
                                            'sm',
                                            'text-danger hover:bg-danger-soft hover:text-danger',
                                        )}
                                    >
                                        Remove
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
