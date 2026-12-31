import { TimelineEntry, formatDateTime } from '../types';
import { Avatar, Badge } from './Form';

/** A compact activity timeline for an issue or pull request, oldest first. */
export default function Timeline({ entries }: { entries: TimelineEntry[] }) {
    if (entries.length === 0) return null;

    return (
        <section className="mt-6">
            <h2 className="gf-eyebrow mb-3">Timeline</h2>
            <ol className="space-y-3 border-l border-line">
                {entries.map((entry, index) => (
                    <li key={`${entry.kind}-${entry.at}-${index}`} className="relative pl-8 text-sm">
                        {entry.actor ? (
                            <Avatar
                                name={entry.actor.name || entry.actor.username}
                                src={entry.actor.avatar_url}
                                size="sm"
                                className="absolute top-0 -left-3.5"
                            />
                        ) : (
                            <span
                                aria-hidden="true"
                                className="absolute top-3 -left-[5px] size-2.5 rounded-full border border-line-strong bg-ground"
                            />
                        )}
                        <div className="gf-card px-3.5 py-2.5">
                            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                                <span className="font-medium text-ink">{entry.actor?.username ?? 'system'}</span>
                                <span className="text-muted">{entry.summary}</span>
                                {entry.reference && <Badge mono>{entry.reference}</Badge>}
                                <span className="gf-tabular text-xs text-faint">{formatDateTime(entry.at)}</span>
                            </div>
                            {entry.body_html && (
                                <div
                                    className="md mt-2 max-w-none"
                                    dangerouslySetInnerHTML={{ __html: entry.body_html }}
                                />
                            )}
                        </div>
                    </li>
                ))}
            </ol>
        </section>
    );
}
