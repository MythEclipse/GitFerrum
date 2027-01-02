import { actions } from '../support/actions';
import { Link, usePage } from '@inertiajs/react';
import { ReactNode, useEffect, useState } from 'react';

import BrandMark from '../components/BrandMark';
import { ActionButton, Avatar } from '../components/Form';
import ThemeToggle from '../components/ThemeToggle';
import { SharedProps, useShared } from '../types';

interface Props {
    children: ReactNode;
    wide?: boolean;
}

const navItems = [
    { href: '/dashboard', label: 'Dashboard' },
    { href: '/repositories/create', label: 'New repository' },
    { href: '/organizations', label: 'Organizations' },
    { href: '/notifications', label: 'Notifications' },
];

function UnreadCount({ count }: { count: number }) {
    return (
        <span className="inline-flex min-w-5 items-center justify-center rounded-full bg-accent px-1.5 text-[0.7rem] font-semibold text-on-accent tabular-nums">
            {count}
            <span className="sr-only"> unread notifications</span>
        </span>
    );
}

export default function AppLayout({ children, wide = false }: Props) {
    const { auth, status, notifications_unread, registration_enabled } = useShared<SharedProps>();
    const user = auth?.user;
    const { url } = usePage();
    const [menuOpen, setMenuOpen] = useState(false);
    const [statusDismissed, setStatusDismissed] = useState(false);

    useEffect(() => {
        setMenuOpen(false);
    }, [url]);

    useEffect(() => {
        setStatusDismissed(false);
    }, [status, url]);

    useEffect(() => {
        if (!menuOpen) return;
        function onKey(event: KeyboardEvent) {
            if (event.key === 'Escape') setMenuOpen(false);
        }
        document.addEventListener('keydown', onKey);
        return () => document.removeEventListener('keydown', onKey);
    }, [menuOpen]);

    const active = (href: string) => url === href || url.startsWith(`${href}/`);
    const links = user ? [...navItems, ...(user.is_admin ? [{ href: '/admin', label: 'Admin' }] : [])] : [];
    const container = wide ? 'max-w-7xl' : 'max-w-reading';
    const unread = notifications_unread ?? 0;

    return (
        <div className="min-h-dvh bg-ground text-ink">
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-4 focus:z-50 focus:rounded-md focus:border focus:border-accent focus:bg-panel focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:text-ink focus:shadow-pop"
            >
                Skip to content
            </a>

            <header className="sticky top-0 z-30 border-b border-line bg-ground/90 backdrop-blur-md">
                <div className={`mx-auto flex h-14 ${container} items-center gap-3 px-4 sm:px-6`}>
                    <Link href="/" className="inline-flex min-h-10 shrink-0 items-center gap-2 font-semibold">
                        <BrandMark />
                        <span className="text-[0.95rem] tracking-[-0.01em]">GitFerrum</span>
                    </Link>

                    {user && (
                        <nav
                            aria-label="Main"
                            className="gf-scroll ml-2 hidden min-w-0 flex-1 items-center gap-0.5 md:flex"
                        >
                            {links.map((item) => {
                                const current = active(item.href);
                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        aria-current={current ? 'page' : undefined}
                                        className={`relative flex h-14 shrink-0 items-center gap-1.5 px-3 text-sm transition-colors ${
                                            current
                                                ? 'font-medium text-ink'
                                                : 'text-muted hover:bg-panel-hover hover:text-ink'
                                        }`}
                                    >
                                        {item.label}
                                        {item.href === '/notifications' && unread > 0 && <UnreadCount count={unread} />}
                                        {current && (
                                            <span
                                                aria-hidden="true"
                                                className="absolute inset-x-2 bottom-0 h-0.5 rounded-t-full bg-accent"
                                            />
                                        )}
                                    </Link>
                                );
                            })}
                        </nav>
                    )}

                    <div className="ml-auto flex items-center gap-1">
                        <ThemeToggle />
                        {user ? (
                            <>
                                <Link
                                    href={`/users/${user.username}`}
                                    className="hidden min-h-10 items-center gap-2 rounded-md px-2 text-sm text-muted transition-colors hover:bg-panel-hover hover:text-ink sm:flex"
                                >
                                    <Avatar
                                        name={user.username}
                                        size="sm"
                                        className="border-accent/25 bg-accent-soft text-accent"
                                    />
                                    <span className="font-medium text-ink">{user.username}</span>
                                </Link>
                                <Link
                                    href="/settings"
                                    className="hidden min-h-10 items-center rounded-md px-2.5 text-sm text-muted transition-colors hover:bg-panel-hover hover:text-ink sm:flex"
                                >
                                    Settings
                                </Link>
                                <ActionButton
                                    type="button"
                                    onClick={() => actions.post('/logout')}
                                    className="hidden min-h-10 items-center rounded-md px-2.5 text-sm text-muted transition-colors hover:bg-panel-hover hover:text-ink sm:flex"
                                >
                                    Log out
                                </ActionButton>
                                <ActionButton
                                    type="button"
                                    onClick={() => setMenuOpen((open) => !open)}
                                    aria-label={menuOpen ? 'Close menu' : 'Open menu'}
                                    aria-expanded={menuOpen}
                                    aria-controls={menuOpen ? 'mobile-menu' : undefined}
                                    className="grid size-10 place-items-center rounded-md text-ink transition-colors hover:bg-panel-hover md:hidden"
                                >
                                    <svg
                                        viewBox="0 0 24 24"
                                        className="size-5"
                                        fill="none"
                                        stroke="currentColor"
                                        strokeWidth="1.8"
                                        aria-hidden="true"
                                    >
                                        {menuOpen ? (
                                            <path d="M6 6l12 12M18 6 6 18" strokeLinecap="round" />
                                        ) : (
                                            <path d="M4 7h16M4 12h16M4 17h16" strokeLinecap="round" />
                                        )}
                                    </svg>
                                </ActionButton>
                            </>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="flex min-h-10 items-center rounded-md px-3 text-sm text-muted transition-colors hover:bg-panel-hover hover:text-ink"
                                >
                                    Log in
                                </Link>
                                {registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="flex min-h-10 items-center rounded-md bg-accent px-3.5 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                                    >
                                        Register
                                    </Link>
                                )}
                            </>
                        )}
                    </div>
                </div>

                {menuOpen && user && (
                    <div
                        id="mobile-menu"
                        className="border-t border-line bg-panel/95 shadow-pop backdrop-blur-md md:hidden"
                    >
                        <nav aria-label="Mobile" className={`mx-auto ${container} space-y-1 px-4 py-3 sm:px-6`}>
                            {links.map((item) => {
                                const current = active(item.href);
                                return (
                                    <Link
                                        key={item.href}
                                        href={item.href}
                                        aria-current={current ? 'page' : undefined}
                                        className={`relative flex min-h-11 items-center justify-between rounded-md px-3 text-sm transition-colors ${
                                            current
                                                ? 'bg-panel-hover font-medium text-ink'
                                                : 'text-muted hover:bg-panel-hover hover:text-ink'
                                        }`}
                                    >
                                        {current && (
                                            <span
                                                aria-hidden="true"
                                                className="absolute inset-y-2 left-0 w-0.5 rounded-r-full bg-accent"
                                            />
                                        )}
                                        {item.label}
                                        {item.href === '/notifications' && unread > 0 && <UnreadCount count={unread} />}
                                    </Link>
                                );
                            })}
                            <div className="mt-2 grid grid-cols-2 gap-2 border-t border-line pt-3">
                                <Link
                                    href={`/users/${user.username}`}
                                    className="flex min-h-11 items-center justify-center gap-2 rounded-md border border-line text-sm text-muted transition-colors hover:border-line-strong hover:bg-panel-hover hover:text-ink"
                                >
                                    <Avatar name={user.username} size="sm" />
                                    <span title={user.username} className="truncate font-medium text-ink">
                                        {user.username}
                                    </span>
                                </Link>
                                <Link
                                    href="/settings"
                                    className="flex min-h-11 items-center justify-center rounded-md border border-line text-sm text-muted transition-colors hover:border-line-strong hover:bg-panel-hover hover:text-ink"
                                >
                                    Settings
                                </Link>
                                <ActionButton
                                    type="button"
                                    onClick={() => actions.post('/logout')}
                                    className="col-span-2 min-h-11 rounded-md border border-danger/40 bg-danger-soft text-sm font-medium text-danger transition-colors hover:bg-danger hover:text-on-accent"
                                >
                                    Log out
                                </ActionButton>
                            </div>
                        </nav>
                    </div>
                )}
            </header>

            {status && !statusDismissed && (
                <div className={`mx-auto mt-4 ${container} px-4 sm:px-6`}>
                    <div
                        role="status"
                        className="flex items-start gap-2.5 rounded-md border border-ok/40 bg-ok-soft px-4 py-3 text-sm text-ok"
                    >
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 20 20"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="1.7"
                            className="mt-0.5 size-4 shrink-0"
                        >
                            <circle cx="10" cy="10" r="7.5" />
                            <path d="m6.5 10.2 2.4 2.4 4.6-4.8" strokeLinecap="round" strokeLinejoin="round" />
                        </svg>
                        <div className="min-w-0 flex-1">{status}</div>
                        <ActionButton
                            type="button"
                            onClick={() => setStatusDismissed(true)}
                            aria-label="Dismiss notification"
                            className="grid size-10 shrink-0 place-items-center rounded-md text-ok transition-colors hover:bg-ok/10"
                        >
                            <svg
                                aria-hidden="true"
                                viewBox="0 0 20 20"
                                fill="none"
                                stroke="currentColor"
                                strokeWidth="1.7"
                                className="size-4"
                            >
                                <path d="M5 5l10 10M15 5 5 15" strokeLinecap="round" />
                            </svg>
                        </ActionButton>
                    </div>
                </div>
            )}

            <main
                id="main-content"
                tabIndex={-1}
                className={`gf-page-enter mx-auto ${container} px-4 py-6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent sm:px-6 sm:py-8`}
            >
                {children}
            </main>

            <footer className={`mx-auto ${container} px-4 pb-8 sm:px-6`}>
                <div className="flex flex-col gap-3 border-t border-line pt-5 text-xs text-muted sm:flex-row sm:items-center sm:justify-between">
                    <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <Link href="/" className="inline-flex min-h-10 items-center gap-2 font-semibold text-ink">
                            <BrandMark />
                            GitFerrum
                        </Link>
                        <span className="text-faint">· forged in Rust · Git over HTTP and SSH</span>
                    </div>
                    <nav aria-label="Footer" className="flex flex-wrap items-center gap-x-4 gap-y-1">
                        <Link href="/" className="inline-flex min-h-10 items-center transition-colors hover:text-ink">
                            Home
                        </Link>
                        {user ? (
                            <>
                                <Link
                                    href="/dashboard"
                                    className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                >
                                    Dashboard
                                </Link>
                                <Link
                                    href="/organizations"
                                    className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                >
                                    Organizations
                                </Link>
                                <Link
                                    href="/notifications"
                                    className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                >
                                    Notifications
                                </Link>
                            </>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                >
                                    Log in
                                </Link>
                                {registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="inline-flex min-h-10 items-center transition-colors hover:text-ink"
                                    >
                                        Register
                                    </Link>
                                )}
                            </>
                        )}
                    </nav>
                </div>
            </footer>
        </div>
    );
}
