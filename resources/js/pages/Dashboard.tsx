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
            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Your repositories</h1>
                <Link
                    href="/repositories/create"
                    className="rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                >
                    New repository
                </Link>
            </div>
            <RepositoryList repositories={repositories} owner={username} />

            <h2 className="mt-8 mb-3 text-lg font-medium">Recent activity</h2>
            <ActivityFeed items={activity} />
        </AppLayout>
    );
}
