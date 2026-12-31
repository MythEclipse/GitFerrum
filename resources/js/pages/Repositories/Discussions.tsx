import { Head, Link } from '@inertiajs/react';

import { Avatar, EmptyState, PageHeader, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { DiscussionRow, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    discussions: DiscussionRow[];
    can_write: boolean;
    signed_in: boolean;
    can_admin: boolean;
}

function ReplyIcon() {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            className="size-3.5"
        >
            <path
                d="M4 5.5A1.5 1.5 0 0 1 5.5 4h9A1.5 1.5 0 0 1 16 5.5v5A1.5 1.5 0 0 1 14.5 12H9l-3 2.5V12h-.5A1.5 1.5 0 0 1 4 10.5v-5Z"
                strokeLinejoin="round"
            />
        </svg>
    );
}

export default function Discussions({ repository, owner, discussions, signed_in }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Discussions · ${owner.username}/${repository.name}`} />
            <RepoHeader
                owner={owner.username}
                repository={repository}
                active="discussions"
                canAdmin={auth.user?.is_admin}
            />

            <PageHeader
                eyebrow="Discussions"
                title="Discussions"
                description={
                    <span className="gf-tabular">
                        {discussions.length} {discussions.length === 1 ? 'discussion' : 'discussions'}
                    </span>
                }
                actions={
                    signed_in ? (
                        <Link href={`${base}/discussions/new`} className={buttonClass('primary')}>
                            New discussion
                        </Link>
                    ) : undefined
                }
            />

            {discussions.length === 0 ? (
                <EmptyState
                    title="No discussions yet."
                    description="Start a conversation with the repository's community."
                    action={
                        signed_in ? (
                            <Link href={`${base}/discussions/new`} className={buttonClass('primary', 'sm')}>
                                New discussion
                            </Link>
                        ) : undefined
                    }
                />
            ) : (
                <ul className="gf-card divide-y divide-line overflow-hidden">
                    {discussions.map((discussion) => (
                        <li
                            key={discussion.number}
                            className="flex gap-3 px-4 py-3.5 transition-colors hover:bg-panel-hover"
                        >
                            <Avatar
                                name={discussion.author.name || discussion.author.username}
                                src={discussion.author.avatar_url}
                                size="sm"
                                className="mt-0.5"
                            />
                            <div className="min-w-0 flex-1">
                                <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                                    <Link
                                        href={`${base}/discussions/${discussion.number}`}
                                        className="font-medium text-ink hover:text-accent hover:underline"
                                    >
                                        {discussion.title}
                                    </Link>
                                    <span className="inline-flex shrink-0 items-center gap-1 text-xs text-muted">
                                        <ReplyIcon />
                                        <span className="gf-tabular">{discussion.reply_count}</span>
                                        <span className="sr-only">
                                            {discussion.reply_count === 1 ? 'reply' : 'replies'}
                                        </span>
                                    </span>
                                </div>
                                <p className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted">
                                    <span className="gf-tabular">#{discussion.number}</span>
                                    <span>by {discussion.author.username}</span>
                                    <span aria-hidden="true">·</span>
                                    <span className="gf-tabular">{discussion.updated_at.slice(0, 10)}</span>
                                </p>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
