import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { DiscussionReplyView, DiscussionView, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    discussion: DiscussionView;
    replies: DiscussionReplyView[];
    can_write: boolean;
    can_edit: boolean;
    signed_in: boolean;
    can_admin: boolean;
}

export default function DiscussionShow({ repository, owner, discussion, replies, can_edit, signed_in }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;
    const url = `${base}/discussions/${discussion.number}`;
    const replyForm = useForm({ body: '' });

    function postReply(event: FormEvent) {
        event.preventDefault();
        replyForm.post(`${url}/replies`, {
            preserveScroll: true,
            onSuccess: () => replyForm.reset(),
        });
    }

    function removeDiscussion() {
        if (confirm(`Delete discussion #${discussion.number}?`)) {
            router.delete(url, { preserveScroll: true });
        }
    }

    function removeReply(reply: DiscussionReplyView) {
        if (confirm('Delete this reply?')) {
            router.delete(`${url}/replies/${reply.id}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${discussion.title} · Discussions · ${owner.username}/${repository.name}`} />
            <RepoHeader
                owner={owner.username}
                repository={repository}
                active="discussions"
                canAdmin={auth.user?.is_admin}
            />

            <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                <h1 className="text-lg font-medium">
                    <span className="text-[#706f6c] dark:text-[#A1A09A]">#{discussion.number}</span> {discussion.title}
                </h1>
                <div className="flex items-center gap-2 text-sm">
                    <Link href={`${base}/discussions`} className="text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                        All discussions
                    </Link>
                    {can_edit && (
                        <>
                            <Link
                                href={`${url}/edit`}
                                className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                            >
                                Edit
                            </Link>
                            <button
                                type="button"
                                onClick={removeDiscussion}
                                className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                            >
                                Delete
                            </button>
                        </>
                    )}
                </div>
            </div>

            <p className="mb-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                {discussion.author.username} opened this on {discussion.created_at.slice(0, 10)}
            </p>
            {discussion.body_html && (
                <div
                    className="prose prose-sm max-w-none dark:prose-invert"
                    dangerouslySetInnerHTML={{ __html: discussion.body_html }}
                />
            )}

            <section className="mt-6">
                <h2 className="mb-2 text-sm font-medium text-[#706f6c] dark:text-[#A1A09A]">
                    {replies.length} repl{replies.length === 1 ? 'y' : 'ies'}
                </h2>
                <ul className="space-y-3">
                    {replies.map((reply) => (
                        <li
                            key={reply.id}
                            className="rounded-md border border-[#e3e3e0] px-4 py-3 dark:border-[#3E3E3A]"
                        >
                            <div className="mb-1 flex items-center justify-between text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                <span className="font-medium text-[#1b1b18] dark:text-[#EDEDEC]">
                                    {reply.author.username}
                                </span>
                                <span className="flex items-center gap-2">
                                    {reply.created_at.slice(0, 10)}
                                    {reply.can_delete && (
                                        <button
                                            type="button"
                                            onClick={() => removeReply(reply)}
                                            className="hover:text-red-600"
                                        >
                                            Delete
                                        </button>
                                    )}
                                </span>
                            </div>
                            <div
                                className="prose prose-sm max-w-none dark:prose-invert"
                                dangerouslySetInnerHTML={{ __html: reply.body_html }}
                            />
                        </li>
                    ))}
                </ul>
            </section>

            {signed_in && (
                <form onSubmit={postReply} className="mt-4 space-y-2">
                    <textarea
                        value={replyForm.data.body}
                        onChange={(event) => replyForm.setData('body', event.target.value)}
                        rows={4}
                        placeholder="Write a reply"
                        className="w-full rounded-md border border-[#e3e3e0] bg-white px-3 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                    />
                    {replyForm.errors.body && <p className="text-xs text-red-600">{replyForm.errors.body}</p>}
                    <button
                        type="submit"
                        disabled={replyForm.processing}
                        className="rounded-md bg-[#1b1b18] px-3 py-1.5 text-sm text-white hover:bg-black dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
                    >
                        Reply
                    </button>
                </form>
            )}
        </AppLayout>
    );
}
