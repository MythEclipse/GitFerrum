import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WebhookRow, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    webhooks: WebhookRow[];
    events: string[];
    can_admin: boolean;
}

function EventPicker({
    events,
    picked,
    onChange,
}: {
    events: string[];
    picked: string[];
    onChange: (next: string[]) => void;
}) {
    return (
        <div className="flex flex-wrap gap-x-4 gap-y-1 text-sm">
            {events.map((event) => (
                <label key={event} className="flex items-center gap-1.5 font-mono text-xs">
                    <input
                        type="checkbox"
                        className="size-4 accent-accent"
                        checked={picked.includes(event)}
                        onChange={(changed) =>
                            onChange(
                                changed.target.checked ? [...picked, event] : picked.filter((name) => name !== event),
                            )
                        }
                    />
                    {event}
                </label>
            ))}
        </div>
    );
}

function WebhookEditor({ base, webhook, events }: { base: string; webhook: WebhookRow; events: string[] }) {
    const form = useForm({
        url: webhook.url,
        secret: '',
        events: webhook.events,
        active: webhook.active,
    });

    function save(event: FormEvent) {
        event.preventDefault();
        form.patch(`${base}/settings/webhooks/${webhook.id}`, { preserveScroll: true });
    }

    function remove() {
        if (confirm(`Remove the webhook to ${webhook.url}?`)) {
            router.delete(`${base}/settings/webhooks/${webhook.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-4">
            <form onSubmit={save} className="space-y-3">
                <div className="flex flex-wrap items-end gap-3">
                    <div className="min-w-64 flex-1">
                        <Field label="Payload URL" error={form.errors.url}>
                            <Input
                                value={form.data.url}
                                onChange={(event) => form.setData('url', event.target.value)}
                            />
                        </Field>
                    </div>
                    <div className="w-56">
                        <Field
                            label="Secret"
                            error={form.errors.secret}
                            hint={webhook.has_secret ? 'Leave blank to remove the secret.' : 'Optional signing secret.'}
                        >
                            <Input
                                value={form.data.secret}
                                onChange={(event) => form.setData('secret', event.target.value)}
                            />
                        </Field>
                    </div>
                    <div className="flex gap-2 pb-1">
                        <SubmitButton disabled={form.processing}>Save</SubmitButton>
                        <button type="button" onClick={remove} className="text-xs text-muted hover:text-danger">
                            Delete
                        </button>
                    </div>
                </div>
                <Field label="Events" error={form.errors.events}>
                    <EventPicker
                        events={events}
                        picked={form.data.events}
                        onChange={(next) => form.setData('events', next)}
                    />
                </Field>
                <label className="flex items-center gap-1.5 text-sm">
                    <input
                        type="checkbox"
                        className="size-4 accent-accent"
                        checked={form.data.active}
                        onChange={(event) => form.setData('active', event.target.checked)}
                    />
                    Active
                </label>
            </form>

            {webhook.deliveries.length > 0 && (
                <div className="mt-3">
                    <h3 className="mb-1 text-xs font-medium text-muted">Recent deliveries</h3>
                    <ul className="space-y-1 text-xs">
                        {webhook.deliveries.map((delivery) => (
                            <li key={delivery.id} className="flex flex-wrap items-center gap-2">
                                <span className="font-mono">{delivery.event}</span>
                                <span
                                    className={
                                        delivery.error || (delivery.response_status ?? 0) >= 300
                                            ? 'text-danger'
                                            : 'text-ok'
                                    }
                                >
                                    {delivery.error ?? delivery.response_status ?? 'pending'}
                                </span>
                                <span className="text-muted">
                                    {formatDateTime(delivery.delivered_at ?? delivery.created_at)}
                                </span>
                                {delivery.response_body && (
                                    <span className="max-w-md truncate font-mono text-muted">
                                        {delivery.response_body}
                                    </span>
                                )}
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </li>
    );
}

export default function Webhooks({ repository, owner, webhooks, events }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const form = useForm({ url: '', secret: '', events: ['push'] as string[] });

    function create(event: FormEvent) {
        event.preventDefault();
        form.post(`${base}/settings/webhooks`, {
            preserveScroll: true,
            onSuccess: () => form.reset('url', 'secret'),
        });
    }

    return (
        <AppLayout wide>
            <Head title={`Webhooks · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="settings" canAdmin />

            <h1 className="mb-1 text-2xl font-semibold">Webhooks</h1>
            <p className="mb-5 max-w-2xl text-sm text-pretty text-muted">
                GitFerrum POSTs a JSON body when the chosen events happen in this repository, with{' '}
                <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">X-GitFerrum-Event</code> and{' '}
                <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">X-GitFerrum-Delivery</code> headers.
                When a secret is set, requests carry{' '}
                <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">X-GitFerrum-Signature-256</code>:
                the <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">sha256=</code> HMAC of the exact
                body.
            </p>

            <form onSubmit={create} className="mb-6 space-y-4 rounded-lg border border-line bg-panel p-4 sm:p-5">
                <div className="flex flex-wrap items-end gap-3">
                    <div className="min-w-56 flex-1">
                        <Field label="Payload URL" error={form.errors.url}>
                            <Input
                                value={form.data.url}
                                onChange={(event) => form.setData('url', event.target.value)}
                                placeholder="https://example.com/hook"
                            />
                        </Field>
                    </div>
                    <div className="min-w-40 flex-1 sm:max-w-56">
                        <Field label="Secret" error={form.errors.secret}>
                            <Input
                                value={form.data.secret}
                                onChange={(event) => form.setData('secret', event.target.value)}
                                placeholder="Optional signing secret"
                            />
                        </Field>
                    </div>
                    <SubmitButton disabled={form.processing}>Add webhook</SubmitButton>
                </div>
                <Field label="Events" error={form.errors.events}>
                    <EventPicker
                        events={events}
                        picked={form.data.events}
                        onChange={(next) => form.setData('events', next)}
                    />
                </Field>
            </form>

            {webhooks.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No webhooks yet.
                </p>
            ) : (
                <ul className="divide-y divide-line rounded-lg border border-line bg-panel">
                    {webhooks.map((webhook) => (
                        <WebhookEditor key={webhook.id} base={base} webhook={webhook} events={events} />
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
