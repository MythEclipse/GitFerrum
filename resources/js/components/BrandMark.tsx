interface Props {
    size?: 'sm' | 'md' | 'lg';
    decorative?: boolean;
    className?: string;
}

const sizeClasses: Record<NonNullable<Props['size']>, string> = {
    sm: 'size-7',
    md: 'size-9',
    lg: 'size-12',
};

export default function BrandMark({ size = 'sm', decorative = true, className = '' }: Props) {
    return (
        <img
            src="/logo-mark.png"
            alt={decorative ? '' : 'GitFerrum'}
            aria-hidden={decorative ? true : undefined}
            width={256}
            height={256}
            className={`gf-pixelated shrink-0 rounded-md bg-panel ring-1 ring-line shadow-card ${sizeClasses[size]} ${className}`.trim()}
        />
    );
}
