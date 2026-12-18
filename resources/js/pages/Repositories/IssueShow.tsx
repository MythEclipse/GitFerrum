import { Head, Link, router, useForm } from '@inertiajs/react';

import Reactions from '../../components/Reactions';
import Timeline from '../../components/Timeline';
import type { FormEvent } from 'react';

import { Alert, SecondaryButton, Textarea } from '../../components/Form';
import LabelPill from '../../components/LabelPill';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import {
    CommentView,
    IssueView,
    Profile,
    Repository,
    SharedProps,
    formatDateTime,
    useShared,
    TimelineEntry,
} from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    issue: IssueView;
    comments: CommentView[];
    timeline: TimelineEntry[];
    can_edit: boolean;
    can_admin: boolean;
}

export default function IssueShow({ repository, owner, issue, comments, timeline, can_edit, can_admin }: Props) {
    const { auth } = useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const url = `${base}/issues/${issue.number}`;
    const commentForm = useForm({ body: '' });

    function toggleState() {
        router.patch(`${url}/state`, { state: issue.state === 'open' ? 'closed' : 'open' }, { preserveScroll: true });
    }

    function removeIssue() {
        if (confirm(`Delete issue #${issue.number}? This cannot be undone.`)) {
            router.delete(url);
        }
    }

    function addComment(event: FormEvent) {
        event.preventDefault();
        commentForm.post(`${url}/comments`, {
            preserveScroll: true,
            onSuccess: () => commentForm.reset('body'),
        });
    }

    function removeComment(comment: CommentView) {
        if (confirm('Delete this comment?')) {
            router.delete(`${url}/comments/${comment.id}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title={`#${issue.number} ${issue.title} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <div className="mb-6">
                <h1 className="text-2xl font-semibold text-balance">
                    {issue.title} <span className="font-normal text-muted">#{issue.number}</span>
                </h1>
                <p className="mt-1 text-sm text-muted">
                    <span
                        className={`mr-2 rounded-full px-2 py-0.5 text-xs font-medium ${
                            issue.state === 'open' ? 'bg-ok-soft text-ok' : 'bg-sunken text-muted'
                        }`}
                    >
                        {issue.state}
                    </span>
                    <Link href={`/users/${issue.author.username}`} className="hover:underline">
                        {issue.author.username}
                    </Link>{' '}
                    opened this issue on {formatDateTime(issue.created_at)} · {comments.length}{' '}
                    {comments.length === 1 ? 'comment' : 'comments'}
                </p>
            </div>

            <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_240px]">
                <div className="min-w-0 space-y-4">
                    <article className="rounded-lg border border-line bg-panel">
                        <header className="border-b border-line px-4 py-2 text-sm">
                            <strong>{issue.author.username}</strong> commented on {formatDateTime(issue.created_at)}
                        </header>
                        <div
                            className="md max-w-none px-4 py-3"
                            dangerouslySetInnerHTML={{
                                __html: issue.body_html ?? '<p><em>No description provided.</em></p>',
                            }}
                        />
                        <Reactions
                            base={base}
                            target="issue"
                            targetId={issue.id}
                            chips={issue.reactions}
                            signedIn={!!auth.user}
                        />
                    </article>

                    {comments.map((comment) => (
                        <article key={comment.id} className="rounded-lg border border-line bg-panel">
                            <header className="flex items-center justify-between border-b border-line px-4 py-2 text-sm">
                                <span>
                                    <strong>{comment.author.username}</strong> commented on{' '}
                                    {formatDateTime(comment.created_at)}
                                </span>
                                {comment.can_delete && (
                                    <button
                                        type="button"
                                        onClick={() => removeComment(comment)}
                                        className="text-xs text-muted hover:text-danger"
                                    >
                                        Delete
                                    </button>
                                )}
                            </header>
                            <div
                                className="md max-w-none px-4 py-3"
                                dangerouslySetInnerHTML={{ __html: comment.body_html }}
                            />
                            <Reactions
                                base={base}
                                target="issue_comment"
                                targetId={comment.id}
                                chips={comment.reactions}
                                signedIn={!!auth.user}
                            />
                        </article>
                    ))}

                    <Timeline entries={timeline} />

                    {auth.user ? (
                        <form onSubmit={addComment} className="space-y-2">
                            <Textarea
                                rows={4}
                                placeholder="Leave a comment"
                                value={commentForm.data.body}
                                onChange={(event) => commentForm.setData('body', event.target.value)}
                            />
                            {commentForm.errors.body && (
                                <p className="text-xs text-danger">{commentForm.errors.body}</p>
                            )}
                            <SecondaryButton type="submit" disabled={commentForm.processing}>
                                Comment
                            </SecondaryButton>
                        </form>
                    ) : (
                        <Alert tone="info">
                            <Link href="/login" className="underline">
                                Log in
                            </Link>{' '}
                            to comment.
                        </Alert>
                    )}
                </div>

                <aside className="space-y-4 text-sm">
                    {can_edit && (
                        <div className="flex flex-wrap gap-2">
                            <Link
                                href={`${url}/edit`}
                                className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                Edit
                            </Link>
                            <button
                                type="button"
                                onClick={toggleState}
                                className="inline-flex min-h-10 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                {issue.state === 'open' ? 'Close issue' : 'Reopen issue'}
                            </button>
                        </div>
                    )}
                    {can_admin && (
                        <button
                            type="button"
                            onClick={removeIssue}
                            className="block text-xs text-muted hover:text-danger"
                        >
                            Delete issue
                        </button>
                    )}

                    <section className="rounded-lg border border-line bg-panel p-4">
                        <h2 className="mb-2 text-xs font-semibold tracking-wide text-faint uppercase">Labels</h2>
                        {issue.labels.length === 0 ? (
                            <p className="text-muted">None yet</p>
                        ) : (
                            <div className="flex flex-wrap gap-1">
                                {issue.labels.map((label) => (
                                    <LabelPill key={label.id} label={label} />
                                ))}
                            </div>
                        )}
                    </section>

                    <section className="rounded-lg border border-line bg-panel p-4">
                        <h2 className="mb-2 text-xs font-semibold tracking-wide text-faint uppercase">Assignees</h2>
                        {issue.assignees.length === 0 ? (
                            <p className="text-muted">No one assigned</p>
                        ) : (
                            <ul className="space-y-1">
                                {issue.assignees.map((user) => (
                                    <li key={user.username}>{user.username}</li>
                                ))}
                            </ul>
                        )}
                    </section>

                    <section className="rounded-lg border border-line bg-panel p-4">
                        <h2 className="mb-2 text-xs font-semibold tracking-wide text-faint uppercase">Milestone</h2>
                        {issue.milestone ? (
                            <p>
                                {issue.milestone.title}
                                {issue.milestone.closed && <span className="ml-1 text-xs text-muted">(closed)</span>}
                            </p>
                        ) : (
                            <p className="text-muted">No milestone</p>
                        )}
                    </section>
                </aside>
            </div>
        </AppLayout>
    );
}
