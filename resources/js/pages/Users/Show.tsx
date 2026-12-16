import { Head, router } from '@inertiajs/react';

import ActivityFeed from '../../components/ActivityFeed';
import RepositoryList from '../../components/RepositoryList';
import AppLayout from '../../layouts/AppLayout';
import { ActivityItem, Profile, Repository, SharedProps, formatDate, useShared } from '../../types';

interface Props extends SharedProps {
    profile: Profile;
    repositories: Repository[];
    followers: number;
    following: number;
    is_following: boolean;
    can_follow: boolean;
    activity: ActivityItem[];
}

export default function UserShow({
    profile,
    repositories,
    followers,
    following,
    is_following,
    can_follow,
    activity,
}: Props) {
    const { auth } = useShared<Props>();

    return (
        <AppLayout>
            <Head title={profile.username} />
            <div className="mb-8 flex items-start gap-4">
                <div className="flex h-16 w-16 shrink-0 items-center justify-center rounded-full bg-[#e3e3e0] text-xl font-semibold dark:bg-[#3E3E3A]">
                    {profile.name.slice(0, 1).toUpperCase()}
                </div>
                <div>
                    {profile.avatar_url ? (
                        <img
                            src={profile.avatar_url}
                            alt=""
                            className="mb-2 h-16 w-16 rounded-full border border-[#e3e3e0] object-cover dark:border-[#3E3E3A]"
                        />
                    ) : (
                        <div className="mb-2 flex h-16 w-16 items-center justify-center rounded-full bg-[#e3e3e0] text-xl font-semibold dark:bg-[#3E3E3A]">
                            {profile.name.slice(0, 1).toUpperCase()}
                        </div>
                    )}
                    <h1 className="text-2xl font-semibold">{profile.name}</h1>
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        @{profile.username} · joined {formatDate(profile.created_at)}
                    </p>
                    {profile.bio && <p className="mt-2 text-sm whitespace-pre-line">{profile.bio}</p>}
                    <p className="mt-2 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        {followers} {followers === 1 ? 'follower' : 'followers'} · following {following}
                    </p>
                    {can_follow && (
                        <button
                            type="button"
                            onClick={() =>
                                is_following
                                    ? router.delete(`/users/${profile.username}/follow`, { preserveScroll: true })
                                    : router.post(`/users/${profile.username}/follow`, {}, { preserveScroll: true })
                            }
                            className="mt-2 rounded-md border border-[#e3e3e0] px-3 py-1.5 text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                        >
                            {is_following ? 'Unfollow' : 'Follow'}
                        </button>
                    )}
                    {auth?.user?.username === profile.username && (
                        <a href="/settings" className="mt-2 inline-block text-sm underline">
                            Edit profile
                        </a>
                    )}
                </div>
            </div>
            <h2 className="mb-3 text-lg font-medium">Repositories</h2>
            <RepositoryList repositories={repositories} owner={profile.username} />

            <h2 className="mt-8 mb-3 text-lg font-medium">Activity</h2>
            <ActivityFeed items={activity} />
        </AppLayout>
    );
}
