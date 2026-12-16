import { router } from '@inertiajs/react';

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
        router.post(`${base}/reactions`, { target, target_id: targetId, reaction }, { preserveScroll: true });
    }

    return (
        <div className="mt-2 flex flex-wrap items-center gap-1 text-sm">
            {chips.map((chip) => (
                <button
                    key={chip.reaction}
                    type="button"
                    disabled={!signedIn}
                    onClick={() => toggle(chip.reaction)}
                    title={chip.reacted ? 'Remove your reaction' : 'Add this reaction'}
                    className={
                        chip.reacted
                            ? 'rounded-full border border-[#1b1b18] bg-[#f1f1ef] px-2 py-0.5 dark:border-[#EDEDEC] dark:bg-[#262625]'
                            : 'rounded-full border border-[#e3e3e0] px-2 py-0.5 hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]'
                    }
                >
                    {EMOJI[chip.reaction] ?? chip.reaction} {chip.count}
                </button>
            ))}
            {signedIn && (
                <select
                    value=""
                    aria-label="Add a reaction"
                    onChange={(event) => {
                        if (event.target.value) toggle(event.target.value);
                    }}
                    className="rounded-full border border-[#e3e3e0] bg-white px-1.5 py-0.5 dark:border-[#3E3E3A] dark:bg-[#161615]"
                >
                    <option value="">+</option>
                    {Object.entries(EMOJI)
                        .filter(([name]) => !chips.some((chip) => chip.reaction === name))
                        .map(([name, emoji]) => (
                            <option key={name} value={name}>
                                {emoji}
                            </option>
                        ))}
                </select>
            )}
        </div>
    );
}
