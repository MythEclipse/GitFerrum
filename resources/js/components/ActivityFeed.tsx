import { Link } from '@inertiajs/react';

import { ActivityItem, formatDateTime } from '../types';

/** A list of recent events across repositories, newest first. */
export default function ActivityFeed({ items }: { items: ActivityItem[] }) {
    if (items.length === 0) {
        return <p className="text-sm text-muted">No recent activity.</p>;
    }

    return (
        <ol className="relative space-y-0 border-l border-line pl-5">
            {items.map((item) => (
                <li key={`${item.kind}-${item.url}-${item.at}`} className="relative py-2 text-sm first:pt-0 last:pb-0">
                    <span
                        aria-hidden
                        className="absolute top-[1.05rem] -left-[1.6rem] size-2 rounded-full border border-line bg-ground first:top-[0.3rem]"
                    />
                    <div className="flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5">
                        <span className="font-medium text-ink">{item.actor}</span>
                        <span className="text-muted">{item.action}</span>
                        <Link href={item.url} className="font-medium text-ink hover:text-accent hover:underline">
                            {item.title}
                        </Link>
                    </div>
                    <p className="mt-0.5 text-xs text-faint">
                        in <span className="font-mono">{item.repository}</span> · {formatDateTime(item.at)}
                    </p>
                </li>
            ))}
        </ol>
    );
}
