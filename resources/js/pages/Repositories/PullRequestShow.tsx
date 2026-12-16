import { Head, Link, router, useForm } from '@inertiajs/react';

import Reactions from '../../components/Reactions';
import Timeline from '../../components/Timeline';
import { useRef } from 'react';
import type { FormEvent } from 'react';

import CommitTable from '../../components/CommitTable';
import DiffView from '../../components/DiffView';
import { Alert, SecondaryButton, Textarea, inputClass } from '../../components/Form';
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

const stateBadge: Record<PullRequestView['state'], string> = {
    open: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200',
    merged: 'bg-purple-100 text-purple-800 dark:bg-purple-950 dark:text-purple-200',
    closed: 'bg-[#ededeb] text-[#706f6c] dark:bg-[#262625] dark:text-[#A1A09A]',
};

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
        router.patch(`${url}/state`, { state: pull.state === 'open' ? 'closed' : 'open' }, { preserveScroll: true });
    }

    function merge(event: FormEvent) {
        event.preventDefault();
        mergeForm.post(`${url}/merge`, { preserveScroll: true });
    }

    function removePull() {
        if (confirm(`Delete pull request #${pull.number}? This cannot be undone.`)) {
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

    return (
        <AppLayout wide>
            <Head title={`#${pull.number} ${pull.title} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="pulls" />

            <div className="mb-4">
                <h1 className="text-2xl font-semibold">
                    {pull.title} <span className="font-normal text-[#706f6c] dark:text-[#A1A09A]">#{pull.number}</span>
                </h1>
                <p className="mt-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    <span className={`mr-2 rounded-full px-2 py-0.5 text-xs font-medium ${stateBadge[pull.state]}`}>
                        {pull.state}
                    </span>
                    <Link href={`/users/${pull.author.username}`} className="hover:underline">
                        {pull.author.username}
                    </Link>{' '}
                    wants to merge{' '}
                    <code className="rounded bg-[#f1f1ef] px-1 dark:bg-[#262625]">{pull.source_branch}</code> into{' '}
                    <code className="rounded bg-[#f1f1ef] px-1 dark:bg-[#262625]">{pull.target_branch}</code> · opened{' '}
                    {formatDateTime(pull.created_at)}
                    {pull.merged_at && pull.merged_by && (
                        <>
                            {' '}
                            · merged by {pull.merged_by.username} on {formatDateTime(pull.merged_at)}
                        </>
                    )}
                </p>
            </div>

            <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_260px]">
                <div className="min-w-0 space-y-6">
                    <article className="rounded-md border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                        <header className="border-b border-[#e3e3e0] px-4 py-2 text-sm dark:border-[#3E3E3A]">
                            <strong>{pull.author.username}</strong> opened this pull request on{' '}
                            {formatDateTime(pull.created_at)}
                        </header>
                        <div
                            className="prose prose-sm max-w-none px-4 py-3 dark:prose-invert"
                            dangerouslySetInnerHTML={{
                                __html: pull.body_html ?? '<p><em>No description provided.</em></p>',
                            }}
                        />
                        <Reactions
                            base={base}
                            target="pull_request"
                            targetId={pull.id}
                            chips={pull.reactions}
                            signedIn={!!auth.user}
                        />
                    </article>

                    {reviews.map((review) => (
                        <article
                            key={`review-${review.id}`}
                            className="rounded-md border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]"
                        >
                            <header className="flex flex-wrap items-center justify-between gap-2 border-b border-[#e3e3e0] px-4 py-2 text-sm dark:border-[#3E3E3A]">
                                <span>
                                    <strong>{review.reviewer.username}</strong>{' '}
                                    {review.state === 'approved' ? 'approved these changes' : 'requested changes'} on{' '}
                                    {formatDateTime(review.submitted_at)}
                                    {review.dismissed && review.dismissed_by && (
                                        <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                            {' '}
                                            · dismissed by {review.dismissed_by.username}
                                        </span>
                                    )}
                                </span>
                                <span className="flex items-center gap-2">
                                    <span
                                        className={`rounded-full px-2 py-0.5 text-xs font-medium ${
                                            review.dismissed
                                                ? 'bg-[#ededeb] text-[#706f6c] dark:bg-[#262625] dark:text-[#A1A09A]'
                                                : review.state === 'approved'
                                                  ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200'
                                                  : 'bg-red-100 text-red-800 dark:bg-red-950 dark:text-red-200'
                                        }`}
                                    >
                                        {review.dismissed
                                            ? 'dismissed'
                                            : review.state === 'approved'
                                              ? 'approved'
                                              : 'changes requested'}
                                    </span>
                                    {review.can_dismiss && (
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.delete(`${url}/reviews/${review.id}`, { preserveScroll: true })
                                            }
                                            className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                                        >
                                            Dismiss
                                        </button>
                                    )}
                                </span>
                            </header>
                            {review.body_html && (
                                <div
                                    className="prose prose-sm max-w-none px-4 py-3 dark:prose-invert"
                                    dangerouslySetInnerHTML={{ __html: review.body_html }}
                                />
                            )}
                        </article>
                    ))}

                    {comments.map((comment) => (
                        <article
                            key={comment.id}
                            className="rounded-md border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]"
                        >
                            <header className="flex items-center justify-between border-b border-[#e3e3e0] px-4 py-2 text-sm dark:border-[#3E3E3A]">
                                <span>
                                    <strong>{comment.author.username}</strong> commented on{' '}
                                    {formatDateTime(comment.created_at)}
                                </span>
                                {comment.can_delete && (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.delete(`${url}/comments/${comment.id}`, { preserveScroll: true })
                                        }
                                        className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                                    >
                                        Delete
                                    </button>
                                )}
                            </header>
                            <div
                                className="prose prose-sm max-w-none px-4 py-3 dark:prose-invert"
                                dangerouslySetInnerHTML={{ __html: comment.body_html }}
                            />
                            <Reactions
                                base={base}
                                target="pull_request_comment"
                                targetId={comment.id}
                                chips={comment.reactions}
                                signedIn={!!auth.user}
                            />
                        </article>
                    ))}

                    {auth.user ? (
                        <form onSubmit={addComment} className="space-y-2">
                            <Textarea
                                rows={4}
                                placeholder="Leave a comment"
                                value={commentForm.data.body}
                                onChange={(event) => commentForm.setData('body', event.target.value)}
                            />
                            {commentForm.errors.body && (
                                <p className="text-xs text-red-600 dark:text-red-400">{commentForm.errors.body}</p>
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

                    {can_review && (
                        <form
                            onSubmit={(event) => {
                                event.preventDefault();
                                submitReview('approved');
                            }}
                            className="space-y-2 rounded-md border border-[#e3e3e0] p-4 dark:border-[#3E3E3A]"
                        >
                            <h2 className="text-sm font-medium">Review this pull request</h2>
                            <Textarea
                                rows={3}
                                placeholder="Leave review feedback (optional)"
                                value={reviewForm.data.body}
                                onChange={(event) => reviewForm.setData('body', event.target.value)}
                            />
                            {reviewForm.errors.body && (
                                <p className="text-xs text-red-600 dark:text-red-400">{reviewForm.errors.body}</p>
                            )}
                            {reviewForm.errors.state && (
                                <p className="text-xs text-red-600 dark:text-red-400">{reviewForm.errors.state}</p>
                            )}
                            <div className="flex gap-2">
                                <SecondaryButton type="submit" disabled={reviewForm.processing}>
                                    Approve
                                </SecondaryButton>
                                <button
                                    type="button"
                                    disabled={reviewForm.processing}
                                    onClick={() => submitReview('changes_requested')}
                                    className="rounded-md border border-[#e3e3e0] px-3 py-1.5 text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                                >
                                    Request changes
                                </button>
                            </div>
                        </form>
                    )}

                    <section>
                        <h2 className="mb-2 text-sm font-medium">
                            {commits.length} commit{commits.length === 1 ? '' : 's'}
                        </h2>
                        <CommitTable commits={commits} owner={owner.username} repository={repository.name} />
                    </section>

                    <section>
                        <h2 className="mb-2 text-sm font-medium">
                            {changes.length} changed file{changes.length === 1 ? '' : 's'}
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
                    <section className="rounded-md border border-[#e3e3e0] p-4 dark:border-[#3E3E3A]">
                        <h2 className="mb-2 font-medium">Reviewers</h2>
                        {reviewers.length === 0 ? (
                            <p className="text-[#706f6c] dark:text-[#A1A09A]">No reviewers requested.</p>
                        ) : (
                            <ul className="space-y-1">
                                {reviewers.map((reviewer) => (
                                    <li
                                        key={reviewer.user.username}
                                        className="flex items-center justify-between gap-2"
                                    >
                                        <span>{reviewer.user.username}</span>
                                        {can_request_reviewers && (
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.delete(`${url}/reviewers/${reviewer.user.username}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                                className="text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                                            >
                                                Remove
                                            </button>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        )}
                        {can_request_reviewers && (
                            <form onSubmit={requestReviewer} className="mt-2 flex gap-2">
                                <input
                                    value={reviewerForm.data.username}
                                    onChange={(event) => reviewerForm.setData('username', event.target.value)}
                                    placeholder="username"
                                    className="w-full rounded-md border border-[#e3e3e0] bg-white px-2 py-1 text-sm dark:border-[#3E3E3A] dark:bg-[#161615]"
                                />
                                <button
                                    type="submit"
                                    disabled={reviewerForm.processing}
                                    className="rounded-md border border-[#e3e3e0] px-2 py-1 text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                                >
                                    Ask
                                </button>
                            </form>
                        )}
                        {reviewerForm.errors.username && (
                            <p className="mt-1 text-xs text-red-600">{reviewerForm.errors.username}</p>
                        )}
                    </section>

                    <section className="rounded-md border border-[#e3e3e0] p-4 dark:border-[#3E3E3A]">
                        <h2 className="mb-2 font-medium">Merge</h2>
                        {pull.state === 'merged' ? (
                            <p>This pull request was merged.</p>
                        ) : pull.state === 'closed' ? (
                            <p>This pull request is closed.</p>
                        ) : branch_missing ? (
                            <p className="text-amber-700 dark:text-amber-300">
                                The source or target branch no longer exists.
                            </p>
                        ) : mergeability === null ? (
                            <p className="text-[#706f6c] dark:text-[#A1A09A]">Nothing to compare.</p>
                        ) : (
                            <>
                                <p className="mb-2">
                                    Status: <strong>{mergeability.label}</strong>
                                </p>
                                {mergeability.conflicts.length > 0 && (
                                    <ul className="mb-2 list-disc pl-4 text-xs text-amber-800 dark:text-amber-200">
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
                            <p className="mt-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                Merged as{' '}
                                <Link href={`${base}/commit/${pull.merge_commit}`} className="font-mono underline">
                                    {pull.merge_commit.slice(0, 7)}
                                </Link>
                            </p>
                        )}

                        {pull.state === 'open' && required_approvals > 0 && (
                            <p className="mt-2 text-xs">
                                Approvals: {approvals} of {required_approvals} required.
                            </p>
                        )}
                        {pull.state === 'open' && restricted_merge && (
                            <p className="mt-2 text-xs text-amber-800 dark:text-amber-200">
                                Only administrators can merge into this branch.
                            </p>
                        )}
                        {changes_requested && pull.state === 'open' && (
                            <p className="mt-2 text-xs text-amber-800 dark:text-amber-200">
                                Changes were requested — address them or dismiss the review before merging.
                            </p>
                        )}
                        {pull.state === 'open' && required_checks.length > 0 && (
                            <p className="mt-2 text-xs">Required checks: {required_checks.join(', ')}</p>
                        )}
                        {pull.state === 'open' && failing_checks.length > 0 && (
                            <p className="mt-2 text-xs text-amber-800 dark:text-amber-200">
                                Not passing yet: {failing_checks.join(', ')}
                            </p>
                        )}
                        {commit_status && (
                            <div className="mt-2 text-xs">
                                <p>
                                    Status: <strong>{commit_status.state_label}</strong>
                                </p>
                                {commit_status.statuses.length > 0 && (
                                    <ul className="mt-1 list-disc pl-4">
                                        {commit_status.statuses.map((row) => (
                                            <li key={row.context}>
                                                <span className="font-mono">{row.context}</span>: {row.state_label}
                                                {row.description ? ` — ${row.description}` : ''}
                                                {row.target_url && (
                                                    <>
                                                        {' '}
                                                        <a href={row.target_url} className="underline">
                                                            details
                                                        </a>
                                                    </>
                                                )}
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </div>
                        )}

                        {can_merge && (
                            <form onSubmit={merge} className="mt-3 space-y-2">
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
                                {mergeErrors.merge && (
                                    <p className="text-xs text-red-600 dark:text-red-400">{mergeErrors.merge}</p>
                                )}
                                {mergeForm.errors.strategy && (
                                    <p className="text-xs text-red-600 dark:text-red-400">
                                        {mergeForm.errors.strategy}
                                    </p>
                                )}
                                <SecondaryButton type="submit" disabled={mergeForm.processing}>
                                    Merge pull request
                                </SecondaryButton>
                            </form>
                        )}
                    </section>

                    {(can_edit || can_admin) && (
                        <div className="flex flex-wrap gap-2">
                            {can_edit && (
                                <Link
                                    href={`${url}/edit`}
                                    className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                                >
                                    Edit
                                </Link>
                            )}
                            {can_edit && pull.state !== 'merged' && (
                                <button
                                    type="button"
                                    onClick={toggleState}
                                    className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                                >
                                    {pull.state === 'open' ? 'Close pull request' : 'Reopen pull request'}
                                </button>
                            )}
                        </div>
                    )}
                    {can_admin && pull.state !== 'merged' && (
                        <button
                            type="button"
                            onClick={removePull}
                            className="block text-xs text-[#706f6c] hover:text-red-600 dark:text-[#A1A09A]"
                        >
                            Delete pull request
                        </button>
                    )}
                </aside>
            </div>
        </AppLayout>
    );
}
