import { Head } from '@inertiajs/react';

import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { PackagePayload, Profile, Repository, SharedProps } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    packages: PackagePayload[];
    can_admin: boolean;
}

export default function Packages({ repository, owner, packages }: Props) {
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Packages · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="packages" />

            <h1 className="mb-4 text-lg font-medium">Packages</h1>

            {packages.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    No packages yet. Upload one with{' '}
                    <code className="font-mono">
                        curl -X PUT -H &quot;Authorization: Bearer &lt;token&gt;&quot; --data-binary @file
                        /api/repositories/{owner.username}/{repository.name}
                        /packages/&lt;name&gt;/&lt;version&gt;?filename=file.bin
                    </code>
                    .
                </p>
            ) : (
                <div className="space-y-5">
                    {packages.map((pkg) => (
                        <section
                            key={pkg.name}
                            className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]"
                        >
                            <h2 className="border-b border-[#e3e3e0] bg-[#FAFAF9] px-4 py-2 font-mono text-sm font-medium dark:border-[#3E3E3A] dark:bg-[#1f1f1e]">
                                {pkg.name}
                            </h2>
                            <ul className="divide-y divide-[#e3e3e0] text-sm dark:divide-[#3E3E3A]">
                                {pkg.versions.map((version) => (
                                    <li key={version.version} className="flex flex-wrap items-center gap-2 px-4 py-2">
                                        <span className="font-mono">{version.version}</span>
                                        <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                            {version.filename} · {version.size_bytes} bytes · sha256{' '}
                                            <span className="font-mono">{version.sha256.slice(0, 12)}</span>
                                        </span>
                                        <a
                                            href={`/api/repositories/${owner.username}/${repository.name}/packages/${pkg.name}/${version.version}`}
                                            className="ml-auto text-xs underline"
                                        >
                                            Download
                                        </a>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    ))}
                </div>
            )}
            <p className="mt-6 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                <code className="font-mono">GET {base}</code> ·<code className="ml-1 font-mono">/api</code> packages are
                served from the JSON API.
            </p>
        </AppLayout>
    );
}
