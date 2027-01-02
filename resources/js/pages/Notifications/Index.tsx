import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import { ActionButton, EmptyState, PageHeader, SecondaryButton, buttonClass } from '../../components/Form';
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
        return actions.patch(`/notifications/${id}`, {}, { preserveScroll: true });
    }

    function markAll() {
        return actions.post('/notifications/read-all', {}, { preserveScroll: true });
    }

    return (
        <AppLayout>
            <Head title="Notifications" />
            <PageHeader
                eyebrow="Inbox"
                title="Notifications"
                actions={
                    unread_count > 0 ? (
                        <div className="flex flex-wrap items-center gap-3">
                            <span className="text-sm text-muted">
                                <span className="font-medium text-ink tabular-nums">{unread_count}</span> unread
                            </span>
                            <SecondaryButton disabled={false} onClick={markAll}>
                                Mark all as read
                            </SecondaryButton>
                        </div>
                    ) : undefined
                }
            />

            {notifications.length === 0 ? (
                <EmptyState
                    title="Nothing has happened yet."
                    description="Activity on your issues, pull requests and releases shows up here."
                    icon={
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" className="size-7">
                            <path
                                d="M6 15V10a6 6 0 0 1 12 0v5l1.5 2.5h-15L6 15Z"
                                strokeLinejoin="round"
                                strokeLinecap="round"
                            />
                            <path d="M10 20a2 2 0 0 0 4 0" strokeLinecap="round" />
                        </svg>
                    }
                />
            ) : (
                <ul className="space-y-2">
                    {notifications.map((notification) => {
                        const unread = notification.unread;
                        return (
                            <li key={notification.id}>
                                <div
                                    className={`gf-card flex flex-wrap items-start gap-3 px-4 py-3.5 text-sm sm:flex-nowrap ${
                                        unread ? 'border-accent/30' : ''
                                    }`}
                                >
                                    <span
                                        aria-hidden="true"
                                        className={`mt-1.5 size-2.5 shrink-0 rounded-full ${
                                            unread ? 'bg-accent' : 'border border-line-strong'
                                        }`}
                                    />
                                    <span className={`min-w-0 flex-1 ${unread ? 'text-ink' : 'text-muted'}`}>
                                        {unread && <span className="sr-only">Unread: </span>}
                                        <Link
                                            href={`/users/${notification.actor.username}`}
                                            className="font-medium text-ink hover:text-accent hover:underline"
                                        >
                                            {notification.actor.username}
                                        </Link>{' '}
                                        {phrases[notification.kind]}{' '}
                                        <Link
                                            href={notification.url}
                                            className={`text-ink hover:text-accent hover:underline ${
                                                unread ? 'font-semibold' : 'font-medium'
                                            }`}
                                        >
                                            {notification.subject}
                                        </Link>
                                        <time
                                            dateTime={notification.created_at}
                                            className="mt-1 block text-xs text-faint"
                                        >
                                            {formatDateTime(notification.created_at)}
                                        </time>
                                    </span>
                                    <span className="flex shrink-0 items-center gap-1">
                                        <Link href={notification.url} className={buttonClass('ghost', 'sm')}>
                                            View
                                        </Link>
                                        {notification.unread && (
                                            <ActionButton
                                                type="button"
                                                onClick={() => markRead(notification.id)}
                                                className={buttonClass('ghost', 'sm')}
                                            >
                                                Mark read
                                            </ActionButton>
                                        )}
                                    </span>
                                </div>
                            </li>
                        );
                    })}
                </ul>
            )}
        </AppLayout>
    );
}
