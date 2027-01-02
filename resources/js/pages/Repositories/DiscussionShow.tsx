import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Alert,
    Avatar,
    Card,
    PageHeader,
    SubmitButton,
    Textarea,
    buttonClass,
} from '../../components/Form';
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
            return actions.delete(url, { preserveScroll: true });
        }
    }

    function removeReply(reply: DiscussionReplyView) {
        if (confirm('Delete this reply?')) {
            return actions.delete(`${url}/replies/${reply.id}`, { preserveScroll: true });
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

            <PageHeader
                eyebrow="Discussion"
                title={
                    <span className="inline-flex flex-wrap items-baseline gap-2">
                        <span className="font-mono text-lg font-normal text-muted">#{discussion.number}</span>
                        <span>{discussion.title}</span>
                    </span>
                }
                description={
                    <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <Avatar
                            name={discussion.author.name || discussion.author.username}
                            src={discussion.author.avatar_url}
                            size="sm"
                        />
                        <span className="font-medium text-ink">{discussion.author.username}</span>
                        <span>
                            opened this on <span className="gf-tabular">{discussion.created_at.slice(0, 10)}</span>
                        </span>
                    </span>
                }
                actions={
                    <>
                        <Link href={`${base}/discussions`} className={buttonClass('secondary')}>
                            All discussions
                        </Link>
                        {can_edit && (
                            <>
                                <Link href={`${url}/edit`} className={buttonClass('secondary')}>
                                    Edit
                                </Link>
                                <ActionButton
                                    type="button"
                                    onClick={removeDiscussion}
                                    className={buttonClass('danger', 'sm')}
                                >
                                    Delete
                                </ActionButton>
                            </>
                        )}
                    </>
                }
            />

            {discussion.body_html && (
                <Card className="p-4 sm:p-5">
                    <div className="md max-w-none" dangerouslySetInnerHTML={{ __html: discussion.body_html }} />
                </Card>
            )}

            <section className="mt-6">
                <h2 className="gf-eyebrow mb-3">
                    <span className="gf-tabular">{replies.length}</span> repl{replies.length === 1 ? 'y' : 'ies'}
                </h2>
                <ul className="space-y-3">
                    {replies.map((reply) => (
                        <li key={reply.id}>
                            <Card className="overflow-hidden">
                                <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 border-b border-line bg-sunken/60 px-4 py-2.5 text-xs text-muted">
                                    <span className="flex min-w-0 items-center gap-2 text-sm">
                                        <Avatar
                                            name={reply.author.name || reply.author.username}
                                            src={reply.author.avatar_url}
                                            size="sm"
                                        />
                                        <span className="font-medium text-ink">{reply.author.username}</span>
                                        <span className="gf-tabular">{reply.created_at.slice(0, 10)}</span>
                                    </span>
                                    {reply.can_delete && (
                                        <ActionButton
                                            type="button"
                                            onClick={() => removeReply(reply)}
                                            className={buttonClass('danger', 'sm')}
                                        >
                                            Delete
                                        </ActionButton>
                                    )}
                                </div>
                                <div
                                    className="md max-w-none px-4 py-3"
                                    dangerouslySetInnerHTML={{ __html: reply.body_html }}
                                />
                            </Card>
                        </li>
                    ))}
                </ul>
            </section>

            {signed_in && (
                <Card className="mt-4 p-4">
                    <form onSubmit={postReply} className="space-y-3">
                        <Textarea
                            aria-label="Reply"
                            value={replyForm.data.body}
                            onChange={(event) => replyForm.setData('body', event.target.value)}
                            rows={4}
                            placeholder="Write a reply"
                        />
                        {replyForm.errors.body && <Alert tone="error">{replyForm.errors.body}</Alert>}
                        <div className="flex justify-end">
                            <SubmitButton
                                type="submit"
                                disabled={replyForm.processing}
                                aria-busy={replyForm.processing}
                            >
                                Reply
                            </SubmitButton>
                        </div>
                    </form>
                </Card>
            )}
        </AppLayout>
    );
}
