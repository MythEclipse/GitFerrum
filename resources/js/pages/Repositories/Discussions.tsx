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
                <h1 className="text-lg font-medium">Discussions</h1>
                {signed_in && (
                    <Link
                        href={`${base}/discussions/new`}
                        className="rounded-md border border-[#e3e3e0] px-3 py-1.5 text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                    >
                        New discussion
                    </Link>
                )}
            </div>

            {discussions.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No discussions yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {discussions.map((discussion) => (
                        <li key={discussion.number} className="px-4 py-3 text-sm">
                            <div className="flex items-center justify-between gap-3">
                                <Link
                                    href={`${base}/discussions/${discussion.number}`}
                                    className="font-medium hover:underline"
                                >
                                    {discussion.title}
                                </Link>
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {discussion.reply_count} repl{discussion.reply_count === 1 ? 'y' : 'ies'}
                                </span>
                            </div>
                            <p className="mt-1 text-xs text-[#706f6c] dark:text-[#A1A09A]">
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
