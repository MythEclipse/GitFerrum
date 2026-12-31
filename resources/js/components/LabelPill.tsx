import { LabelChip } from '../types';

/** Black or white text, whichever reads better on the label's background. */
function contrastColor(hex: string): string {
    const value = parseInt(hex, 16);
    const [r, g, b] = [(value >> 16) & 255, (value >> 8) & 255, value & 255];
    return 0.299 * r + 0.587 * g + 0.114 * b > 150 ? '#16150f' : '#ffffff';
}

export default function LabelPill({ label }: { label: LabelChip }) {
    return (
        <span
            className="inline-flex max-w-full items-center rounded-full px-2.5 py-0.5 text-xs leading-5 font-medium ring-1 ring-black/10 ring-inset dark:ring-white/15"
            style={{ backgroundColor: `#${label.color}`, color: contrastColor(label.color) }}
        >
            <span className="truncate">{label.name}</span>
        </span>
    );
}
