import { Head, Link } from '@inertiajs/react';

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

            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Discussions</h1>
                {signed_in && (
                    <Link
                        href={`${base}/discussions/new`}
                        className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                    >
                        New discussion
                    </Link>
                )}
            </div>

            {discussions.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No discussions yet.
                </p>
            ) : (
                <ul className="divide-y divide-line rounded-lg border border-line bg-panel">
                    {discussions.map((discussion) => (
                        <li key={discussion.number} className="px-4 py-3 text-sm transition-colors hover:bg-sunken/60">
                            <div className="flex items-center justify-between gap-3">
                                <Link
                                    href={`${base}/discussions/${discussion.number}`}
                                    className="font-medium hover:underline"
                                >
                                    {discussion.title}
                                </Link>
                                <span className="text-xs text-muted">
                                    {discussion.reply_count} repl{discussion.reply_count === 1 ? 'y' : 'ies'}
                                </span>
                            </div>
                            <p className="mt-1 text-xs text-muted">
                                #{discussion.number} by {discussion.author.username} ·{' '}
                                {discussion.updated_at.slice(0, 10)}
                            </p>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
