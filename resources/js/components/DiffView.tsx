import { actions } from '../support/actions';
import { useState } from 'react';

import { FileChange, InlineCommentView } from '../types';
import { ActionButton, Avatar, Badge, buttonClass, inputClass } from './Form';

const lineColors: Record<string, string> = {
    add: 'gf-diff-add',
    delete: 'gf-diff-del',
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
        return actions.post(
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
            return actions.delete(`${base}/pulls/${pullNumber}/inline-comments/${id}`, { preserveScroll: true });
        }
    }

    function toggleResolved(comment: InlineCommentView) {
        if (!base || pullNumber === undefined) return;
        const url = `${base}/pulls/${pullNumber}/inline-comments/${comment.id}/resolve`;
        if (comment.resolved) {
            return actions.delete(url, { preserveScroll: true });
        } else {
            return actions.post(url, {}, { preserveScroll: true });
        }
    }

    if (changes.length === 0) {
        return <p className="text-sm text-muted">No changes.</p>;
    }

    return (
        <div className="space-y-4">
            {changes.map((change) => (
                <div key={`${change.change}-${change.path}`} className="gf-card">
                    <div className="sticky top-14 z-10 flex flex-wrap items-center justify-between gap-x-3 gap-y-1.5 rounded-t-lg border-b border-line bg-sunken px-4 py-2 text-sm">
                        <span title={change.path} className="min-w-0 truncate font-mono text-ink">
                            {change.path}
                        </span>
                        <span className="flex shrink-0 items-center gap-1.5">
                            <span className="font-mono text-xs text-muted">{change.change}</span>
                            <span className="gf-diff-add inline-flex items-center rounded px-1.5 py-0.5 font-mono text-xs tabular-nums">
                                +{change.additions}
                            </span>
                            <span className="gf-diff-del inline-flex items-center rounded px-1.5 py-0.5 font-mono text-xs tabular-nums">
                                −{change.deletions}
                            </span>
                        </span>
                    </div>
                    {change.binary ? (
                        <p className="px-4 py-3 text-sm text-muted">Binary file differs.</p>
                    ) : change.hunks.length === 0 ? (
                        <p className="px-4 py-3 text-sm text-muted">No content changes.</p>
                    ) : (
                        <div className="overflow-x-auto rounded-b-lg">
                            {change.hunks.map((hunk, hunkIndex) => (
                                <div key={hunkIndex}>
                                    <div className="gf-diff-hunk border-y border-line px-4 py-1.5 font-mono text-xs leading-5 first:border-t-0">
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
                                                        <div className={`flex min-w-max ${lineColors[line.kind]}`}>
                                                            <span className="w-10 shrink-0 border-r border-line/60 bg-panel/50 px-2 text-right text-xs text-muted select-none tabular-nums">
                                                                {line.old_line ?? ''}
                                                            </span>
                                                            <span className="w-10 shrink-0 border-r border-line/60 bg-panel/50 px-2 text-right text-xs text-muted select-none tabular-nums">
                                                                {line.new_line ?? ''}
                                                            </span>
                                                            <span className="w-5 shrink-0 text-center select-none">
                                                                {line.kind === 'add'
                                                                    ? '+'
                                                                    : line.kind === 'delete'
                                                                      ? '−'
                                                                      : ' '}
                                                            </span>
                                                            <span className="pr-4 whitespace-pre">{line.content}</span>
                                                        </div>
                                                        {(lineComments.length > 0 || canAnchor) && (
                                                            <div className="space-y-2 border-y border-line bg-panel px-4 py-3 font-sans">
                                                                {lineComments.map((comment) => (
                                                                    <div
                                                                        key={comment.id}
                                                                        className={`rounded-md border border-line bg-ground/40 px-3 py-2.5 text-xs ${
                                                                            comment.resolved ? 'opacity-60' : ''
                                                                        }`}
                                                                    >
                                                                        <div className="mb-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-muted">
                                                                            <Avatar
                                                                                name={comment.author.name}
                                                                                src={comment.author.avatar_url}
                                                                                size="sm"
                                                                            />
                                                                            <span className="font-medium text-ink">
                                                                                {comment.author.username}
                                                                            </span>
                                                                            <span className="gf-tabular">
                                                                                {comment.created_at.slice(0, 10)}
                                                                            </span>
                                                                            {comment.resolved && (
                                                                                <Badge tone="ok">Resolved</Badge>
                                                                            )}
                                                                            <span className="ml-auto flex flex-wrap items-center gap-1">
                                                                                {comment.can_resolve && (
                                                                                    <ActionButton
                                                                                        type="button"
                                                                                        onClick={() =>
                                                                                            toggleResolved(comment)
                                                                                        }
                                                                                        className={buttonClass(
                                                                                            'ghost',
                                                                                            'sm',
                                                                                        )}
                                                                                    >
                                                                                        {comment.resolved
                                                                                            ? 'Reopen'
                                                                                            : 'Resolve'}
                                                                                    </ActionButton>
                                                                                )}
                                                                                {comment.can_delete && (
                                                                                    <ActionButton
                                                                                        type="button"
                                                                                        onClick={() =>
                                                                                            remove(comment.id)
                                                                                        }
                                                                                        className={buttonClass(
                                                                                            'danger',
                                                                                            'sm',
                                                                                        )}
                                                                                    >
                                                                                        Delete
                                                                                    </ActionButton>
                                                                                )}
                                                                            </span>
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
                                                                        <div className="space-y-2">
                                                                            <textarea
                                                                                aria-label="Line comment"
                                                                                value={draft}
                                                                                onChange={(event) =>
                                                                                    setDraft(event.target.value)
                                                                                }
                                                                                rows={3}
                                                                                placeholder="Leave a comment on this line"
                                                                                className={inputClass}
                                                                            />
                                                                            <div className="flex flex-wrap gap-2">
                                                                                <ActionButton
                                                                                    type="button"
                                                                                    onClick={() =>
                                                                                        submit(
                                                                                            change.path,
                                                                                            line.new_line as number,
                                                                                        )
                                                                                    }
                                                                                    className={buttonClass(
                                                                                        'primary',
                                                                                        'sm',
                                                                                    )}
                                                                                >
                                                                                    Comment
                                                                                </ActionButton>
                                                                                <ActionButton
                                                                                    type="button"
                                                                                    onClick={() => {
                                                                                        setOpenAt(null);
                                                                                        setDraft('');
                                                                                    }}
                                                                                    className={buttonClass(
                                                                                        'ghost',
                                                                                        'sm',
                                                                                    )}
                                                                                >
                                                                                    Cancel
                                                                                </ActionButton>
                                                                            </div>
                                                                        </div>
                                                                    ) : (
                                                                        <ActionButton
                                                                            type="button"
                                                                            onClick={() => {
                                                                                setOpenAt(key);
                                                                                setDraft('');
                                                                            }}
                                                                            className={buttonClass('ghost', 'sm')}
                                                                        >
                                                                            Comment on this line
                                                                        </ActionButton>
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
