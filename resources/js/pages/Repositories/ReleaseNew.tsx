import { Head } from '@inertiajs/react';

import ReleaseForm from '../../components/ReleaseForm';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    tags: string[];
}

export default function ReleaseNew({ repository, owner, tags }: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;

    return (
        <AppLayout wide>
            <Head title={`New release · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="releases" />
            <h1 className="mb-4 text-lg font-medium">New release</h1>
            <ReleaseForm
                action={`${base}/releases`}
                method="post"
                submitLabel="Publish release"
                cancelHref={`${base}/releases`}
                tags={tags}
            />
        </AppLayout>
    );
}
