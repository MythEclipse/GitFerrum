import { Link, router } from '@inertiajs/react';
import { ReactNode } from 'react';

import { SharedProps, useShared } from '../types';

interface Props {
    children: ReactNode;
    wide?: boolean;
}

export default function AppLayout({ children, wide = false }: Props) {
    const { auth, status, notifications_unread, registration_enabled } = useShared<SharedProps>();
    const user = auth?.user;

    return (
        <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="border-b border-[#e3e3e0] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-6 py-3">
                    <div className="flex items-center gap-6">
                        <Link href="/" className="text-base font-semibold tracking-tight">
                            GitFerrum
                        </Link>
                        {user && (
                            <nav className="flex items-center gap-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                <Link href="/dashboard" className="hover:text-black dark:hover:text-white">
                                    Dashboard
                                </Link>
                                <Link href="/repositories/create" className="hover:text-black dark:hover:text-white">
                                    New repository
                                </Link>
                                <Link href="/organizations" className="hover:text-black dark:hover:text-white">
                                    Organizations
                                </Link>
                                <Link href="/notifications" className="hover:text-black dark:hover:text-white">
                                    Notifications
                                    {(notifications_unread ?? 0) > 0 ? ` (${notifications_unread})` : ''}
                                </Link>
                                {auth.user?.is_admin && (
                                    <Link href="/admin" className="hover:text-black dark:hover:text-white">
                                        Admin
                                    </Link>
                                )}
                            </nav>
                        )}
                    </div>
                    <nav className="flex items-center gap-4 text-sm">
                        {user ? (
                            <>
                                <Link
                                    href={`/users/${user.username}`}
                                    className="font-medium hover:text-black dark:hover:text-white"
                                >
                                    {user.username}
                                </Link>
                                <Link
                                    href="/settings"
                                    className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                                >
                                    Settings
                                </Link>
                                <button
                                    type="button"
                                    onClick={() => router.post('/logout')}
                                    className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                                >
                                    Log out
                                </button>
                            </>
                        ) : (
                            <>
                                <Link
                                    href="/login"
                                    className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                                >
                                    Log in
                                </Link>
                                {registration_enabled !== false && (
                                    <Link
                                        href="/register"
                                        className="rounded-md bg-[#1b1b18] px-3 py-1.5 font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1C1C1A]"
                                    >
                                        Register
                                    </Link>
                                )}
                            </>
                        )}
                    </nav>
                </div>
            </header>
            {status && (
                <div className="mx-auto mt-4 max-w-6xl px-6">
                    <div className="rounded-md border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-900 dark:border-emerald-900 dark:bg-emerald-950 dark:text-emerald-200">
                        {status}
                    </div>
                </div>
            )}
            <main className={wide ? 'mx-auto max-w-6xl px-6 py-8' : 'mx-auto max-w-4xl px-6 py-8'}>{children}</main>
        </div>
    );
}
