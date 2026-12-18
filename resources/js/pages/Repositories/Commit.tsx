import { Head, Link } from '@inertiajs/react';

import DiffView from '../../components/DiffView';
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

export default function RepositoryCommit({ repository, owner, commit, changes, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`${commit.short_id} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="commits" canAdmin={can_admin} />

            <div className="mb-6 rounded-lg border border-line bg-panel p-5">
                <h1 className="text-lg font-semibold whitespace-pre-line">{commit.title}</h1>
                {commit.message.trim() !== commit.title.trim() && (
                    <pre className="mt-2 text-sm whitespace-pre-wrap text-muted">
                        {commit.message.split('\n').slice(1).join('\n').trim()}
                    </pre>
                )}
                <div className="mt-3 flex flex-wrap items-center gap-2 text-sm text-muted">
                    <span className="font-medium text-ink">{commit.author.name}</span>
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
                                className="rounded border border-line px-2 py-0.5 font-mono hover:underline"
                            >
                                parent {parent.slice(0, 7)}
                            </Link>
                        ))}
                    </div>
                )}
            </div>

            <h2 className="mb-2 text-sm font-semibold">
                {changes.length} changed file{changes.length === 1 ? '' : 's'}
            </h2>

            <DiffView changes={changes} />
        </AppLayout>
    );
}
