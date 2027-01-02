import { actions } from '../../support/actions';
import { Head, Link, useForm } from '@inertiajs/react';

import Reactions from '../../components/Reactions';
import Timeline from '../../components/Timeline';
import { useRef } from 'react';
import type { FormEvent } from 'react';

import CommitTable from '../../components/CommitTable';
import DiffView from '../../components/DiffView';
import {
    ActionButton,
    Alert,
    Avatar,
    Badge,
    Card,
    Input,
    PageHeader,
    SecondaryButton,
    SubmitButton,
    Textarea,
    buttonClass,
    inputClass,
} from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import {
    CombinedStatus,
    CommentView,
    Commit,
    FileChange,
    Mergeability,
    Profile,
    PullRequestView,
    Repository,
    ReviewView,
    InlineCommentView,
    ReviewerRow,
    SharedProps,
    TimelineEntry,
    formatDateTime,
    useShared,
} from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    pull_request: PullRequestView;
    comments: CommentView[];
    reviews: ReviewView[];
    timeline: TimelineEntry[];
    inline_comments: InlineCommentView[];
    reviewers: ReviewerRow[];
    can_request_reviewers: boolean;
    can_review: boolean;
    changes_requested: boolean;
    commits: Commit[];
    changes: FileChange[];
    mergeability: Mergeability | null;
    branch_missing: boolean;
    required_approvals: number;
    approvals: number;
    required_checks: string[];
    failing_checks: string[];
    commit_status: CombinedStatus | null;
    restricted_merge: boolean;
    can_edit: boolean;
    can_merge: boolean;
    can_admin: boolean;
}

const stateTone: Record<PullRequestView['state'], 'ok' | 'info' | 'neutral'> = {
    open: 'ok',
    merged: 'info',
    closed: 'neutral',
};

function statusTone(state: CombinedStatus['state']): 'ok' | 'warn' | 'danger' {
    return state === 'success' ? 'ok' : state === 'pending' ? 'warn' : 'danger';
}

