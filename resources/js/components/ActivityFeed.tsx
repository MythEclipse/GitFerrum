import { Link } from '@inertiajs/react';

import { ActivityItem, formatDateTime } from '../types';
import { Avatar } from './Form';

/** A list of recent events across repositories, newest first. */
export default function ActivityFeed({ items }: { items: ActivityItem[] }) {
    if (items.length === 0) {
        return <p className="py-2 text-center text-sm text-muted">No recent activity.</p>;
    }

    return (
        <ol className="space-y-2 border-l border-line">
            {items.map((item) => (
                <li key={`${item.kind}-${item.url}-${item.at}`} className="relative pl-8 text-sm">
                    <Avatar name={item.actor} size="sm" className="absolute top-1.5 -left-3.5" />
                    <div className="rounded-md border border-line/80 bg-ground/40 px-3 py-2 transition-colors hover:bg-panel-hover">
                        <div className="flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5">
                            <span className="font-medium text-ink">{item.actor}</span>
                            <span className="text-muted">{item.action}</span>
                            <Link
                                href={item.url}
                                className="font-medium break-words text-ink hover:text-accent hover:underline"
                            >
                                {item.title}
                            </Link>
                        </div>
                        <p className="mt-0.5 text-xs text-faint">
                            in <span className="font-mono">{item.repository}</span> ·{' '}
                            <span className="gf-tabular">{formatDateTime(item.at)}</span>
                        </p>
                    </div>
                </li>
            ))}
        </ol>
    );
}
