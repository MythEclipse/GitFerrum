import { actions } from '../../support/actions';
import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Badge,
    Card,
    EmptyState,
    Field,
    Input,
    PageHeader,
    SubmitButton,
    buttonClass,
} from '../../components/Form';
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
        <div className="flex flex-wrap gap-2 text-sm">
            {events.map((event) => (
                <label
                    key={event}
                    className="inline-flex min-h-10 cursor-pointer items-center gap-2 rounded-md border border-line bg-panel px-3 font-mono text-xs transition-colors hover:border-line-strong has-[:checked]:border-accent/50 has-[:checked]:bg-accent-soft"
                >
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
            return actions.delete(`${base}/settings/webhooks/${webhook.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="px-4 py-4">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="flex min-w-0 flex-wrap items-center gap-2">
                    <span title={webhook.url} className="min-w-0 truncate font-mono text-sm text-ink">
                        {webhook.url}
                    </span>
                    <Badge tone={webhook.active ? 'ok' : 'neutral'}>{webhook.active ? 'active' : 'inactive'}</Badge>
                    {webhook.has_secret && <Badge tone="neutral">secret set</Badge>}
                </div>
                <ActionButton type="button" onClick={remove} className={buttonClass('danger', 'sm')}>
                    Delete
                </ActionButton>
            </div>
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
                    <div className="w-56 max-w-full">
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
                    <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                        Save
                    </SubmitButton>
                </div>
                <Field label="Events" error={form.errors.events}>
                    <EventPicker
                        events={events}
                        picked={form.data.events}
                        onChange={(next) => form.setData('events', next)}
                    />
                </Field>
                <label className="flex min-h-10 w-fit items-center gap-2 text-sm">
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
                <div className="mt-4 border-t border-line pt-3">
                    <h3 className="gf-eyebrow mb-2">Recent deliveries</h3>
                    <ul className="space-y-1.5 text-xs">
                        {webhook.deliveries.map((delivery) => (
                            <li key={delivery.id} className="flex flex-wrap items-center gap-2">
                                <span className="font-mono text-ink">{delivery.event}</span>
                                <Badge
                                    tone={delivery.error || (delivery.response_status ?? 0) >= 300 ? 'danger' : 'ok'}
                                >
                                    {delivery.error ?? delivery.response_status ?? 'pending'}
                                </Badge>
                                <span className="gf-tabular text-muted">
                                    {formatDateTime(delivery.delivered_at ?? delivery.created_at)}
                                </span>
                                {delivery.response_body && (
                                    <span
                                        title={delivery.response_body}
                                        className="max-w-md truncate font-mono text-muted"
                                    >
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

            <PageHeader
                eyebrow="Settings"
                title="Webhooks"
                description={
                    <>
                        GitFerrum POSTs a JSON body when the chosen events happen in this repository, with{' '}
                        <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">X-GitFerrum-Event</code> and{' '}
                        <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">X-GitFerrum-Delivery</code>{' '}
                        headers. When a secret is set, requests carry{' '}
                        <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">
                            X-GitFerrum-Signature-256
                        </code>
                        : the <code className="rounded bg-sunken px-1 font-mono text-xs text-ink">sha256=</code> HMAC of
                        the exact body.
                    </>
                }
            />

            <Card className="mb-6 p-4 sm:p-5">
                <h2 className="gf-section-title">Add webhook</h2>
                <form onSubmit={create} className="mt-4 space-y-4">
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
                        <SubmitButton disabled={form.processing} aria-busy={form.processing}>
                            Add webhook
                        </SubmitButton>
                    </div>
                    <Field label="Events" error={form.errors.events}>
                        <EventPicker
                            events={events}
                            picked={form.data.events}
                            onChange={(next) => form.setData('events', next)}
                        />
                    </Field>
                </form>
            </Card>

            {webhooks.length === 0 ? (
                <EmptyState
                    title="No webhooks yet."
                    description="Add a webhook above to POST repository events to a URL."
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {webhooks.map((webhook) => (
                        <WebhookEditor key={webhook.id} base={base} webhook={webhook} events={events} />
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
