import { Head, Link } from '@inertiajs/react';

import ActivityFeed from '../components/ActivityFeed';
import RepositoryList from '../components/RepositoryList';
import AppLayout from '../layouts/AppLayout';
import { ActivityItem, Repository, SharedProps, useShared } from '../types';

interface Props extends SharedProps {
    repositories: Repository[];
    activity: ActivityItem[];
}

export default function Dashboard({ repositories, activity }: Props) {
    const { auth } = useShared<Props>();
    const username = auth?.user?.username ?? '';

    return (
        <AppLayout>
            <Head title="Dashboard" />
            <div className="mb-6 flex flex-wrap items-end justify-between gap-3">
                <div>
                    <p className="text-xs font-medium tracking-wide text-faint uppercase">Your workspace</p>
                    <h1 className="mt-1 text-2xl font-semibold text-balance">Your repositories</h1>
                </div>
                <Link
                    href="/repositories/create"
                    className="inline-flex min-h-10 items-center rounded-md bg-accent px-4 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                >
                    New repository
                </Link>
            </div>

            <RepositoryList repositories={repositories} owner={username} />

            <div className="mt-10 flex items-baseline justify-between gap-3">
                <h2 className="text-lg font-semibold">Recent activity</h2>
                <span className="text-xs text-faint">across your repositories</span>
            </div>
            <div className="mt-3">
                <ActivityFeed items={activity} />
            </div>
        </AppLayout>
    );
}
