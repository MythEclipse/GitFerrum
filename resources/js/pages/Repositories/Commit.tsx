import { Head, Link } from '@inertiajs/react';

import DiffView from '../../components/DiffView';
import { Avatar, Card, buttonClass } from '../../components/Form';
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

            <Card className="mb-6 p-5">
                <h1 className="gf-page-title whitespace-pre-line">{commit.title}</h1>
                {commit.message.trim() !== commit.title.trim() && (
                    <pre className="mt-2 text-sm whitespace-pre-wrap text-muted">
                        {commit.message.split('\n').slice(1).join('\n').trim()}
                    </pre>
                )}
                <div className="mt-3 flex flex-wrap items-center gap-2 text-sm text-muted">
                    <Avatar name={commit.author.name} size="sm" />
                    <span className="font-medium text-ink">{commit.author.name}</span>
                    <span className="break-all">&lt;{commit.author.email}&gt;</span>
                    <span className="gf-tabular">· {formatDateTime(commit.author.time)}</span>
                    <span className="ml-auto font-mono break-all">{commit.id}</span>
                </div>
                {commit.parents.length > 0 && (
                    <div className="mt-3 flex flex-wrap gap-2 text-xs">
                        {commit.parents.map((parent) => (
                            <Link
                                key={parent}
                                href={`${base}/commit/${parent}`}
                                className={buttonClass('secondary', 'sm', 'font-mono')}
                            >
                                parent {parent.slice(0, 7)}
                            </Link>
                        ))}
                    </div>
                )}
            </Card>

            <h2 className="gf-section-title mb-3">
                <span className="gf-tabular">{changes.length}</span> changed file{changes.length === 1 ? '' : 's'}
            </h2>

            <DiffView changes={changes} />
        </AppLayout>
    );
}
