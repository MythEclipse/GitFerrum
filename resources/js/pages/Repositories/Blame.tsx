import { Head, Link } from '@inertiajs/react';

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

            <div className="mb-3 flex items-center justify-between text-sm">
                <span className="font-mono">{path}</span>
                <Link href={`${base}/tree/${reference}/${path}`} className="hover:underline">
                    View file
                </Link>
            </div>

            <div className="overflow-x-auto rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                <table className="w-full text-xs">
                    <tbody>
                        {lines.map((line, index) => {
                            const first = line.commit !== previousCommit;
                            previousCommit = line.commit;
                            return (
                                <tr
                                    key={index}
                                    className="border-b border-[#f1f1ef] last:border-0 dark:border-[#2a2a28]"
                                >
                                    <td className="w-20 px-2 py-0.5 align-top font-mono text-[#706f6c] select-none dark:text-[#A1A09A]">
                                        {line.line}
                                    </td>
                                    <td className="w-56 px-2 py-0.5 align-top whitespace-nowrap text-[#706f6c] dark:text-[#A1A09A]">
                                        {first && (
                                            <>
                                                <span className="text-[#1b1b18] dark:text-[#EDEDEC]">
                                                    {line.author}
                                                </span>{' '}
                                                <Link
                                                    href={`${base}/commit/${line.commit}`}
                                                    className="font-mono hover:underline"
                                                >
                                                    {line.short_id}
                                                </Link>
                                            </>
                                        )}
                                    </td>
                                    <td className="px-2 py-0.5 align-top">
                                        <pre className="whitespace-pre">{line.content}</pre>
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
