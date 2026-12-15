import { LabelChip } from '../types';

/** Black or white text, whichever reads better on the label's background. */
function contrastColor(hex: string): string {
    const value = parseInt(hex, 16);
    const [r, g, b] = [(value >> 16) & 255, (value >> 8) & 255, value & 255];
    return 0.299 * r + 0.587 * g + 0.114 * b > 150 ? '#1b1b18' : '#ffffff';
}

export default function LabelPill({ label }: { label: LabelChip }) {
    return (
        <span
            className="rounded-full px-2 py-0.5 text-xs font-medium"
            style={{ backgroundColor: `#${label.color}`, color: contrastColor(label.color) }}
        >
            {label.name}
        </span>
    );
}
