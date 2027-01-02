import { Head, Link } from '@inertiajs/react';

import ActivityFeed from '../components/ActivityFeed';
import { Card, PageHeader, buttonClass } from '../components/Form';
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
            <PageHeader
                eyebrow="Your workspace"
                title="Your repositories"
                actions={
                    <Link href="/repositories/create" className={buttonClass('primary')}>
                        New repository
                    </Link>
                }
            />

            <div className="grid items-start gap-8 xl:grid-cols-[minmax(0,1fr)_24rem]">
                <section aria-labelledby="repositories-heading" className="min-w-0 space-y-3">
                    <div className="flex flex-wrap items-baseline justify-between gap-2">
                        <h2 id="repositories-heading" className="gf-section-title">
                            Repositories
                        </h2>
                        <span className="gf-eyebrow gf-tabular">
                            {repositories.length} {repositories.length === 1 ? 'repository' : 'repositories'}
                        </span>
                    </div>
                    <RepositoryList repositories={repositories} owner={username} />
                </section>

                <section aria-labelledby="activity-heading" className="min-w-0">
                    <div className="mb-3 flex flex-wrap items-baseline justify-between gap-2">
                        <h2 id="activity-heading" className="gf-section-title">
                            Recent activity
                        </h2>
                        <span className="text-xs text-faint">across your repositories</span>
                    </div>
                    <Card className="p-4 sm:p-5">
                        <ActivityFeed items={activity} />
                    </Card>
                </section>
            </div>
        </AppLayout>
    );
}
