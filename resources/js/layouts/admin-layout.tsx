import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Toasts from '@/components/toasts';

const SECTIONS = [
    ['Dashboard', '/admin'],
    ['Locations', '/admin/locations'],
    ['Hunts', '/admin/hunts'],
    ['Clues', '/admin/clues'],
    ['Attendees', '/admin/attendees'],
    ['Teams', '/admin/teams'],
] as const;

export default function AdminLayout({ children }: { children: ReactNode }) {
    const path = usePage().url.split('?')[0];
    const isActive = (href: string) => (href === '/admin' ? path === href : path.startsWith(href));

    return (
        <div className="min-h-screen bg-gray-100 font-sans text-gray-900">
            <Toasts />

            <div className="bg-ruby-900 px-4 py-3 text-white md:hidden">
                <div className="mb-3 flex items-center justify-between">
                    <p className="text-lg font-semibold">Admin Panel</p>
                    <Link href="/" className="text-sm text-gray-300 hover:text-white">
                        ← Site
                    </Link>
                </div>
                <nav className="flex flex-wrap gap-2">
                    {SECTIONS.map(([label, href]) => (
                        <Link
                            key={href}
                            href={href}
                            className={`rounded px-3 py-1.5 text-sm ${isActive(href) ? 'bg-ruby-600 text-white' : 'text-gray-300 hover:bg-ruby-800'}`}
                        >
                            {label}
                        </Link>
                    ))}
                </nav>
            </div>

            <div className="flex min-h-screen">
                <aside className="fixed hidden h-screen w-64 flex-col overflow-y-auto bg-ruby-900 text-white md:flex">
                    <div className="border-b border-ruby-800 px-6 py-5">
                        <p className="text-lg font-semibold">Admin Panel</p>
                    </div>
                    <nav className="flex-1 py-4">
                        {SECTIONS.map(([label, href]) => (
                            <Link
                                key={href}
                                href={href}
                                prefetch
                                className={`block px-6 py-3 transition-colors ${isActive(href) ? 'bg-ruby-600 text-white' : 'text-gray-300 hover:bg-ruby-800'}`}
                            >
                                {label}
                            </Link>
                        ))}
                    </nav>
                    <div className="border-t border-ruby-800 px-6 py-4">
                        <Link href="/" className="block text-gray-300 transition-colors hover:text-white">
                            ← Back to Site
                        </Link>
                    </div>
                </aside>

                <main className="min-w-0 flex-1 p-4 md:ml-64 md:p-8">{children}</main>
            </div>
        </div>
    );
}
