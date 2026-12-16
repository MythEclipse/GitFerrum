import { Link } from '@inertiajs/react';

import { ActivityItem, formatDateTime } from '../types';

/** A list of recent events across repositories, newest first. */
export default function ActivityFeed({ items }: { items: ActivityItem[] }) {
    if (items.length === 0) {
        return <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No recent activity.</p>;
    }

    return (
        <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
            {items.map((item) => (
                <li key={`${item.kind}-${item.url}-${item.at}`} className="flex flex-wrap items-center gap-2 px-4 py-2">
                    <span className="font-medium">{item.actor}</span>
                    <span className="text-[#706f6c] dark:text-[#A1A09A]">{item.action}</span>
                    <Link href={item.url} className="font-medium hover:underline">
                        {item.title}
                    </Link>
                    <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                        in {item.repository} · {formatDateTime(item.at)}
                    </span>
                </li>
            ))}
        </ul>
    );
}
