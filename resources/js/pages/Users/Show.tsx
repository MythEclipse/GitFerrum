import { Head, Link, router } from '@inertiajs/react';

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
                {profile.avatar_url ? (
                    <img
                        src={profile.avatar_url}
                        alt=""
                        className="size-16 shrink-0 rounded-full border border-line object-cover"
                    />
                ) : (
                    <div className="grid size-16 shrink-0 place-items-center rounded-full bg-sunken text-xl font-semibold text-muted">
                        {profile.name.slice(0, 1).toUpperCase()}
                    </div>
                )}
                <div className="min-w-0 flex-1">
                    <h1 className="text-2xl font-semibold break-words">{profile.name}</h1>
                    <p className="mt-0.5 text-sm text-muted">
                        @{profile.username} · joined {formatDate(profile.created_at)}
                    </p>
                    {profile.bio && <p className="mt-3 text-sm whitespace-pre-line text-pretty">{profile.bio}</p>}
                    <div className="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 text-sm">
                        <span className="text-muted">
                            <span className="font-medium text-ink tabular-nums">{followers}</span>{' '}
                            {followers === 1 ? 'follower' : 'followers'}
                        </span>
                        <span className="text-muted">
                            <span className="font-medium text-ink tabular-nums">{following}</span> following
                        </span>
                        {can_follow && (
                            <button
                                type="button"
                                onClick={() =>
                                    is_following
                                        ? router.delete(`/users/${profile.username}/follow`, { preserveScroll: true })
                                        : router.post(`/users/${profile.username}/follow`, {}, { preserveScroll: true })
                                }
                                className="inline-flex min-h-9 items-center rounded-md border border-line bg-panel px-3 text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                            >
                                {is_following ? 'Unfollow' : 'Follow'}
                            </button>
                        )}
                        {auth?.user?.username === profile.username && (
                            <Link
                                href="/settings"
                                className="inline-flex min-h-9 items-center text-sm font-medium text-accent hover:underline"
                            >
                                Edit profile
                            </Link>
                        )}
                    </div>
                </div>
            </div>
            <h2 className="mb-3 text-lg font-semibold">Repositories</h2>
            <RepositoryList repositories={repositories} owner={profile.username} />

            <h2 className="mt-10 mb-3 text-lg font-semibold">Activity</h2>
            <ActivityFeed items={activity} />
        </AppLayout>
    );
}