export default function PullRequestShow({
    repository,
    owner,
    pull_request: pull,
    comments,
    reviews,
    timeline,
    inline_comments,
    reviewers,
    can_request_reviewers,
    can_review,
    changes_requested,
    commits,
    changes,
    mergeability,
    branch_missing,
    required_approvals,
    approvals,
    required_checks,
    failing_checks,
    commit_status,
    restricted_merge,
    can_edit,
    can_merge,
    can_admin,
}: Props) {
    const { auth } = useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const url = `${base}/pulls/${pull.number}`;
    const commentForm = useForm({ body: '' });
    const mergeForm = useForm({ strategy: 'merge' });
    const reviewerForm = useForm({ username: '' });

    function requestReviewer(event: FormEvent) {
        event.preventDefault();
        reviewerForm.post(`${url}/reviewers`, {
            preserveScroll: true,
            onSuccess: () => reviewerForm.reset(),
        });
    }
    const reviewForm = useForm<{ state: 'approved' | 'changes_requested'; body: string }>({
        state: 'approved',
        body: '',
    });
    // Both review buttons share one textarea; the ref picks the verdict at submit time.
    const verdict = useRef<'approved' | 'changes_requested'>('approved');
    reviewForm.transform((data) => ({ ...data, state: verdict.current }));

    function submitReview(choice: 'approved' | 'changes_requested') {
        verdict.current = choice;
        reviewForm.post(`${url}/reviews`, {
            preserveScroll: true,
            onSuccess: () => reviewForm.reset('body'),
        });
    }
    // `invalid!(merge => ...)` reports conflicts under `merge`, which isn't a field of the form.
    const mergeErrors = mergeForm.errors as Record<string, string | undefined>;

    function toggleState() {
        return actions.patch(
            `${url}/state`,
            { state: pull.state === 'open' ? 'closed' : 'open' },
            { preserveScroll: true },
        );
    }

    function merge(event: FormEvent) {
        event.preventDefault();
        mergeForm.post(`${url}/merge`, { preserveScroll: true });
    }

    function removePull() {
        if (confirm(`Delete pull request #${pull.number}? This cannot be undone.`)) {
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

    return (
        <AppLayout wide>
            <Head title={`#${pull.number} ${pull.title} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" />

            <PageHeader
                eyebrow="Pull request"
                title={
                    <span className="inline-flex flex-wrap items-baseline gap-2">
                        <span>{pull.title}</span>
                        <span className="font-mono text-lg font-normal text-muted">#{pull.number}</span>
                        <Badge tone={stateTone[pull.state]}>{pull.state}</Badge>
                    </span>
                }
                description={
                    <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <Avatar
                            name={pull.author.name || pull.author.username}
                            src={pull.author.avatar_url}
                            size="sm"
                        />
                        <Link
                            href={`/users/${pull.author.username}`}
                            className="inline-flex min-h-10 items-center font-medium text-ink hover:underline"
                        >
                            {pull.author.username}
                        </Link>
                        <span>wants to merge</span>
                        <Badge mono>{pull.source_branch}</Badge>
                        <span aria-hidden="true">→</span>
                        <span>into</span>
                        <Badge mono>{pull.target_branch}</Badge>
                        <span aria-hidden="true">·</span>
                        <span>
                            opened <span className="gf-tabular">{formatDateTime(pull.created_at)}</span>
                        </span>
                        {pull.merged_at && pull.merged_by && (
                            <>
                                <span aria-hidden="true">·</span>
                                <span>
                                    merged by {pull.merged_by.username} on{' '}
                                    <span className="gf-tabular">{formatDateTime(pull.merged_at)}</span>
                                </span>
                            </>
                        )}
                    </span>
                }
            />

            <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_260px]">
                <div className="min-w-0 space-y-4">
                    <Card className="overflow-hidden">
                        <header className="flex items-center gap-2 border-b border-line bg-sunken/60 px-4 py-2.5 text-sm">
                            <Avatar
                                name={pull.author.name || pull.author.username}
                                src={pull.author.avatar_url}
                                size="sm"
                            />
                            <span>
                                <strong className="font-medium text-ink">{pull.author.username}</strong> opened this
                                pull request on{' '}
                                <span className="gf-tabular text-muted">{formatDateTime(pull.created_at)}</span>
                            </span>
                        </header>
                        <div
                            className="md max-w-none px-4 py-3"
                            dangerouslySetInnerHTML={{
                                __html: pull.body_html ?? '<p><em>No description provided.</em></p>',
                            }}
                        />
                        <div className="px-4 pb-3">
                            <Reactions
                                base={base}
                                target="pull_request"
                                targetId={pull.id}
                                chips={pull.reactions}
                                signedIn={!!auth.user}
                            />
                        </div>
                    </Card>

                    {reviews.map((review) => (
                        <Card key={`review-${review.id}`} className="overflow-hidden">
                            <header className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1.5 border-b border-line bg-sunken/60 px-4 py-2.5 text-sm">
                                <span className="flex min-w-0 items-center gap-2">
                                    <Avatar
                                        name={review.reviewer.name || review.reviewer.username}
                                        src={review.reviewer.avatar_url}
                                        size="sm"
                                    />
                                    <span className="min-w-0">
                                        <strong className="font-medium text-ink">{review.reviewer.username}</strong>{' '}
                                        {review.state === 'approved' ? 'approved these changes' : 'requested changes'}{' '}
                                        on{' '}
                                        <span className="gf-tabular text-muted">
                                            {formatDateTime(review.submitted_at)}
                                        </span>
                                        {review.dismissed && review.dismissed_by && (
                                            <span className="text-xs text-muted">
                                                {' '}
                                                · dismissed by {review.dismissed_by.username}
                                            </span>
                                        )}
                                    </span>
                                </span>
                                <span className="flex shrink-0 items-center gap-2">
                                    <Badge
                                        tone={
                                            review.dismissed ? 'neutral' : review.state === 'approved' ? 'ok' : 'danger'
                                        }
                                    >
                                        {review.dismissed
                                            ? 'dismissed'
                                            : review.state === 'approved'
                                              ? 'approved'
                                              : 'changes requested'}
                                    </Badge>
                                    {review.can_dismiss && (
                                        <ActionButton
                                            type="button"
                                            onClick={() =>
                                                actions.delete(`${url}/reviews/${review.id}`, { preserveScroll: true })
                                            }
                                            className={buttonClass('ghost', 'sm')}
                                        >
                                            Dismiss
                                        </ActionButton>
                                    )}
                                </span>
                            </header>
                            {review.body_html && (
                                <div
                                    className="md max-w-none px-4 py-3"
                                    dangerouslySetInnerHTML={{ __html: review.body_html }}
                                />
                            )}
                        </Card>
                    ))}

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
                                        onClick={() =>
                                            actions.delete(`${url}/comments/${comment.id}`, { preserveScroll: true })
                                        }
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
                                    target="pull_request_comment"
                                    targetId={comment.id}
                                    chips={comment.reactions}
                                    signedIn={!!auth.user}
                                />
                            </div>
                        </Card>
                    ))}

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

                    {can_review && (
                        <Card className="p-4">
                            <form
                                onSubmit={(event) => {
                                    event.preventDefault();
                                    submitReview('approved');
                                }}
                                className="space-y-3"
                            >
                                <h2 className="gf-section-title">Review this pull request</h2>
                                <Textarea
                                    aria-label="Review feedback"
                                    rows={3}
                                    placeholder="Leave review feedback (optional)"
                                    value={reviewForm.data.body}
                                    onChange={(event) => reviewForm.setData('body', event.target.value)}
                                />
                                {reviewForm.errors.body && <Alert tone="error">{reviewForm.errors.body}</Alert>}
                                {reviewForm.errors.state && <Alert tone="error">{reviewForm.errors.state}</Alert>}
                                <div className="flex flex-wrap gap-2">
                                    <SecondaryButton
                                        type="submit"
                                        disabled={reviewForm.processing}
                                        aria-busy={reviewForm.processing}
                                    >
                                        Approve
                                    </SecondaryButton>
                                    <SecondaryButton
                                        type="button"
                                        disabled={reviewForm.processing}
                                        onClick={() => submitReview('changes_requested')}
                                    >
                                        Request changes
                                    </SecondaryButton>
                                </div>
                            </form>
                        </Card>
                    )}

                    <section>
                        <h2 className="gf-section-title mb-2">
                            <span className="gf-tabular">{commits.length}</span> commit
                            {commits.length === 1 ? '' : 's'}
                        </h2>
                        <CommitTable commits={commits} owner={owner.username} repository={repository.name} />
                    </section>

                    <section>
                        <h2 className="gf-section-title mb-2">
                            <span className="gf-tabular">{changes.length}</span> changed file
                            {changes.length === 1 ? '' : 's'}
                        </h2>
                        <DiffView
                            changes={changes}
                            comments={inline_comments}
                            base={base}
                            pullNumber={pull.number}
                            signedIn={!!auth.user}
                        />
                    </section>

                    <Timeline entries={timeline} />
                </div>

                <aside className="space-y-4 text-sm">
                    <Card className="p-4">
                        <h2 className="gf-eyebrow mb-2">Reviewers</h2>
                        {reviewers.length === 0 ? (
                            <p className="text-muted">No reviewers requested.</p>
                        ) : (
                            <ul className="space-y-2">
                                {reviewers.map((reviewer) => (
                                    <li
                                        key={reviewer.user.username}
                                        className="flex items-center justify-between gap-2"
                                    >
                                        <span className="flex min-w-0 items-center gap-2">
                                            <Avatar
                                                name={reviewer.user.name || reviewer.user.username}
                                                src={reviewer.user.avatar_url}
                                                size="sm"
                                            />
                                            <span title={reviewer.user.username} className="truncate">
                                                {reviewer.user.username}
                                            </span>
                                        </span>
                                        {can_request_reviewers && (
                                            <ActionButton
                                                type="button"
                                                onClick={() =>
                                                    actions.delete(`${url}/reviewers/${reviewer.user.username}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                                className={buttonClass('ghost', 'sm')}
                                            >
                                                Remove
                                            </ActionButton>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        )}
                        {can_request_reviewers && (
                            <form onSubmit={requestReviewer} className="mt-3 space-y-2">
                                <div className="flex gap-2">
                                    <Input
                                        aria-label="Reviewer username"
                                        value={reviewerForm.data.username}
                                        onChange={(event) => reviewerForm.setData('username', event.target.value)}
                                        placeholder="username"
                                        className="min-w-0 flex-1"
                                    />
                                    <SecondaryButton
                                        type="submit"
                                        disabled={reviewerForm.processing}
                                        aria-busy={reviewerForm.processing}
                                    >
                                        Ask
                                    </SecondaryButton>
                                </div>
                                {reviewerForm.errors.username && (
                                    <Alert tone="error">{reviewerForm.errors.username}</Alert>
                                )}
                            </form>
                        )}
                    </Card>

                    <Card className="p-4">
                        <h2 className="gf-eyebrow mb-2">Merge</h2>
                        {pull.state === 'merged' ? (
                            <p>This pull request was merged.</p>
                        ) : pull.state === 'closed' ? (
                            <p>This pull request is closed.</p>
                        ) : branch_missing ? (
                            <Alert tone="warn">The source or target branch no longer exists.</Alert>
                        ) : mergeability === null ? (
                            <p className="text-muted">Nothing to compare.</p>
                        ) : (
                            <>
                                <p className="flex flex-wrap items-center gap-2">
                                    Status:{' '}
                                    <Badge tone={mergeability.mergeable ? 'ok' : 'warn'}>{mergeability.label}</Badge>
                                </p>
                                {mergeability.conflicts.length > 0 && (
                                    <ul className="mt-2 list-disc pl-4 text-xs text-warn">
                                        {mergeability.conflicts.map((path) => (
                                            <li key={path} className="font-mono">
                                                {path}
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </>
                        )}

                        {pull.merge_commit && (
                            <p className="mt-2 text-xs text-muted">
                                Merged as{' '}
                                <Link href={`${base}/commit/${pull.merge_commit}`} className="font-mono underline">
                                    {pull.merge_commit.slice(0, 7)}
                                </Link>
                            </p>
                        )}

                        {pull.state === 'open' && required_approvals > 0 && (
                            <p className="mt-2 text-xs">
                                Approvals: <span className="gf-tabular">{approvals}</span> of{' '}
                                <span className="gf-tabular">{required_approvals}</span> required.
                            </p>
                        )}
                        {pull.state === 'open' && restricted_merge && (
                            <div className="mt-2">
                                <Alert tone="warn">Only administrators can merge into this branch.</Alert>
                            </div>
                        )}
                        {changes_requested && pull.state === 'open' && (
                            <div className="mt-2">
                                <Alert tone="warn">
                                    Changes were requested — address them or dismiss the review before merging.
                                </Alert>
                            </div>
                        )}
                        {pull.state === 'open' && required_checks.length > 0 && (
                            <p className="mt-2 text-xs">Required checks: {required_checks.join(', ')}</p>
                        )}
                        {pull.state === 'open' && failing_checks.length > 0 && (
                            <div className="mt-2">
                                <Alert tone="warn">Not passing yet: {failing_checks.join(', ')}</Alert>
                            </div>
                        )}
                        {commit_status && (
                            <div className="mt-3 space-y-1.5 text-xs">
                                <p className="flex flex-wrap items-center gap-2">
                                    Status:{' '}
                                    <Badge tone={statusTone(commit_status.state)}>{commit_status.state_label}</Badge>
                                </p>
                                {commit_status.statuses.length > 0 && (
                                    <ul className="space-y-1.5">
                                        {commit_status.statuses.map((row) => (
                                            <li
                                                key={row.context}
                                                className="flex flex-wrap items-center gap-x-1.5 gap-y-0.5"
                                            >
                                                <span className="font-mono text-ink">{row.context}</span>
                                                <Badge tone={statusTone(row.state)}>{row.state_label}</Badge>
                                                {row.description ? (
                                                    <span className="text-muted">— {row.description}</span>
                                                ) : null}
                                                {row.target_url && (
                                                    <a href={row.target_url} className="underline">
                                                        details
                                                    </a>
                                                )}
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </div>
                        )}

                        {can_merge && (
                            <form onSubmit={merge} className="mt-3 space-y-3 border-t border-line pt-3">
                                <select
                                    aria-label="Merge strategy"
                                    className={inputClass}
                                    value={mergeForm.data.strategy}
                                    onChange={(event) => mergeForm.setData('strategy', event.target.value)}
                                >
                                    <option value="merge">Create a merge commit</option>
                                    <option value="squash">Squash and merge</option>
                                    <option value="rebase">Rebase and merge</option>
                                </select>
                                {mergeErrors.merge && <Alert tone="error">{mergeErrors.merge}</Alert>}
                                {mergeForm.errors.strategy && <Alert tone="error">{mergeForm.errors.strategy}</Alert>}
                                <SecondaryButton
                                    type="submit"
                                    disabled={mergeForm.processing}
                                    aria-busy={mergeForm.processing}
                                >
                                    Merge pull request
                                </SecondaryButton>
                            </form>
                        )}
                    </Card>

                    {(can_edit || can_admin) && (
                        <div className="space-y-2">
                            {can_edit && (
                                <div className="flex flex-wrap gap-2">
                                    <Link href={`${url}/edit`} className={buttonClass('secondary')}>
                                        Edit
                                    </Link>
                                    {pull.state !== 'merged' && (
                                        <ActionButton
                                            type="button"
                                            onClick={toggleState}
                                            className={buttonClass('secondary')}
                                        >
                                            {pull.state === 'open' ? 'Close pull request' : 'Reopen pull request'}
                                        </ActionButton>
                                    )}
                                </div>
                            )}
                            {can_admin && pull.state !== 'merged' && (
                                <ActionButton
                                    type="button"
                                    onClick={removePull}
                                    className={buttonClass('danger', 'sm')}
                                >
                                    Delete pull request
                                </ActionButton>
                            )}
                        </div>
                    )}
                </aside>
            </div>
        </AppLayout>
    );
}
