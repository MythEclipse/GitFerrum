import { Head, Link } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Commit, FileChange, Profile, Repository, SharedProps, formatDateTime, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    commit: Commit;
    changes: FileChange[];
    can_admin: boolean;
}

const lineColors: Record<string, string> = {
    add: 'bg-emerald-50 text-emerald-900 dark:bg-emerald-950 dark:text-emerald-200',
    delete: 'bg-red-50 text-red-900 dark:bg-red-950 dark:text-red-200',
    context: '',
};

export default function RepositoryCommit({ repository, owner, commit, changes, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`${commit.short_id} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="commits" canAdmin={can_admin} />

            <div className="mb-6 rounded-lg border border-[#e3e3e0] bg-white p-5 dark:border-[#3E3E3A] dark:bg-[#161615]">
                <h1 className="text-lg font-semibold whitespace-pre-line">{commit.title}</h1>
                {commit.message.trim() !== commit.title.trim() && (
                    <pre className="mt-2 text-sm whitespace-pre-wrap text-[#706f6c] dark:text-[#A1A09A]">
                        {commit.message.split('\n').slice(1).join('\n').trim()}
                    </pre>
                )}
                <div className="mt-3 flex flex-wrap items-center gap-2 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    <span className="font-medium text-[#1b1b18] dark:text-[#EDEDEC]">{commit.author.name}</span>
                    <span>&lt;{commit.author.email}&gt;</span>
                    <span>· {formatDateTime(commit.author.time)}</span>
                    <span className="ml-auto font-mono">{commit.id}</span>
                </div>
                {commit.parents.length > 0 && (
                    <div className="mt-2 flex flex-wrap gap-2 text-xs">
                        {commit.parents.map((parent) => (
                            <Link
                                key={parent}
                                href={`${base}/commit/${parent}`}
                                className="rounded border border-[#e3e3e0] px-2 py-0.5 font-mono hover:underline dark:border-[#3E3E3A]"
                            >
                                parent {parent.slice(0, 7)}
                            </Link>
                        ))}
                    </div>
                )}
            </div>

            <h2 className="mb-2 text-sm font-medium">
                {changes.length} changed file{changes.length === 1 ? '' : 's'}
            </h2>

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
                                                {hunk.lines.map((line, lineIndex) => (
                                                    <div key={lineIndex} className={`flex ${lineColors[line.kind]}`}>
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
                                                ))}
                                            </code>
                                        </pre>
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>
                ))}
            </div>
        </AppLayout>
    );
}
