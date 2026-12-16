import { Head } from '@inertiajs/react';

import ReleaseForm from '../../components/ReleaseForm';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, ReleaseFields, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    release: ReleaseFields;
    tags: string[];
}

export default function ReleaseEdit({ repository, owner, release, tags }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`Edit release · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="releases" />
            <h1 className="mb-4 text-lg font-medium">Edit release</h1>
            <ReleaseForm
                action={`${base}/releases/${release.id}`}
                method="patch"
                submitLabel="Save changes"
                cancelHref={`${base}/releases/${release.id}`}
                tags={tags}
                initial={release}
            />
        </AppLayout>
    );
}
