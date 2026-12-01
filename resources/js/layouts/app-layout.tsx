import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Toasts from '@/components/toasts';
import type { SharedProps } from '@/types';

const navLink =
    'inline-flex min-h-[44px] items-center rounded-md px-3 py-1.5 text-xs font-medium text-white/70 transition-colors hover:bg-white/5 hover:text-white';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { auth, conference } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-warm-900 font-sans text-white">
            <nav className="sticky top-0 z-40 border-b border-white/5 bg-warm-900/95 backdrop-blur-md">
                <div className="mx-auto flex h-14 max-w-7xl items-center justify-between px-5 sm:px-8">
                    <Link href="/" className="flex shrink-0 items-center gap-2 transition-opacity hover:opacity-90">
                        {conference.logo ? (
                            <img src={conference.logo} alt={conference.name} className="h-7 sm:h-8" />
                        ) : (
                            <span className="text-sm font-semibold">{conference.short_name}</span>
                        )}
                    </Link>

                    <div className="flex items-center gap-1 sm:gap-2">
                        <Link href="/leaderboard" className={navLink} prefetch>
                            Leaderboard
                        </Link>
                        {auth.user ? (
                            <>
                                {auth.team ? (
                                    <Link
                                        href="/team"
                                        className="flex min-h-[44px] items-center gap-2 rounded-md px-2.5 py-1.5 text-xs font-medium text-white/85 ring-1 ring-white/10 transition-all hover:bg-white/5 hover:text-white hover:ring-white/20"
                                    >
                                        <span className="flex size-5 items-center justify-center rounded-full bg-ruby-500/15 text-[10px] font-semibold text-ruby-200 ring-1 ring-ruby-500/30">
                                            {auth.team.name.charAt(0).toUpperCase()}
                                        </span>
                                        <span className="hidden max-w-[10rem] truncate sm:inline">
                                            {auth.team.name}
                                        </span>
                                    </Link>
                                ) : (
                                    <Link
                                        href="/team/create"
                                        className={`${navLink} text-ruby-300 hover:text-ruby-200`}
                                    >
                                        Solo
                                    </Link>
                                )}
                                {auth.user.admin && (
                                    <Link href="/admin" className={navLink}>
                                        Admin
                                    </Link>
                                )}
                                <span className="hidden px-2 text-xs font-medium text-white/45 md:inline">
                                    {auth.user.name}
                                </span>
                                <Link
                                    href="/logout"
                                    method="delete"
                                    as="button"
                                    className={`${navLink} cursor-pointer text-white/60`}
                                >
                                    Logout
                                </Link>
                            </>
                        ) : (
                            <Link
                                href="/login"
                                className="ml-1 inline-flex min-h-[44px] items-center rounded-md bg-ruby-500 px-4 py-1.5 text-xs font-semibold text-white ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400"
                            >
                                Log in
                            </Link>
                        )}
                    </div>
                </div>
            </nav>

            <Toasts />

            {children}
        </div>
    );
}
