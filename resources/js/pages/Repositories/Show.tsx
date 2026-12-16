import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import CommitTable from '../../components/CommitTable';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, Snapshot, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    snapshot: Snapshot;
    can_admin: boolean;
    can_write: boolean;
    clone_path: string;
    stars: number;
    starred: boolean;
    watching: boolean;
    topics: string[];
    forked_from: { owner: Profile; name: string; url: string } | null;
}

export default function RepositoryShow({
    repository,
    owner,
    snapshot,
    can_admin,
    clone_path,
    stars,
    starred,
    watching,
    topics,
    forked_from,
}: Props) {
    const { auth } = useShared<Props>();
    const forkForm = useForm({});
    // `invalid!(name => ...)` reports conflicts under `name`, which isn't a field of this form.
    const forkErrors = forkForm.errors as Record<string, string | undefined>;
    const [copied, setCopied] = useState(false);
    const origin = typeof window !== 'undefined' ? window.location.origin : '';
    const cloneUrl = `${origin}${clone_path}`;
    const branch = snapshot.default_branch;

    async function copy() {
        try {
            await navigator.clipboard.writeText(cloneUrl);
            setCopied(true);
            setTimeout(() => setCopied(false), 1500);
        } catch {
            setCopied(false);
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="code" canAdmin={can_admin} />

            <div className="mb-4 flex flex-wrap items-center gap-2 text-sm">
                <button
                    type="button"
                    onClick={() =>
                        starred
                            ? router.delete(`/${owner.username}/${repository.name}/star`, { preserveScroll: true })
                            : router.post(`/${owner.username}/${repository.name}/star`, {}, { preserveScroll: true })
                    }
                    className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                >
                    {starred ? 'Starred' : 'Star'} · {stars}
                </button>
                <button
                    type="button"
                    onClick={() =>
                        watching
                            ? router.delete(`/${owner.username}/${repository.name}/watch`, { preserveScroll: true })
                            : router.post(`/${owner.username}/${repository.name}/watch`, {}, { preserveScroll: true })
                    }
                    className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                >
                    {watching ? 'Unwatch' : 'Watch'}
                </button>
                {auth.user && (
                    <button
                        type="button"
                        disabled={forkForm.processing}
                        onClick={() =>
                            forkForm.post(`/${owner.username}/${repository.name}/fork`, { preserveScroll: true })
                        }
                        className="rounded-md border border-[#e3e3e0] px-3 py-1.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                    >
                        Fork
                    </button>
                )}
                {forkErrors.name && <span className="text-xs text-red-600 dark:text-red-400">{forkErrors.name}</span>}
            </div>

            {forked_from && (
                <p className="mb-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Forked from{' '}
                    <Link href={forked_from.url} className="underline">
                        {forked_from.owner.username}/{forked_from.name}
                    </Link>
                </p>
            )}

            {topics.length > 0 && (
                <div className="mb-4 flex flex-wrap gap-1.5">
                    {topics.map((topic) => (
                        <span key={topic} className="rounded-full bg-[#f1f1ef] px-2 py-0.5 text-xs dark:bg-[#262625]">
                            {topic}
                        </span>
                    ))}
                </div>
            )}

            <div className="mb-6 rounded-lg border border-[#e3e3e0] bg-white p-4 dark:border-[#3E3E3A] dark:bg-[#161615]">
                <div className="mb-1 text-xs font-medium text-[#706f6c] uppercase dark:text-[#A1A09A]">Clone</div>
                <div className="flex items-center gap-2">
                    <code className="min-w-0 flex-1 truncate rounded border border-[#e3e3e0] bg-[#FAFAF9] px-3 py-2 font-mono text-xs dark:border-[#3E3E3A] dark:bg-[#0f0f0e]">
                        {cloneUrl}
                    </code>
                    <button
                        type="button"
                        onClick={copy}
                        className="shrink-0 rounded-md border border-[#e3e3e0] px-3 py-2 text-xs font-medium hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                    >
                        {copied ? 'Copied' : 'Copy'}
                    </button>
                </div>
                <p className="mt-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    Push and fetch over HTTP with your username and a personal access token as the password.{' '}
                    <Link href="/settings/tokens" className="underline">
                        Create a token
                    </Link>
                    .
                </p>
            </div>

            {snapshot.head === null ? (
                <div className="rounded-lg border border-dashed border-[#e3e3e0] p-8 text-center text-sm text-[#706f6c] dark:border-[#3E3E3A] dark:text-[#A1A09A]">
                    <p className="mb-3 font-medium text-[#1b1b18] dark:text-[#EDEDEC]">This repository is empty.</p>
                    <pre className="mx-auto inline-block rounded bg-[#f1f1ef] px-4 py-3 text-left text-xs dark:bg-[#1f1f1e]">{`git init
git add .
git commit -m "Initial commit"
git branch -M ${branch}
git remote add origin ${cloneUrl}
git push -u origin ${branch}`}</pre>
                </div>
            ) : (
                <>
                    <div className="mb-6 flex items-center justify-between gap-2 text-sm">
                        <Link
                            href={`/${owner.username}/${repository.name}/tree/${branch}`}
                            className="rounded-md border border-[#e3e3e0] px-3 py-1.5 font-medium hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                        >
                            Browse files · {branch}
                        </Link>
                        <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            {snapshot.branches.length} branch{snapshot.branches.length === 1 ? '' : 'es'} ·{' '}
                            {snapshot.tags.length} tag{snapshot.tags.length === 1 ? '' : 's'}
                        </span>
                    </div>

                    <h2 className="mb-2 text-sm font-medium">Latest commits</h2>
                    <CommitTable commits={snapshot.commits} owner={owner.username} repository={repository.name} />

                    {snapshot.readme && (
                        <div className="mt-6 rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3E3A] dark:bg-[#161615]">
                            <div className="md" dangerouslySetInnerHTML={{ __html: snapshot.readme }} />
                        </div>
                    )}
                </>
            )}
        </AppLayout>
    );
}
