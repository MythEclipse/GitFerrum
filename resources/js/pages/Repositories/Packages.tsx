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

            <h1 className="mb-4 text-2xl font-semibold">Packages</h1>

            {packages.length === 0 ? (
                <div className="rounded-lg border border-dashed border-line px-4 py-8 text-center">
                    <p className="text-sm font-medium">No packages yet.</p>
                    <p className="mt-1 text-sm text-muted">Upload one with the API:</p>
                    <pre className="mx-auto mt-3 inline-block max-w-full overflow-x-auto rounded-md bg-sunken p-3 text-left font-mono text-xs">
                        {`curl -X PUT -H "Authorization: Bearer <token>" \\
  --data-binary @file \\
  ${typeof window !== 'undefined' ? window.location.origin : ''}/api/repositories/${owner.username}/${repository.name}/packages/<name>/<version>?filename=file.bin`}
                    </pre>
                </div>
            ) : (
                <div className="space-y-5">
                    {packages.map((pkg) => (
                        <section key={pkg.name} className="overflow-hidden rounded-lg border border-line bg-panel">
                            <h2 className="border-b border-line bg-sunken px-4 py-2 font-mono text-sm font-medium">
                                {pkg.name}
                            </h2>
                            <ul className="divide-y divide-line text-sm">
                                {pkg.versions.map((version) => (
                                    <li key={version.version} className="flex flex-wrap items-center gap-2 px-4 py-2">
                                        <span className="font-mono">{version.version}</span>
                                        <span className="text-xs text-muted">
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
            <p className="mt-6 text-xs text-muted">
                <code className="font-mono">GET {base}</code> ·<code className="ml-1 font-mono">/api</code> packages are
                served from the JSON API.
            </p>
        </AppLayout>
    );
}
