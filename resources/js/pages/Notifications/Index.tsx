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
            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Notifications</h1>
                {unread_count > 0 && (
                    <SecondaryButton disabled={false} onClick={markAll}>
                        Mark all as read
                    </SecondaryButton>
                )}
            </div>

            {notifications.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">Nothing has happened yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {notifications.map((notification) => (
                        <li
                            key={notification.id}
                            className={`flex flex-wrap items-center gap-3 px-4 py-3 text-sm ${
                                notification.unread ? '' : 'text-[#706f6c] dark:text-[#A1A09A]'
                            }`}
                        >
                            <span
                                title={notification.unread ? 'unread' : 'read'}
                                className={`h-2.5 w-2.5 shrink-0 rounded-full ${
                                    notification.unread ? 'bg-emerald-500' : 'bg-transparent'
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
                                <span className="block text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {formatDateTime(notification.created_at)}
                                </span>
                            </span>
                            <span className="flex shrink-0 items-center gap-3">
                                <Link href={notification.url} className="text-xs underline">
                                    View
                                </Link>
                                {notification.unread && (
                                    <button
                                        type="button"
                                        onClick={() => markRead(notification.id)}
                                        className="text-xs text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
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
