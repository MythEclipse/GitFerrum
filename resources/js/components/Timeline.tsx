import { TimelineEntry, formatDateTime } from '../types';

/** A compact activity timeline for an issue or pull request, oldest first. */
export default function Timeline({ entries }: { entries: TimelineEntry[] }) {
    if (entries.length === 0) return null;

    return (
        <section className="mt-6">
            <h2 className="mb-3 text-sm font-semibold">Timeline</h2>
            <ol className="space-y-4 border-l border-line pl-5">
                {entries.map((entry, index) => (
                    <li key={`${entry.kind}-${entry.at}-${index}`} className="relative text-sm">
                        <span
                            aria-hidden
                            className="absolute top-1.5 -left-[1.6rem] size-2 rounded-full border border-line-strong bg-ground"
                        />
                        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                            <span className="font-medium">{entry.actor?.username ?? 'system'}</span>
                            <span className="text-muted">{entry.summary}</span>
                            {entry.reference && (
                                <span className="rounded bg-sunken px-1.5 font-mono text-xs">{entry.reference}</span>
                            )}
                            <span className="text-xs text-faint">{formatDateTime(entry.at)}</span>
                        </div>
                        {entry.body_html && (
                            <div className="md mt-2 max-w-none" dangerouslySetInnerHTML={{ __html: entry.body_html }} />
                        )}
                    </li>
                ))}
            </ol>
        </section>
    );
}
