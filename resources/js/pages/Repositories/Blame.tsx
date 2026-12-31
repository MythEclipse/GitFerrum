import { Head, Link } from '@inertiajs/react';

import { buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { BlameLine, Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    reference: string;
    path: string;
    lines: BlameLine[];
    can_admin: boolean;
}

export default function RepositoryBlame({ repository, owner, reference, path, lines, can_admin }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    let previousCommit = '';

    return (
        <AppLayout wide>
            <Head title={`Blame · ${path}`} />
            <RepoHeader owner={owner.username} repository={repository} active="code" canAdmin={can_admin} />

            <div className="gf-card overflow-hidden">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-sunken/50 px-4 py-2 text-sm">
                    <span title={path} className="min-w-0 truncate font-mono text-ink">
                        {path}
                    </span>
                    <span className="flex shrink-0 items-center gap-3 text-xs text-muted">
                        <span className="gf-tabular">
                            {lines.length} {lines.length === 1 ? 'line' : 'lines'}
                        </span>
                        <Link href={`${base}/tree/${reference}/${path}`} className={buttonClass('secondary', 'sm')}>
                            View file
                        </Link>
                    </span>
                </div>
                <div className="overflow-x-auto bg-code-bg">
                    <table className="w-full text-xs">
                        <tbody>
                            {lines.map((line, index) => {
                                const first = line.commit !== previousCommit;
                                previousCommit = line.commit;
                                return (
                                    <tr key={index} className="border-b border-line last:border-0">
                                        <td className="w-12 px-3 py-1 text-right align-top font-mono text-muted select-none gf-tabular">
                                            {line.line}
                                        </td>
                                        <td className="w-56 px-2 py-1 align-top whitespace-nowrap text-muted">
                                            {first && (
                                                <>
                                                    <span className="text-ink">{line.author}</span>{' '}
                                                    <Link
                                                        href={`${base}/commit/${line.commit}`}
                                                        className="font-mono hover:text-ink hover:underline"
                                                    >
                                                        {line.short_id}
                                                    </Link>
                                                </>
                                            )}
                                        </td>
                                        <td className="px-3 py-1 align-top">
                                            <pre className="font-mono whitespace-pre">{line.content}</pre>
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            </div>
        </AppLayout>
    );
}
