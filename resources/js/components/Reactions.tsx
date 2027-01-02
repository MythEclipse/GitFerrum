import { ActionSelect, ActionButton } from './Form';
import { actions } from '../support/actions';

import { ReactionChip } from '../types';

const EMOJI: Record<string, string> = {
    '+1': '👍',
    '-1': '👎',
    laugh: '😄',
    hooray: '🎉',
    confused: '😕',
    heart: '❤️',
    rocket: '🚀',
    eyes: '👀',
};

interface Props {
    base: string;
    target: 'issue' | 'issue_comment' | 'pull_request' | 'pull_request_comment';
    targetId: number;
    chips: ReactionChip[];
    signedIn: boolean;
}

/** Existing reactions as toggle buttons, plus a picker for signed-in users. */
export default function Reactions({ base, target, targetId, chips, signedIn }: Props) {
    function toggle(reaction: string) {
        return actions.post(`${base}/reactions`, { target, target_id: targetId, reaction }, { preserveScroll: true });
    }

    return (
        <div className="mt-2 flex flex-wrap items-center gap-1.5 text-sm">
            {chips.map((chip) => (
                <ActionButton
                    key={chip.reaction}
                    type="button"
                    disabled={!signedIn}
                    onClick={() => toggle(chip.reaction)}
                    aria-pressed={chip.reacted}
                    aria-label={`${chip.reaction} reaction: ${chip.count}`}
                    title={chip.reacted ? 'Remove your reaction' : 'Add this reaction'}
                    className={`inline-flex min-h-10 items-center gap-1.5 rounded-full border px-3 text-sm transition-colors disabled:cursor-not-allowed disabled:opacity-60 ${
                        chip.reacted
                            ? 'border-accent bg-accent-soft font-medium text-accent'
                            : 'border-line bg-panel text-ink hover:border-line-strong hover:bg-panel-hover'
                    }`}
                >
                    <span aria-hidden="true">{EMOJI[chip.reaction] ?? chip.reaction}</span>
                    <span className="gf-tabular">{chip.count}</span>
                </ActionButton>
            ))}
            {signedIn && (
                <ActionSelect
                    pendingLabel="Updating reaction…"
                    value=""
                    aria-label="Add a reaction"
                    onChange={(event) => {
                        if (event.target.value) return toggle(event.target.value);
                    }}
                    className="min-h-10 rounded-full border border-line bg-panel px-3 text-sm text-muted outline-none transition-[border-color,box-shadow,background-color] duration-150 hover:border-line-strong hover:text-ink focus:border-accent focus:ring-2 focus:ring-accent-ring"
                >
                    <option value="">+</option>
                    {Object.entries(EMOJI)
                        .filter(([name]) => !chips.some((chip) => chip.reaction === name))
                        .map(([name, emoji]) => (
                            <option key={name} value={name}>
                                {emoji}
                            </option>
                        ))}
                </ActionSelect>
            )}
        </div>
    );
}
