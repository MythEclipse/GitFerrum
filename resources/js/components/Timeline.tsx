import { TimelineEntry, formatDateTime } from '../types';

/** A compact activity timeline for an issue or pull request, oldest first. */
export default function Timeline({ entries }: { entries: TimelineEntry[] }) {
    if (entries.length === 0) return null;

    return (
        <section className="mt-6">
            <h2 className="mb-2 text-sm font-medium text-[#706f6c] dark:text-[#A1A09A]">Timeline</h2>
            <ol className="space-y-3 border-l border-[#e3e3e0] pl-4 dark:border-[#3E3E3A]">
                {entries.map((entry, index) => (
                    <li key={`${entry.kind}-${entry.at}-${index}`} className="text-sm">
                        <div className="flex flex-wrap items-center gap-2">
                            <span className="font-medium">{entry.actor?.username ?? 'system'}</span>
                            <span>{entry.summary}</span>
                            {entry.reference && (
                                <span className="rounded bg-[#f1f1ef] px-1.5 font-mono text-xs dark:bg-[#262625]">
                                    {entry.reference}
                                </span>
                            )}
                            <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                {formatDateTime(entry.at)}
                            </span>
                        </div>
                        {entry.body_html && (
                            <div
                                className="prose prose-sm mt-1 max-w-none dark:prose-invert"
                                dangerouslySetInnerHTML={{ __html: entry.body_html }}
                            />
                        )}
                    </li>
                ))}
            </ol>
        </section>
    );
}
