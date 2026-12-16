import { router } from '@inertiajs/react';
import { useState } from 'react';

import { FileChange, InlineCommentView } from '../types';

const lineColors: Record<string, string> = {
    add: 'bg-emerald-50 text-emerald-900 dark:bg-emerald-950 dark:text-emerald-200',
    delete: 'bg-red-50 text-red-900 dark:bg-red-950 dark:text-red-200',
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

/** The unified diff of a commit or pull request, one card per changed file. */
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
        return <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No changes.</p>;
    }

    return (
        <div className="space-y-5">
            {changes.map((change) => (
                <div
                    key={`${change.change}-${change.path}`}
                    className="overflow-hidden rounded-lg border border-[#e3e3e0] dark:border-[#3E3E3A]"
                >
                    <div className="flex items-center justify-between gap-3 border-b border-[#e3e3e0] bg-[#FAFAF9] px-4 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#1f1f1e]">
                        <span className="truncate font-mono">{change.path}</span>
                        <span className="shrink-0 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            {change.change} · +{change.additions} −{change.deletions}
                        </span>
                    </div>
                    {change.binary ? (
                        <p className="px-4 py-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">Binary file differs.</p>
                    ) : change.hunks.length === 0 ? (
                        <p className="px-4 py-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">No content changes.</p>
                    ) : (
                        <div className="overflow-x-auto">
                            {change.hunks.map((hunk, hunkIndex) => (
                                <div key={hunkIndex}>
                                    <div className="bg-[#f1f1ef] px-4 py-1 font-mono text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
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
                                                            <span className="w-10 shrink-0 pr-2 text-right text-[#706f6c] select-none dark:text-[#A1A09A]">
                                                                {line.old_line ?? ''}
                                                            </span>
                                                            <span className="w-10 shrink-0 pr-2 text-right text-[#706f6c] select-none dark:text-[#A1A09A]">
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
                                                            <div className="space-y-1 border-y border-[#e3e3e0] bg-white px-4 py-2 dark:border-[#3E3E3A] dark:bg-[#161615]">
                                                                {lineComments.map((comment) => (
                                                                    <div
                                                                        key={comment.id}
                                                                        className={`text-xs ${comment.resolved ? 'opacity-60' : ''}`}
                                                                    >
                                                                        <div className="flex items-center gap-2 text-[#706f6c] dark:text-[#A1A09A]">
                                                                            <span className="font-medium text-[#1b1b18] dark:text-[#EDEDEC]">
                                                                                {comment.author.username}
                                                                            </span>
                                                                            <span>
                                                                                {comment.created_at.slice(0, 10)}
                                                                            </span>
                                                                            {comment.resolved && (
                                                                                <span className="rounded bg-emerald-100 px-1 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-200">
                                                                                    Resolved
                                                                                </span>
                                                                            )}
                                                                            {comment.can_resolve && (
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() =>
                                                                                        toggleResolved(comment)
                                                                                    }
                                                                                    className="hover:text-emerald-700"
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
                                                                                    className="hover:text-red-600"
                                                                                >
                                                                                    Delete
                                                                                </button>
                                                                            )}
                                                                        </div>
                                                                        <div
                                                                            className="prose prose-sm max-w-none dark:prose-invert"
                                                                            dangerouslySetInnerHTML={{
                                                                                __html: comment.body_html,
                                                                            }}
                                                                        />
                                                                    </div>
                                                                ))}
                                                                {canAnchor &&
                                                                    (openAt === key ? (
                                                                        <div className="space-y-1">
                                                                            <textarea
                                                                                value={draft}
                                                                                onChange={(event) =>
                                                                                    setDraft(event.target.value)
                                                                                }
                                                                                rows={3}
                                                                                placeholder="Leave a comment on this line"
                                                                                className="w-full rounded-md border border-[#e3e3e0] bg-white px-2 py-1 font-sans text-xs dark:border-[#3E3E3A] dark:bg-[#161615]"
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
                                                                                    className="rounded-md bg-[#1b1b18] px-2 py-1 text-xs text-white dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
                                                                                >
                                                                                    Comment
                                                                                </button>
                                                                                <button
                                                                                    type="button"
                                                                                    onClick={() => {
                                                                                        setOpenAt(null);
                                                                                        setDraft('');
                                                                                    }}
                                                                                    className="text-xs text-[#706f6c] dark:text-[#A1A09A]"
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
                                                                            className="text-xs text-[#706f6c] hover:underline dark:text-[#A1A09A]"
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
