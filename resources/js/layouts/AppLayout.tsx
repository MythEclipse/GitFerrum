import { Link, router, usePage } from '@inertiajs/react';
import { ReactNode, useEffect, useState } from 'react';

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

function useTheme() {
    const [dark, setDark] = useState(false);

    useEffect(() => {
        setDark(document.documentElement.classList.contains('dark'));
    }, []);

    function toggle() {
        const next = !dark;
        setDark(next);
        document.documentElement.classList.toggle('dark', next);
        localStorage.setItem('theme', next ? 'dark' : 'light');
    }

    return { dark, toggle };
}

function ThemeButton({ dark, onToggle }: { dark: boolean; onToggle: () => void }) {
    return (
        <button
            type="button"
            onClick={onToggle}
            aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'}
            title={dark ? 'Light theme' : 'Dark theme'}
            className="grid size-9 place-items-center rounded-md text-muted transition-colors hover:bg-sunken hover:text-ink"
        >
            {dark ? (
                <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.8">
                    <circle cx="12" cy="12" r="4" />
                    <path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
                </svg>
            ) : (
                <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.8">
                    <path d="M21 12.8A8.5 8.5 0 1 1 11.2 3a6.6 6.6 0 0 0 9.8 9.8Z" />
                </svg>
            )}
        </button>
    );
}

function Mark() {
    return (
        <span aria-hidden className="grid size-7 shrink-0 place-items-center rounded-md bg-accent text-on-accent">
            <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="2.2">
                <path d="M6 4v16M6 12l8-8M6 12l8 8" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
        </span>
    );
}

