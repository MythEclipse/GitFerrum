import { Head } from '@inertiajs/react';

import RepositoryList from '../../components/RepositoryList';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    profile: Profile;
    repositories: Repository[];
}

export default function UserShow({ profile, repositories }: Props) {
    const { auth } = useShared<Props>();

    return (
        <AppLayout>
            <Head title={profile.username} />
            <div className="mb-8 flex items-start gap-4">
                <div className="flex h-16 w-16 shrink-0 items-center justify-center rounded-full bg-[#e3e3e0] text-xl font-semibold dark:bg-[#3E3E3A]">
                    {profile.name.slice(0, 1).toUpperCase()}
                </div>
                <div>
                    <h1 className="text-2xl font-semibold">{profile.name}</h1>
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        @{profile.username} · joined {formatDate(profile.created_at)}
                    </p>
                    {profile.bio && <p className="mt-2 text-sm whitespace-pre-line">{profile.bio}</p>}
                    {auth?.user?.username === profile.username && (
                        <a href="/settings" className="mt-2 inline-block text-sm underline">
                            Edit profile
                        </a>
                    )}
                </div>
            </div>
            <h2 className="mb-3 text-lg font-medium">Repositories</h2>
            <RepositoryList repositories={repositories} owner={profile.username} />
        </AppLayout>
    );
}
