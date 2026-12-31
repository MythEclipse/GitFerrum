import { Head } from '@inertiajs/react';

import { EmptyState, PageHeader, buttonClass } from '../../components/Form';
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

            <PageHeader eyebrow="Packages" title="Packages" />

            {packages.length === 0 ? (
                <EmptyState
                    title="No packages yet."
                    description="Upload one with the API:"
                    action={
                        <pre className="mx-auto inline-block max-w-full overflow-x-auto rounded-md border border-line bg-code-bg p-3 text-left font-mono text-xs text-ink">
                            {`curl -X PUT -H "Authorization: Bearer <token>" \\
  --data-binary @file \\
  ${typeof window !== 'undefined' ? window.location.origin : ''}/api/repositories/${owner.username}/${repository.name}/packages/<name>/<version>?filename=file.bin`}
                        </pre>
                    }
                />
            ) : (
                <div className="space-y-5">
                    {packages.map((pkg) => (
                        <section key={pkg.name} className="gf-card overflow-hidden">
                            <h2 className="border-b border-line bg-sunken px-4 py-2 font-mono text-sm font-medium">
                                {pkg.name}
                            </h2>
                            <ul className="divide-y divide-line text-sm">
                                {pkg.versions.map((version) => (
                                    <li
                                        key={version.version}
                                        className="flex min-h-10 flex-wrap items-center gap-2 px-4 py-2 transition-colors hover:bg-panel-hover"
                                    >
                                        <span className="gf-tabular font-mono">{version.version}</span>
                                        <span className="text-xs text-muted">
                                            {version.filename} ·{' '}
                                            <span className="gf-tabular">{version.size_bytes} bytes</span> · sha256{' '}
                                            <span className="font-mono">{version.sha256.slice(0, 12)}</span>
                                        </span>
                                        <a
                                            href={`/api/repositories/${owner.username}/${repository.name}/packages/${pkg.name}/${version.version}`}
                                            className={buttonClass('secondary', 'sm', 'ml-auto')}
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
                <code className="rounded bg-code-bg px-1 font-mono">GET {base}</code> ·
                <code className="ml-1 rounded bg-code-bg px-1 font-mono">/api</code> packages are served from the JSON
                API.
            </p>
        </AppLayout>
    );
}
