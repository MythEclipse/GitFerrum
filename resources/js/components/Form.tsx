import {
    ButtonHTMLAttributes,
    ChangeEvent,
    MouseEvent,
    SelectHTMLAttributes,
    useState,
    InputHTMLAttributes,
    ReactNode,
    TextareaHTMLAttributes,
    useEffect,
    useId,
    useRef,
} from 'react';
import { Spinner } from './Loading';

export const inputClass =
    'w-full min-h-10 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink placeholder:text-faint outline-none transition-[border-color,box-shadow,background-color] duration-150 hover:border-line-strong focus:border-accent focus:ring-2 focus:ring-accent-ring aria-invalid:border-danger aria-invalid:focus:ring-danger/25 disabled:cursor-not-allowed disabled:bg-sunken disabled:text-muted';

export type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost';
export type ButtonSize = 'sm' | 'md';

const buttonBase =
    'inline-flex min-h-10 items-center justify-center gap-2 rounded-md font-medium transition-[background-color,border-color,color,box-shadow] duration-150 active:translate-y-px disabled:pointer-events-none disabled:opacity-50 aria-busy:opacity-75';

const buttonVariants: Record<ButtonVariant, string> = {
    primary: 'bg-accent text-on-accent hover:bg-accent-hover',
    secondary: 'border border-line bg-panel text-ink hover:border-line-strong hover:bg-panel-hover',
    danger: 'border border-danger/40 bg-danger-soft text-danger hover:bg-danger hover:text-on-accent',
    ghost: 'text-muted hover:bg-panel-hover hover:text-ink',
};

const buttonSizes: Record<ButtonSize, string> = {
    sm: 'px-3 py-1.5 text-xs',
    md: 'px-4 py-2 text-sm',
};

export function buttonClass(variant: ButtonVariant = 'primary', size: ButtonSize = 'md', className = '') {
    return `${buttonBase} ${buttonVariants[variant]} ${buttonSizes[size]} ${className}`.trim();
}

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & { loading?: boolean };

function usePendingAction() {
    const [pending, setPending] = useState(false);
    const [error, setError] = useState('');
    const locked = useRef(false);
    const mounted = useRef(true);

    useEffect(() => {
        mounted.current = true;
        return () => {
            mounted.current = false;
        };
    }, []);

    async function run(callback: () => void | Promise<unknown>) {
        if (locked.current) return;
        locked.current = true;
        setError('');
        try {
            const result = callback();
            if (result instanceof Promise) {
                setPending(true);
                await result;
            }
        } catch {
            if (mounted.current) setError('Unable to complete this action. Please try again.');
        } finally {
            locked.current = false;
            if (mounted.current) setPending(false);
        }
    }

    return { pending, error, run };
}

export function ActionButton({
    children,
    loading = false,
    variant,
    disabled,
    onClick,
    type,
    className,
    ...props
}: Omit<ButtonProps, 'onClick'> & {
    variant?: ButtonVariant;
    onClick?: (event: MouseEvent<HTMLButtonElement>) => void | Promise<unknown>;
}) {
    const { pending, error, run } = usePendingAction();
    const busy = loading || pending || props['aria-busy'] === true || props['aria-busy'] === 'true';
    return (
        <>
            <button
                {...props}
                type={type}
                disabled={disabled || busy}
                aria-busy={busy || undefined}
                className={`${variant ? buttonClass(variant, 'md', className) : (className ?? '')} disabled:cursor-not-allowed disabled:opacity-60`}
                onClick={
                    onClick
                        ? (event) => {
                              if (busy) {
                                  event.preventDefault();
                                  return;
                              }
                              void run(() => onClick(event));
                          }
                        : undefined
                }
            >
                {busy && (
                    <>
                        <Spinner /> <span className="sr-only">Processing… </span>
                    </>
                )}
                {children}
            </button>
            {error && (
                <span role="alert" className="text-xs text-danger">
                    {error}
                </span>
            )}
        </>
    );
}