export default function AppLayout({ children, wide = false }: Props) {
    const { auth, status, notifications_unread, registration_enabled } = useShared<SharedProps>();
    const user = auth?.user;
    const { url } = usePage();
    const { dark, toggle } = useTheme();
    const [menuOpen, setMenuOpen] = useState(false);

    useEffect(() => {
        setMenuOpen(false);
    }, [url]);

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

    return (
        <div className="min-h-dvh bg-ground text-ink">
            <header className="sticky top-0 z-30 border-b border-line bg-ground/95">
                <div className="mx-auto flex h-14 max-w-7xl items-center gap-3 px-4 sm:px-6">
                    <Link href="/" className="flex shrink-0 items-center gap-2 font-semibold">
                        <Mark />
                        <span className="text-[0.95rem]">GitFerrum</span>
                    </Link>

                    {user && (
                        <nav
                            aria-label="Main"
                            className="gf-scroll ml-2 hidden min-w-0 flex-1 items-center gap-0.5 md:flex"
                        >
                            {links.map((item) => (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    className={`shrink-0 rounded-md px-2.5 py-1.5 text-sm transition-colors ${
                                        active(item.href)
                                            ? 'bg-sunken font-medium text-ink'
                                            : 'text-muted hover:bg-sunken hover:text-ink'
                                    }`}
                                >
                                    {item.label}
                                    {item.href === '/notifications' && (notifications_unread ?? 0) > 0 && (
                                        <span className="ml-1.5 inline-flex min-w-5 justify-center rounded-full bg-accent px-1.5 text-[0.7rem] font-semibold text-on-accent tabular-nums">
                                            {notifications_unread}
                                        </span>
                                    )}
                                </Link>
                            ))}
                        </nav>
                    )}

                    <div className="ml-auto flex items-center gap-1">
                        <ThemeButton dark={dark} onToggle={toggle} />
                        {user ? (
                            <>
                                <Link
                                    href={`/users/${user.username}`}
                                    className="hidden items-center gap-2 rounded-md px-2 py-1.5 text-sm text-muted transition-colors hover:bg-sunken hover:text-ink sm:flex"
                                >
                                    <span className="grid size-6 place-items-center rounded-full bg-sunken text-xs font-semibold uppercase">
                                        {user.username.slice(0, 1)}
                                    </span>
                                    {user.username}
                                </Link>
                                <Link
                                    href="/settings"
                                    className="hidden rounded-md px-2.5 py-1.5 text-sm text-muted transition-colors hover:bg-sunken hover:text-ink sm:block"
                                >
                                    Settings
                                </Link>
                                <button
                                    type="button"
                                    onClick={() => router.post('/logout')}
                                    className="hidden rounded-md px-2.5 py-1.5 text-sm text-muted transition-colors hover:bg-sunken hover:text-ink sm:block"
                                >
                                    Log out
                                </button>
                                <button
                                    type="button"
                                    onClick={() => setMenuOpen((open) => !open)}
                                    aria-label={menuOpen ? 'Close menu' : 'Open menu'}
                                    aria-expanded={menuOpen}
                                    aria-controls="mobile-menu"
                                    className="grid size-9 place-items-center rounded-md text-ink transition-colors hover:bg-sunken md:hidden"
                                >
                                    <svg
                                        viewBox="0 0 24 24"
                                        className="size-5"
                                        fill="none"
                                        stroke="currentColor"
                                        strokeWidth="1.8"
                                    >
                                        {menuOpen ? (
                                            <path d="M6 6l12 12M18 6 6 18" strokeLinecap="round" />
                                        ) : (
                                            <path d="M4 7h16M4 12h16M4 17h16" strokeLinecap="round" />
                                        )}
                                    </svg>
                                </button>
                            </>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="rounded-md px-3 py-1.5 text-sm text-muted transition-colors hover:bg-sunken hover:text-ink"
                                >
                                    Log in
                                </Link>
                                {registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="rounded-md bg-accent px-3.5 py-1.5 text-sm font-medium text-on-accent transition-colors hover:bg-accent-hover"
                                    >
                                        Register
                                    </Link>
                                )}
                            </>
                        )}
                    </div>
                </div>

                {menuOpen && user && (
                    <div id="mobile-menu" className="border-t border-line bg-ground md:hidden">
                        <nav aria-label="Mobile" className="mx-auto max-w-7xl space-y-1 px-4 py-3 sm:px-6">
                            {links.map((item) => (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    className={`flex min-h-11 items-center justify-between rounded-md px-3 text-sm ${
                                        active(item.href)
                                            ? 'bg-sunken font-medium text-ink'
                                            : 'text-muted hover:bg-sunken hover:text-ink'
                                    }`}
                                >
                                    {item.label}
                                    {item.href === '/notifications' && (notifications_unread ?? 0) > 0 && (
                                        <span className="inline-flex min-w-5 justify-center rounded-full bg-accent px-1.5 text-xs font-semibold text-on-accent tabular-nums">
                                            {notifications_unread}
                                        </span>
                                    )}
                                </Link>
                            ))}
                            <div className="mt-2 grid grid-cols-2 gap-2 border-t border-line pt-3">
                                <Link
                                    href={`/users/${user.username}`}
                                    className="flex min-h-11 items-center justify-center gap-2 rounded-md border border-line text-sm text-muted"
                                >
                                    <span className="grid size-5 place-items-center rounded-full bg-sunken text-[0.65rem] font-semibold uppercase">
                                        {user.username.slice(0, 1)}
                                    </span>
                                    {user.username}
                                </Link>
                                <Link
                                    href="/settings"
                                    className="flex min-h-11 items-center justify-center rounded-md border border-line text-sm text-muted"
                                >
                                    Settings
                                </Link>
                                <button
                                    type="button"
                                    onClick={() => router.post('/logout')}
                                    className="col-span-2 min-h-11 rounded-md border border-line text-sm font-medium text-danger"
                                >
                                    Log out
                                </button>
                            </div>
                        </nav>
                    </div>
                )}
            </header>

            {status && (
                <div className="mx-auto mt-4 max-w-7xl px-4 sm:px-6" role="status">
                    <div className="rounded-md border border-ok/40 bg-ok-soft px-4 py-3 text-sm text-ok">{status}</div>
                </div>
            )}

            <main
                className={
                    wide ? 'mx-auto max-w-7xl px-4 py-6 sm:px-6 sm:py-8' : 'mx-auto max-w-4xl px-4 py-6 sm:px-6 sm:py-8'
                }
            >
                {children}
            </main>

            <footer className={wide ? 'mx-auto max-w-7xl px-4 pb-8 sm:px-6' : 'mx-auto max-w-4xl px-4 pb-8 sm:px-6'}>
                <p className="border-t border-line pt-4 text-xs text-faint">
                    GitFerrum · forged in Rust · Git over HTTP and SSH
                </p>
            </footer>
        </div>
    );
}
