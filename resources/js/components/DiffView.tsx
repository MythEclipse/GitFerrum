import { router } from '@inertiajs/react';
import { useState } from 'react';

import { FileChange, InlineCommentView } from '../types';

const lineColors: Record<string, string> = {
    add: 'bg-ok-soft text-ok',
    delete: 'bg-danger-soft text-danger',
    context: '',
};

interface Props {
    changes: FileChange[];
    /** Inline review comments of the pull request, anchored by path and new-side line. */
    comments?: InlineCommentView[];
    /** Pull request base URL (`/{owner}/{repo}`); enables commenting when present. */
    base?: string;
    pullNumber?: number;
    signedIn?: boolean;
}

/** The unified diff of a commit or pull request, one panel per changed file. */
export default function DiffView({ changes, comments = [], base, pullNumber, signedIn = false }: Props) {
    const [openAt, setOpenAt] = useState<string | null>(null);
    const [draft, setDraft] = useState('');

    function submit(path: string, line: number) {
        if (!base || pullNumber === undefined || draft.trim() === '') return;
        router.post(
            `${base}/pulls/${pullNumber}/inline-comments`,
            { path, line, body: draft },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setOpenAt(null);
                    setDraft('');
                },
            },
        );
    }

    function remove(id: number) {
        if (!base || pullNumber === undefined) return;
        if (confirm('Delete this inline comment?')) {
            router.delete(`${base}/pulls/${pullNumber}/inline-comments/${id}`, { preserveScroll: true });
        }
    }

    function toggleResolved(comment: InlineCommentView) {
        if (!base || pullNumber === undefined) return;
        const url = `${base}/pulls/${pullNumber}/inline-comments/${comment.id}/resolve`;
        if (comment.resolved) {
            router.delete(url, { preserveScroll: true });
        } else {
            router.post(url, {}, { preserveScroll: true });
        }
    }

    if (changes.length === 0) {
        return <p className="text-sm text-muted">No changes.</p>;
    }

    return (
        <div className="space-y-4">
            {changes.map((change) => (
                <div
                    key={`${change.change}-${change.path}`}
                    className="overflow-hidden rounded-lg border border-line bg-panel"
                >
                    <div className="flex items-center justify-between gap-3 border-b border-line bg-sunken px-4 py-2 text-sm">
                        <span className="min-w-0 truncate font-mono text-ink">{change.path}</span>
                        <span className="shrink-0 font-mono text-xs text-muted tabular-nums">
                            {change.change} · +{change.additions} −{change.deletions}
                        </span>
                    </div>
                    {change.binary ? (
                        <p className="px-4 py-3 text-sm text-muted">Binary file differs.</p>
                    ) : change.hunks.length === 0 ? (
                        <p className="px-4 py-3 text-sm text-muted">No content changes.</p>
                    ) : (
                        <div className="overflow-x-auto">
                            {change.hunks.map((hunk, hunkIndex) => (
                                <div key={hunkIndex}>
                                    <div className="border-y border-line bg-sunken px-4 py-1 font-mono text-xs text-muted first:border-t-0">
                                        {hunk.header}
                                    </div>
                                    <pre className="text-xs leading-5">
                                        <code>
                                            {hunk.lines.map((line, lineIndex) => {
                                                const lineComments = comments.filter(
                                                    (comment) =>
                                                        comment.path === change.path && comment.line === line.new_line,
                                                );
                                                const key = `${change.path}:${line.new_line ?? ''}`;
                                                const canAnchor =
                                                    signedIn &&
                                                    base !== undefined &&
                                                    pullNumber !== undefined &&
                                                    line.new_line !== null;
                                                return (
                                                    <div key={lineIndex}>
                                                        <div className={`flex ${lineColors[line.kind]}`}>
                                                            <span className="w-9 shrink-0 pr-2 text-right text-muted select-none tabular-nums">
                                                                {line.old_line ?? ''}
                                                            </span>
                                                            <span className="w-9 shrink-0 pr-2 text-right text-muted select-none tabular-nums">
                                                                {line.new_line ?? ''}
                                                            </span>
                                                            <span className="w-4 shrink-0 select-none">
                                                                {line.kind === 'add'
                                                                    ? '+'
                                                                    : line.kind === 'delete'
                                                                      ? '−'
                                                                      : ' '}
                                                            </span>
                                                            <span className="pr-4 whitespace-pre">{line.content}</span>
                                                        </div>
                                                        {(lineComments.length > 0 || canAnchor) && (
                                                            <div className="space-y-1.5 border-y border-line bg-panel px-4 py-2 font-sans">
                                                                {lineComments.map((comment) => (
                                                                    <div
                                                                        key={comment.id}
                                                                        className={`text-xs ${comment.resolved ? 'opacity-60' : ''}`}
                                                                    >
                                                                        <div className="flex flex-wrap items-center gap-2 text-muted">
                                                                            <span className="font-medium text-ink">
                                                                                {comment.author.username}
                                                                            </span>
                                                                            <span>
                                                                                {comment.created_at.slice(0, 10)}
                                                                            </span>
                                                                            {comment.resolved && (
                                                                                <span className="rounded bg-ok-soft px-1 text-ok">
                                                                                    Resolved
                                                                                </span>
                                                                            )}
                                                                            {comment.can_resolve && (
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() =>
                                                                                        toggleResolved(comment)
                                                                                    }
                                                                                    className="hover:text-ok"
                                                                                >
                                                                                    {comment.resolved
                                                                                        ? 'Reopen'
                                                                                        : 'Resolve'}
                                                                                </button>
                                                                            )}
                                                                            {comment.can_delete && (
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() => remove(comment.id)}
                                                                                    className="hover:text-danger"
                                                                                >
                                                                                    Delete
                                                                                </button>
                                                                            )}
                                                                        </div>
                                                                        <div
                                                                            className="md max-w-none"
                                                                            dangerouslySetInnerHTML={{
                                                                                __html: comment.body_html,
                                                                            }}
                                                                        />
                                                                    </div>
                                                                ))}
                                                                {canAnchor &&
                                                                    (openAt === key ? (
                                                                        <div className="space-y-1.5">
                                                                            <textarea
                                                                                value={draft}
                                                                                onChange={(event) =>
                                                                                    setDraft(event.target.value)
                                                                                }
                                                                                rows={3}
                                                                                placeholder="Leave a comment on this line"
                                                                                className="w-full rounded-md border border-line bg-panel px-2.5 py-1.5 font-sans text-xs text-ink outline-none focus:border-accent"
                                                                            />
                                                                            <div className="flex gap-2">
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() =>
                                                                                        submit(
                                                                                            change.path,
                                                                                            line.new_line as number,
                                                                                        )
                                                                                    }
                                                                                    className="rounded-md bg-accent px-2.5 py-1 text-xs font-medium text-on-accent"
                                                                                >
                                                                                    Comment
                                                                                </button>
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() => {
                                                                                        setOpenAt(null);
                                                                                        setDraft('');
                                                                                    }}
                                                                                    className="text-xs text-muted"
                                                                                >
                                                                                    Cancel
                                                                                </button>
                                                                            </div>
                                                                        </div>
                                                                    ) : (
                                                                        <button
                                                                            type="button"
                                                                            onClick={() => {
                                                                                setOpenAt(key);
                                                                                setDraft('');
                                                                            }}
                                                                            className="text-xs text-muted hover:underline"
                                                                        >
                                                                            Comment on this line
                                                                        </button>
                                                                    ))}
                                                            </div>
                                                        )}
                                                    </div>
                                                );
                                            })}
                                        </code>
                                    </pre>
                                </div>
                            ))}
                        </div>
                    )}
                </div>
            ))}
        </div>
    );
}
