import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';

import Reactions from '../../components/Reactions';
import Timeline from '../../components/Timeline';
import type { FormEvent } from 'react';

import {
    ActionButton,
    Alert,
    Avatar,
    Badge,
    Card,
    PageHeader,
    SubmitButton,
    Textarea,
    buttonClass,
} from '../../components/Form';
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

function CommentIcon() {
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

export default function IssueShow({ repository, owner, issue, comments, timeline, can_edit, can_admin }: Props) {
    const { auth } = useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const url = `${base}/issues/${issue.number}`;
    const commentForm = useForm({ body: '' });

    function toggleState() {
        return actions.patch(
            `${url}/state`,
            { state: issue.state === 'open' ? 'closed' : 'open' },
            { preserveScroll: true },
        );
    }

    function removeIssue() {
        if (confirm(`Delete issue #${issue.number}? This cannot be undone.`)) {
            return actions.delete(url);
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
            return actions.delete(`${url}/comments/${comment.id}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title={`#${issue.number} ${issue.title} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="issues" />

            <PageHeader
                eyebrow="Issue"
                title={
                    <span className="inline-flex flex-wrap items-baseline gap-2">
                        <span>{issue.title}</span>
                        <span className="font-mono text-lg font-normal text-muted">#{issue.number}</span>
                        <Badge tone={issue.state === 'open' ? 'ok' : 'neutral'}>{issue.state}</Badge>
                    </span>
                }
                description={
                    <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <Avatar
                            name={issue.author.name || issue.author.username}
                            src={issue.author.avatar_url}
                            size="sm"
                        />
                        <Link
                            href={`/users/${issue.author.username}`}
                            className="inline-flex min-h-10 items-center font-medium text-ink hover:underline"
                        >
                            {issue.author.username}
                        </Link>
                        <span>
                            opened this issue on <span className="gf-tabular">{formatDateTime(issue.created_at)}</span>
                        </span>
                        <span aria-hidden="true">·</span>
                        <span className="inline-flex items-center gap-1">
                            <CommentIcon />
                            <span className="gf-tabular">{comments.length}</span>
                            <span className="sr-only">{comments.length === 1 ? 'comment' : 'comments'}</span>
                        </span>
                    </span>
                }
            />

            <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_240px]">
                <div className="min-w-0 space-y-4">
                    <Card className="overflow-hidden">
                        <header className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 border-b border-line bg-sunken/60 px-4 py-2.5 text-sm">
                            <span className="flex min-w-0 items-center gap-2">
                                <Avatar
                                    name={issue.author.name || issue.author.username}
                                    src={issue.author.avatar_url}
                                    size="sm"
                                />
                                <span className="min-w-0">
                                    <strong className="font-medium text-ink">{issue.author.username}</strong> commented
                                    on <span className="gf-tabular text-muted">{formatDateTime(issue.created_at)}</span>
                                </span>
                            </span>
                        </header>
                        <div
                            className="md max-w-none px-4 py-3"
                            dangerouslySetInnerHTML={{
                                __html: issue.body_html ?? '<p><em>No description provided.</em></p>',
                            }}
                        />
                        <div className="px-4 pb-3">
                            <Reactions
                                base={base}
                                target="issue"
                                targetId={issue.id}
                                chips={issue.reactions}
                                signedIn={!!auth.user}
                            />
                        </div>
                    </Card>

                    {comments.map((comment) => (
                        <Card key={comment.id} className="overflow-hidden">
                            <header className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 border-b border-line bg-sunken/60 px-4 py-2.5 text-sm">
                                <span className="flex min-w-0 items-center gap-2">
                                    <Avatar
                                        name={comment.author.name || comment.author.username}
                                        src={comment.author.avatar_url}
                                        size="sm"
                                    />
                                    <span className="min-w-0">
                                        <strong className="font-medium text-ink">{comment.author.username}</strong>{' '}
                                        commented on{' '}
                                        <span className="gf-tabular text-muted">
                                            {formatDateTime(comment.created_at)}
                                        </span>
                                    </span>
                                </span>
                                {comment.can_delete && (
                                    <ActionButton
                                        type="button"
                                        onClick={() => removeComment(comment)}
                                        className={buttonClass('danger', 'sm')}
                                    >
                                        Delete
                                    </ActionButton>
                                )}
                            </header>
                            <div
                                className="md max-w-none px-4 py-3"
                                dangerouslySetInnerHTML={{ __html: comment.body_html }}
                            />
                            <div className="px-4 pb-3">
                                <Reactions
                                    base={base}
                                    target="issue_comment"
                                    targetId={comment.id}
                                    chips={comment.reactions}
                                    signedIn={!!auth.user}
                                />
                            </div>
                        </Card>
                    ))}

                    <Timeline entries={timeline} />

                    {auth.user ? (
                        <Card className="p-4">
                            <form onSubmit={addComment} className="space-y-3">
                                <Textarea
                                    aria-label="Leave a comment"
                                    rows={4}
                                    placeholder="Leave a comment"
                                    value={commentForm.data.body}
                                    onChange={(event) => commentForm.setData('body', event.target.value)}
                                />
                                {commentForm.errors.body && <Alert tone="error">{commentForm.errors.body}</Alert>}
                                <div className="flex justify-end">
                                    <SubmitButton
                                        type="submit"
                                        disabled={commentForm.processing}
                                        aria-busy={commentForm.processing}
                                    >
                                        Comment
                                    </SubmitButton>
                                </div>
                            </form>
                        </Card>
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
                            <Link href={`${url}/edit`} className={buttonClass('secondary')}>
                                Edit
                            </Link>
                            <ActionButton type="button" onClick={toggleState} className={buttonClass('secondary')}>
                                {issue.state === 'open' ? 'Close issue' : 'Reopen issue'}
                            </ActionButton>
                        </div>
                    )}
                    {can_admin && (
                        <div>
                            <ActionButton type="button" onClick={removeIssue} className={buttonClass('danger', 'sm')}>
                                Delete issue
                            </ActionButton>
                        </div>
                    )}

                    <Card className="p-4">
                        <h2 className="gf-eyebrow mb-2">Labels</h2>
                        {issue.labels.length === 0 ? (
                            <p className="text-muted">None yet</p>
                        ) : (
                            <div className="flex flex-wrap gap-1">
                                {issue.labels.map((label) => (
                                    <LabelPill key={label.id} label={label} />
                                ))}
                            </div>
                        )}
                    </Card>

                    <Card className="p-4">
                        <h2 className="gf-eyebrow mb-2">Assignees</h2>
                        {issue.assignees.length === 0 ? (
                            <p className="text-muted">No one assigned</p>
                        ) : (
                            <ul className="space-y-2">
                                {issue.assignees.map((user) => (
                                    <li key={user.username} className="flex items-center gap-2">
                                        <Avatar name={user.name || user.username} src={user.avatar_url} size="sm" />
                                        <span>{user.username}</span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>

                    <Card className="p-4">
                        <h2 className="gf-eyebrow mb-2">Milestone</h2>
                        {issue.milestone ? (
                            <p className="flex flex-wrap items-center gap-2">
                                <span>{issue.milestone.title}</span>
                                {issue.milestone.closed && <Badge tone="neutral">closed</Badge>}
                            </p>
                        ) : (
                            <p className="text-muted">No milestone</p>
                        )}
                    </Card>
                </aside>
            </div>
        </AppLayout>
    );
}
