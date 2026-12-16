import { FileChange } from '../types';

const lineColors: Record<string, string> = {
    add: 'bg-emerald-50 text-emerald-900 dark:bg-emerald-950 dark:text-emerald-200',
    delete: 'bg-red-50 text-red-900 dark:bg-red-950 dark:text-red-200',
    context: '',
};

/** The unified diff of a commit or pull request, one card per changed file. */
export default function DiffView({ changes }: { changes: FileChange[] }) {
    if (changes.length === 0) {
        return <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No changes.</p>;
    }

    return (
        <div className="space-y-5">
            {changes.map((change) => (
                <div
                    key={`${change.change}-${change.path}`}
                    className="overflow-hidden rounded-lg border border-[#e3e3e0] dark:border-[#3E3E3A]"
                >
                    <div className="flex items-center justify-between gap-3 border-b border-[#e3e3e0] bg-[#FAFAF9] px-4 py-2 text-sm dark:border-[#3E3E3A] dark:bg-[#1f1f1e]">
                        <span className="truncate font-mono">{change.path}</span>
                        <span className="shrink-0 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            {change.change} · +{change.additions} −{change.deletions}
                        </span>
                    </div>
                    {change.binary ? (
                        <p className="px-4 py-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">Binary file differs.</p>
                    ) : change.hunks.length === 0 ? (
                        <p className="px-4 py-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">No content changes.</p>
                    ) : (
                        <div className="overflow-x-auto">
                            {change.hunks.map((hunk, hunkIndex) => (
                                <div key={hunkIndex}>
                                    <div className="bg-[#f1f1ef] px-4 py-1 font-mono text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                                        {hunk.header}
                                    </div>
                                    <pre className="text-xs leading-5">
                                        <code>
                                            {hunk.lines.map((line, lineIndex) => (
                                                <div key={lineIndex} className={`flex ${lineColors[line.kind]}`}>
                                                    <span className="w-10 shrink-0 pr-2 text-right text-[#706f6c] select-none dark:text-[#A1A09A]">
                                                        {line.old_line ?? ''}
                                                    </span>
                                                    <span className="w-10 shrink-0 pr-2 text-right text-[#706f6c] select-none dark:text-[#A1A09A]">
                                                        {line.new_line ?? ''}
                                                    </span>
                                                    <span className="w-4 shrink-0 select-none">
                                                        {line.kind === 'add' ? '+' : line.kind === 'delete' ? '−' : ' '}
                                                    </span>
                                                    <span className="pr-4 whitespace-pre">{line.content}</span>
                                                </div>
                                            ))}
                                        </code>
                                    </pre>
                                </div>
                            ))}
                        </div>
                    )}
                </div>
            ))}
        </div>
    );
}
