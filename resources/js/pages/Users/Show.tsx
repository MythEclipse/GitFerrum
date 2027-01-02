import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import ActivityFeed from '../../components/ActivityFeed';
import { ActionButton, Avatar, Card, EmptyState, buttonClass } from '../../components/Form';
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
            <Card className="p-5 sm:p-6">
                <div className="flex flex-col gap-4 sm:flex-row sm:items-start">
                    <Avatar name={profile.name} src={profile.avatar_url} size="lg" />
                    <div className="min-w-0 flex-1">
                        <p className="gf-eyebrow">Profile</p>
                        <h1 className="gf-page-title mt-1.5 break-words">{profile.name}</h1>
                        <p className="mt-1 text-sm text-muted">
                            @{profile.username} · joined {formatDate(profile.created_at)}
                        </p>
                        {profile.bio && (
                            <p className="mt-4 max-w-2xl text-sm whitespace-pre-line text-pretty text-ink">
                                {profile.bio}
                            </p>
                        )}
                        <dl className="mt-5 flex flex-wrap gap-x-8 gap-y-3 border-t border-line pt-4">
                            <div>
                                <dt className="gf-eyebrow">Followers</dt>
                                <dd className="mt-0.5 text-lg font-semibold tabular-nums">{followers}</dd>
                            </div>
                            <div>
                                <dt className="gf-eyebrow">Following</dt>
                                <dd className="mt-0.5 text-lg font-semibold tabular-nums">{following}</dd>
                            </div>
                        </dl>
                        <div className="mt-4 flex flex-wrap items-center gap-2 empty:mt-0 empty:hidden">
                            {can_follow && (
                                <ActionButton
                                    type="button"
                                    onClick={() =>
                                        is_following
                                            ? actions.delete(`/users/${profile.username}/follow`, {
                                                  preserveScroll: true,
                                              })
                                            : actions.post(
                                                  `/users/${profile.username}/follow`,
                                                  {},
                                                  { preserveScroll: true },
                                              )
                                    }
                                    className={buttonClass('secondary')}
                                >
                                    {is_following ? 'Unfollow' : 'Follow'}
                                </ActionButton>
                            )}
                            {auth?.user?.username === profile.username && (
                                <Link href="/settings" className={buttonClass('secondary')}>
                                    Edit profile
                                </Link>
                            )}
                        </div>
                    </div>
                </div>
            </Card>

            <section aria-labelledby="repositories-heading" className="mt-10 space-y-3">
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                    <h2 id="repositories-heading" className="gf-section-title">
                        Repositories
                    </h2>
                    <span className="gf-eyebrow gf-tabular">
                        {repositories.length} {repositories.length === 1 ? 'repository' : 'repositories'}
                    </span>
                </div>
                {repositories.length === 0 ? (
                    <EmptyState
                        title="No repositories yet"
                        description={`${profile.name} has not created any repositories yet.`}
                        icon={
                            <svg
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="1.5"
                                className="size-7"
                            >
                                <path d="M5 4.5h11a2 2 0 0 1 2 2v13H7a2 2 0 0 1-2-2v-13Z" strokeLinejoin="round" />
                                <path d="M5 16.5a2 2 0 0 1 2-2h11" strokeLinecap="round" />
                            </svg>
                        }
                    />
                ) : (
                    <RepositoryList repositories={repositories} owner={profile.username} />
                )}
            </section>

            <section aria-labelledby="activity-heading" className="mt-10">
                <h2 id="activity-heading" className="gf-section-title mb-3">
                    Activity
                </h2>
                {activity.length === 0 ? (
                    <EmptyState
                        title="No recent activity"
                        description={`Recent work in ${profile.username}'s repositories will show up here.`}
                    />
                ) : (
                    <Card className="p-4 sm:p-5">
                        <ActivityFeed items={activity} />
                    </Card>
                )}
            </section>
        </AppLayout>
    );
}
