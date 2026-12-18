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
                <h1 className="text-2xl font-semibold">
                    <span className="text-muted">#{discussion.number}</span> {discussion.title}
                </h1>
                <div className="flex items-center gap-2 text-sm">
                    <Link href={`${base}/discussions`} className="text-muted hover:underline">
                        All discussions
                    </Link>
                    {can_edit && (
                        <>
                            <Link
                                href={`${url}/edit`}
                                className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                Edit
                            </Link>
                            <button
                                type="button"
                                onClick={removeDiscussion}
                                className="text-xs text-muted hover:text-danger"
                            >
                                Delete
                            </button>
                        </>
                    )}
                </div>
            </div>

            <p className="mb-2 text-xs text-muted">
                {discussion.author.username} opened this on {discussion.created_at.slice(0, 10)}
            </p>
            {discussion.body_html && (
                <div className="md max-w-none" dangerouslySetInnerHTML={{ __html: discussion.body_html }} />
            )}

            <section className="mt-6">
                <h2 className="mb-2 text-sm font-medium text-muted">
                    {replies.length} repl{replies.length === 1 ? 'y' : 'ies'}
                </h2>
                <ul className="space-y-3">
                    {replies.map((reply) => (
                        <li key={reply.id} className="rounded-lg border border-line bg-panel px-4 py-3">
                            <div className="mb-1 flex items-center justify-between text-xs text-muted">
                                <span className="font-medium text-ink">{reply.author.username}</span>
                                <span className="flex items-center gap-2">
                                    {reply.created_at.slice(0, 10)}
                                    {reply.can_delete && (
                                        <button
                                            type="button"
                                            onClick={() => removeReply(reply)}
                                            className="hover:text-danger"
                                        >
                                            Delete
                                        </button>
                                    )}
                                </span>
                            </div>
                            <div className="md max-w-none" dangerouslySetInnerHTML={{ __html: reply.body_html }} />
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
                        className="w-full min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink outline-none transition-colors focus:border-accent focus:ring-2 focus:ring-accent/20"
                    />
                    {replyForm.errors.body && <p className="text-xs text-danger">{replyForm.errors.body}</p>}
                    <button
                        type="submit"
                        disabled={replyForm.processing}
                        className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                    >
                        Reply
                    </button>
                </form>
            )}
        </AppLayout>
    );
}
