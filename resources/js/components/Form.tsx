import { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, TextareaHTMLAttributes } from 'react';

export const inputClass =
    'w-full min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink placeholder:text-faint outline-none transition-colors focus:border-accent focus:ring-2 focus:ring-accent/20 disabled:cursor-not-allowed disabled:bg-sunken disabled:text-muted';

export function Field({
    label,
    error,
    children,
    hint,
}: {
    label: string;
    error?: string;
    children: ReactNode;
    hint?: string;
}) {
    return (
        <label className="block">
            <span className="mb-1.5 block text-sm font-medium text-ink">{label}</span>
            {children}
            {hint && <span className="mt-1.5 block text-xs text-muted">{hint}</span>}
            {error && (
                <span className="mt-1.5 block text-xs font-medium text-danger" role="alert">
                    {error}
                </span>
            )}
        </label>
    );
}

export function Input({ className, ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={`${inputClass} ${className ?? ''}`} />;
}

export function Textarea({ className, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea {...props} className={`${inputClass} ${className ?? ''}`} />;
}

const primaryButton =
    'inline-flex min-h-10 items-center justify-center gap-2 rounded-md bg-accent px-4 py-2 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover active:translate-y-px disabled:pointer-events-none disabled:opacity-50';

const secondaryButton =
    'inline-flex min-h-10 items-center justify-center gap-2 rounded-md border border-line bg-panel px-4 py-2 text-sm font-medium text-ink transition-colors hover:border-line-strong hover:bg-sunken active:translate-y-px disabled:pointer-events-none disabled:opacity-50';

export function SubmitButton({ children, ...props }: ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button {...props} className={primaryButton}>
            {children}
        </button>
    );
}

export function SecondaryButton({ children, ...props }: ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button {...props} className={secondaryButton}>
            {children}
        </button>
    );
}

export function Alert({ tone = 'error', children }: { tone?: 'error' | 'info'; children: ReactNode }) {
    const colors = tone === 'error' ? 'border-danger/40 bg-danger-soft text-danger' : 'border-line bg-panel text-muted';

    return (
        <div role={tone === 'error' ? 'alert' : undefined} className={`rounded-md border px-4 py-3 text-sm ${colors}`}>
            {children}
        </div>
    );
}

/** Small count/status chip. `tone` picks the semantic token family. */
export function Badge({
    tone = 'neutral',
    children,
}: {
    tone?: 'neutral' | 'ok' | 'warn' | 'danger' | 'info' | 'accent';
    children: ReactNode;
}) {
    const tones: Record<string, string> = {
        neutral: 'border-line bg-sunken text-muted',
        ok: 'border-ok/30 bg-ok-soft text-ok',
        warn: 'border-warn/30 bg-warn-soft text-warn',
        danger: 'border-danger/30 bg-danger-soft text-danger',
        info: 'border-info/30 bg-info-soft text-info',
        accent: 'border-accent/30 bg-accent-soft text-accent',
    };

    return (
        <span
            className={`inline-flex shrink-0 items-center rounded-full border px-2 py-0.5 text-xs font-medium ${tones[tone]}`}
        >
            {children}
        </span>
    );
}
