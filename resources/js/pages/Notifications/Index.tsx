import { Head, Link, router } from '@inertiajs/react';

import { SecondaryButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { NotificationRow, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    notifications: NotificationRow[];
    unread_count: number;
}

const phrases: Record<NotificationRow['kind'], string> = {
    issue_opened: 'opened issue',
    issue_commented: 'commented on issue',
    issue_closed: 'closed issue',
    pull_request_opened: 'opened pull request',
    pull_request_commented: 'commented on pull request',
    pull_request_reviewed: 'reviewed pull request',
    pull_request_merged: 'merged pull request',
    pull_request_closed: 'closed pull request',
    mention: 'mentioned you on',
    review_requested: 'requested your review on',
    release_published: 'published release',
};

export default function NotificationsIndex({ notifications, unread_count }: Props) {
    useShared<Props>();

    function markRead(id: number) {
        router.patch(`/notifications/${id}`, {}, { preserveScroll: true });
    }

    function markAll() {
        router.post('/notifications/read-all', {}, { preserveScroll: true });
    }

    return (
        <AppLayout>
            <Head title="Notifications" />
            <div className="mb-6 flex flex-wrap items-center justify-between gap-3">
                <div>
                    <p className="text-xs font-medium tracking-wide text-faint uppercase">Inbox</p>
                    <h1 className="mt-1 text-2xl font-semibold">Notifications</h1>
                </div>
                {unread_count > 0 && (
                    <div className="flex items-center gap-3">
                        <span className="text-sm text-muted">
                            <span className="font-medium text-ink tabular-nums">{unread_count}</span> unread
                        </span>
                        <SecondaryButton disabled={false} onClick={markAll}>
                            Mark all as read
                        </SecondaryButton>
                    </div>
                )}
            </div>

            {notifications.length === 0 ? (
                <div className="rounded-lg border border-dashed border-line px-4 py-10 text-center">
                    <p className="text-sm font-medium">Nothing has happened yet.</p>
                    <p className="mt-1 text-sm text-muted">
                        Activity on your issues, pull requests and releases shows up here.
                    </p>
                </div>
            ) : (
                <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel">
                    {notifications.map((notification) => (
                        <li
                            key={notification.id}
                            className={`flex flex-wrap items-center gap-3 px-4 py-3 text-sm ${
                                notification.unread ? '' : 'text-muted'
                            }`}
                        >
                            <span
                                title={notification.unread ? 'unread' : 'read'}
                                aria-label={notification.unread ? 'unread' : 'read'}
                                className={`size-2.5 shrink-0 rounded-full ${
                                    notification.unread ? 'bg-accent' : 'bg-transparent'
                                }`}
                            />
                            <span className="min-w-0 flex-1">
                                <Link
                                    href={`/users/${notification.actor.username}`}
                                    className="font-medium hover:underline"
                                >
                                    {notification.actor.username}
                                </Link>{' '}
                                {phrases[notification.kind]}{' '}
                                <Link href={notification.url} className="font-medium hover:underline">
                                    {notification.subject}
                                </Link>
                                <span className="block text-xs text-faint">
                                    {formatDateTime(notification.created_at)}
                                </span>
                            </span>
                            <span className="flex shrink-0 items-center gap-3">
                                <Link
                                    href={notification.url}
                                    className="text-xs text-muted hover:text-ink hover:underline"
                                >
                                    View
                                </Link>
                                {notification.unread && (
                                    <button
                                        type="button"
                                        onClick={() => markRead(notification.id)}
                                        className="text-xs text-muted hover:text-ink"
                                    >
                                        Mark read
                                    </button>
                                )}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