export function ActionSelect({
    onChange,
    disabled,
    pendingLabel = 'Saving…',
    ...props
}: Omit<SelectHTMLAttributes<HTMLSelectElement>, 'onChange'> & {
    pendingLabel?: string;
    onChange: (event: ChangeEvent<HTMLSelectElement>) => void | Promise<unknown>;
}) {
    const { pending, error, run } = usePendingAction();
    return (
        <span className="inline-flex max-w-full min-w-0 flex-wrap items-center gap-2">
            <select
                {...props}
                disabled={disabled || pending}
                aria-busy={pending || undefined}
                onChange={(event) => {
                    void run(() => onChange(event));
                }}
            />
            <span role="status" className="inline-flex items-center gap-1 text-xs text-muted">
                {pending && (
                    <>
                        <Spinner />
                        <span>{pendingLabel}</span>
                    </>
                )}
            </span>
            {error && (
                <span role="alert" className="text-xs text-danger">
                    {error}
                </span>
            )}
        </span>
    );
}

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
    const id = useId();
    const hintId = `${id}-hint`;
    const errorId = `${id}-error`;
    const rootRef = useRef<HTMLLabelElement>(null);

    useEffect(() => {
        const control = rootRef.current?.querySelector<HTMLElement>('input, textarea, select');
        if (!control) return;

        const existing = (control.getAttribute('aria-describedby') ?? '').split(/\s+/).filter(Boolean);
        const ids = [hint ? hintId : null, error ? errorId : null].filter((value): value is string => Boolean(value));
        const describedBy = [...existing.filter((value) => value !== hintId && value !== errorId), ...ids];

        if (describedBy.length) control.setAttribute('aria-describedby', describedBy.join(' '));
        else control.removeAttribute('aria-describedby');

        if (error) control.setAttribute('aria-invalid', 'true');
        else control.removeAttribute('aria-invalid');

        return () => {
            const current = (control.getAttribute('aria-describedby') ?? '').split(/\s+/).filter(Boolean);
            const remaining = current.filter((value) => value !== hintId && value !== errorId);
            if (remaining.length) control.setAttribute('aria-describedby', remaining.join(' '));
            else control.removeAttribute('aria-describedby');
            control.removeAttribute('aria-invalid');
        };
    }, [hint, error, hintId, errorId]);

    return (
        <label ref={rootRef} className="block">
            <span className="mb-1.5 block text-sm font-medium text-ink">{label}</span>
            {children}
            {hint && (
                <span id={hintId} className="mt-1.5 block text-xs text-muted">
                    {hint}
                </span>
            )}
            {error && (
                <span
                    id={errorId}
                    role="alert"
                    className="mt-1.5 flex items-start gap-1.5 text-xs font-medium text-danger"
                >
                    <svg
                        aria-hidden="true"
                        viewBox="0 0 16 16"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.6"
                        className="mt-px size-3.5 shrink-0"
                    >
                        <circle cx="8" cy="8" r="6.25" />
                        <path d="M8 4.75v3.5M8 11.25h.01" strokeLinecap="round" />
                    </svg>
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

export function SubmitButton({ children, ...props }: ButtonProps) {
    return (
        <ActionButton variant="primary" {...props}>
            {children}
        </ActionButton>
    );
}

export function SecondaryButton({ children, ...props }: ButtonProps) {
    return (
        <ActionButton variant="secondary" {...props}>
            {children}
        </ActionButton>
    );
}

export function DangerButton({ children, ...props }: ButtonProps) {
    return (
        <ActionButton variant="danger" {...props}>
            {children}
        </ActionButton>
    );
}

export function GhostButton({ children, ...props }: ButtonProps) {
    return (
        <ActionButton variant="ghost" {...props}>
            {children}
        </ActionButton>
    );
}

export type AlertTone = 'error' | 'info' | 'success' | 'warn';

const alertTones: Record<AlertTone, string> = {
    error: 'border-danger/40 bg-danger-soft text-danger',
    info: 'border-info/40 bg-info-soft text-info',
    success: 'border-ok/40 bg-ok-soft text-ok',
    warn: 'border-warn/40 bg-warn-soft text-warn',
};

function AlertIcon({ tone }: { tone: AlertTone }) {
    const paths: Record<AlertTone, ReactNode> = {
        error: (
            <>
                <circle cx="10" cy="10" r="7.5" />
                <path d="M10 6.5v4M10 13.5h.01" strokeLinecap="round" />
            </>
        ),
        info: (
            <>
                <circle cx="10" cy="10" r="7.5" />
                <path d="M10 9v4.5M10 6.2h.01" strokeLinecap="round" />
            </>
        ),
        success: (
            <>
                <circle cx="10" cy="10" r="7.5" />
                <path d="m6.5 10.2 2.4 2.4 4.6-4.8" strokeLinecap="round" strokeLinejoin="round" />
            </>
        ),
        warn: (
            <>
                <path d="M10 2.8 17.9 16.7H2.1L10 2.8Z" strokeLinejoin="round" />
                <path d="M10 8v3.4M10 14h.01" strokeLinecap="round" />
            </>
        ),
    };

    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            className="mt-0.5 size-4 shrink-0"
        >
            {paths[tone]}
        </svg>
    );
}

export function Alert({ tone = 'error', children }: { tone?: AlertTone; children: ReactNode }) {
    return (
        <div
            role={tone === 'error' ? 'alert' : 'status'}
            className={`flex items-start gap-2.5 rounded-md border px-3.5 py-3 text-sm ${alertTones[tone]}`}
        >
            <AlertIcon tone={tone} />
            <div className="min-w-0 flex-1">{children}</div>
        </div>
    );
}

/** Small status chip. `tone` picks the semantic token family. */
export function Badge({
    tone = 'neutral',
    mono = false,
    children,
}: {
    tone?: 'neutral' | 'ok' | 'warn' | 'danger' | 'info' | 'accent';
    mono?: boolean;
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
            className={`inline-flex shrink-0 items-center rounded-md border px-2 py-0.5 text-xs leading-5 font-medium tabular-nums ${mono ? 'font-mono' : ''} ${tones[tone]}`}
        >
            {children}
        </span>
    );
}

export function Card({
    children,
    className = '',
    hover = false,
}: {
    children: ReactNode;
    className?: string;
    hover?: boolean;
}) {
    return <div className={`gf-card ${hover ? 'gf-card-hover' : ''} ${className}`.trim()}>{children}</div>;
}

export function PageHeader({
    eyebrow,
    title,
    description,
    actions,
    className = '',
}: {
    eyebrow?: string;
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    className?: string;
}) {
    return (
        <header className={`mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between ${className}`.trim()}>
            <div className="min-w-0">
                {eyebrow && <p className="gf-eyebrow mb-1.5">{eyebrow}</p>}
                <h1 className="gf-page-title">{title}</h1>
                {description && <p className="mt-2 max-w-2xl text-sm text-pretty text-muted">{description}</p>}
            </div>
            {actions && <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div>}
        </header>
    );
}

export function EmptyState({
    title,
    description,
    action,
    icon,
    className = '',
}: {
    title: ReactNode;
    description?: ReactNode;
    action?: ReactNode;
    icon?: ReactNode;
    className?: string;
}) {
    return (
        <div className={`gf-empty ${className}`.trim()}>
            {icon && <div className="mb-1 text-faint">{icon}</div>}
            <h2 className="gf-section-title text-ink">{title}</h2>
            {description && <p className="max-w-md text-sm text-pretty text-muted">{description}</p>}
            {action && <div className="mt-3 flex flex-wrap justify-center gap-2">{action}</div>}
        </div>
    );
}

const avatarSizes = { sm: 'size-7 text-[0.65rem]', md: 'size-9 text-xs', lg: 'size-12 text-sm' };
const avatarPixels = { sm: 28, md: 36, lg: 48 };

export function Avatar({
    name,
    src,
    size = 'md',
    className = '',
}: {
    name: string;
    src?: string | null;
    size?: keyof typeof avatarSizes;
    className?: string;
}) {
    const initial = name.trim().charAt(0).toUpperCase() || '?';

    if (src) {
        return (
            <img
                src={src}
                alt=""
                width={avatarPixels[size]}
                height={avatarPixels[size]}
                className={`${avatarSizes[size]} shrink-0 rounded-full border border-line object-cover ${className}`.trim()}
            />
        );
    }

    return (
        <span
            aria-hidden="true"
            className={`grid shrink-0 place-items-center rounded-full border border-line bg-sunken font-semibold text-muted ${avatarSizes[size]} ${className}`.trim()}
        >
            {initial}
        </span>
    );
}

export function Skeleton({ className = '' }: { className?: string }) {
    return <div aria-hidden="true" className={`gf-skeleton ${className}`.trim()} />;
}
