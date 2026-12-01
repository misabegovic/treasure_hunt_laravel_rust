import { Link, usePage } from '@inertiajs/react';

import { ArrowRight } from '@/components/icons';
import AppLayout from '@/layouts/app-layout';
import { pad2, pluralize } from '@/lib/format';
import type { SharedProps } from '@/types';

interface Props {
    hunts: { id: number; name: string; clues: number }[];
}

const STEPS = [
    {
        title: 'Form a team',
        body: 'Solo or squad. Share an invite code to join forces with fellow attendees.',
        icon: 'M16 21v-2a4 4 0 00-4-4H6a4 4 0 00-4 4v2M22 21v-2a4 4 0 00-3-3.87M16 3.13a4 4 0 010 7.75M13 7a4 4 0 11-8 0 4 4 0 018 0z',
    },
    {
        title: 'Solve the clues',
        body: (city: string) => `Each hunt is a sequence of real ${city} locations. Walk there. Check in. Continue.`,
        icon: 'M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0118 0z M15 10a3 3 0 11-6 0 3 3 0 016 0z',
    },
    {
        title: 'Claim your prize',
        body: 'One hunt ends at a €3,000 chest. The other at a sweet reward. First team to finish either claims it.',
        icon: 'M12 2l2.5 6.5L21 9l-5 4.5L17.5 21 12 17l-5.5 4L8 13.5 3 9l6.5-.5z',
    },
];

export default function Welcome({ hunts }: Props) {
    const { conference } = usePage<SharedProps>().props;

    return (
        <AppLayout>
            <div className="relative isolate min-h-dvh overflow-hidden">
                <div
                    className="pointer-events-none absolute -top-40 -right-40 size-[24rem] rounded-full bg-ruby-600/30 blur-[120px] sm:size-[36rem] sm:blur-[140px]"
                    aria-hidden="true"
                />
                <div
                    className="pointer-events-none absolute top-1/3 -left-40 size-[20rem] rounded-full bg-ruby-500/15 blur-[100px] sm:size-[28rem] sm:blur-[120px]"
                    aria-hidden="true"
                />

                <section className="relative mx-auto max-w-7xl px-5 pt-10 pb-14 sm:px-8 sm:pt-20 sm:pb-24 lg:px-10 lg:pt-24 lg:pb-32">
                    <div className="grid items-center gap-10 sm:gap-12 lg:grid-cols-12 lg:gap-10">
                        <div className="lg:col-span-7">
                            <div className="mb-6 inline-flex items-center gap-2 rounded-full bg-white/5 px-3 py-1 ring-1 ring-white/10 sm:mb-8">
                                <span className="size-1.5 animate-pulse rounded-full bg-ruby-400" />
                                <p className="text-xs font-medium tracking-wide text-white/70">
                                    Live · {conference.dates} · {conference.city}
                                </p>
                            </div>
                            <h1 className="max-w-[18ch] text-4xl leading-[1.05] font-semibold tracking-tight text-balance sm:text-5xl lg:text-7xl">
                                Hunt for treasure across{' '}
                                <span className="bg-linear-to-r from-ruby-300 to-ruby-500 bg-clip-text text-transparent">
                                    {conference.city}
                                </span>
                                .
                            </h1>
                            <p className="mt-5 max-w-[56ch] text-base text-pretty text-white/60 sm:mt-6 sm:text-lg lg:text-xl">
                                Two hunts crafted for {conference.name} attendees. One ends at a €3,000 treasure chest.
                                The other? A sweet reward.
                            </p>
                            <div className="mt-8 flex flex-wrap items-center gap-3 sm:mt-10 sm:gap-4">
                                <Link
                                    href="/login"
                                    className="group inline-flex w-full items-center justify-center gap-2 rounded-lg bg-ruby-500 px-5 py-3 text-sm font-semibold text-white shadow-[0_8px_30px_-5px_rgba(227,8,24,0.5)] ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400 sm:w-auto"
                                >
                                    Log in to start <ArrowRight />
                                </Link>
                                <Link
                                    href="/leaderboard"
                                    className="inline-flex w-full items-center justify-center gap-2 rounded-lg px-5 py-3 text-sm font-semibold text-white/80 ring-1 ring-white/15 transition-all hover:bg-white/5 hover:text-white hover:ring-white/30 sm:w-auto"
                                >
                                    View leaderboard
                                </Link>
                            </div>
                            <dl className="mt-10 grid max-w-md grid-cols-3 gap-4 sm:mt-14 sm:gap-6">
                                {[
                                    ['Hunts', pad2(hunts.length)],
                                    ['Days', '03'],
                                    ['Prize', '€3K'],
                                ].map(([label, value]) => (
                                    <div key={label}>
                                        <dt className="mb-1 text-[10px] tracking-wider text-white/50 uppercase sm:text-xs">
                                            {label}
                                        </dt>
                                        <dd className="text-xl font-semibold tabular-nums sm:text-2xl">{value}</dd>
                                    </div>
                                ))}
                            </dl>
                        </div>

                        <div className="lg:col-span-5">
                            <div className="relative">
                                <div
                                    className="absolute -inset-4 rounded-2xl bg-linear-to-tr from-ruby-600/40 via-ruby-400/20 to-transparent blur-2xl"
                                    aria-hidden="true"
                                />
                                <img
                                    src="/images/treasure_chest.webp"
                                    alt="Treasure chest worth 3,000 EUR"
                                    className="relative w-full rounded-2xl shadow-2xl ring-1 ring-white/10"
                                />
                                <div className="absolute right-3 bottom-3 left-3 flex items-center justify-between gap-3 rounded-xl bg-warm-900/80 px-3 py-2.5 ring-1 ring-white/10 backdrop-blur sm:right-4 sm:bottom-4 sm:left-4 sm:px-4 sm:py-3">
                                    <div className="min-w-0">
                                        <p className="text-[10px] tracking-widest text-white/50 uppercase">The chest</p>
                                        <p className="truncate text-sm font-semibold">Worth €3,000</p>
                                    </div>
                                    <span className="rounded-md bg-ruby-500/20 px-2 py-0.5 text-[10px] font-semibold tracking-wider whitespace-nowrap text-ruby-300 uppercase ring-1 ring-ruby-500/30">
                                        1 of 2
                                    </span>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                <section className="relative mx-auto max-w-7xl px-5 py-12 sm:px-8 sm:py-20 lg:px-10 lg:py-24">
                    <div className="mb-8 sm:mb-12">
                        <p className="mb-3 text-xs font-medium tracking-[0.2em] text-ruby-400 uppercase">
                            How it works
                        </p>
                        <h2 className="max-w-[28ch] text-2xl font-semibold tracking-tight text-balance sm:text-3xl lg:text-4xl">
                            Three steps to the treasure.
                        </h2>
                    </div>
                    <div className="grid gap-3 sm:grid-cols-3 sm:gap-4">
                        {STEPS.map((step, index) => (
                            <div
                                key={step.title}
                                className="group relative rounded-2xl bg-white/[0.03] p-5 ring-1 ring-white/10 transition-all hover:bg-white/[0.05] hover:ring-ruby-500/40 sm:p-6"
                            >
                                <div className="mb-6 flex items-center justify-between sm:mb-8">
                                    <span className="text-sm font-semibold text-white/40 tabular-nums">
                                        {pad2(index + 1)}
                                    </span>
                                    <div className="flex size-9 items-center justify-center rounded-lg bg-ruby-500/15 text-ruby-300 ring-1 ring-ruby-500/30">
                                        <svg
                                            className="size-4"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                            strokeWidth="2"
                                            aria-hidden="true"
                                        >
                                            <path d={step.icon} />
                                        </svg>
                                    </div>
                                </div>
                                <h3 className="mb-2 text-base font-semibold tracking-tight sm:text-lg">{step.title}</h3>
                                <p className="text-sm text-pretty text-white/60">
                                    {typeof step.body === 'function' ? step.body(conference.city) : step.body}
                                </p>
                            </div>
                        ))}
                    </div>
                </section>

                {hunts.length > 0 && (
                    <section className="relative mx-auto max-w-7xl px-5 py-12 sm:px-8 sm:py-20 lg:px-10 lg:py-24">
                        <div className="mb-6 flex flex-col gap-3 sm:mb-8 sm:flex-row sm:items-end sm:justify-between sm:gap-4">
                            <div>
                                <p className="mb-3 text-xs font-medium tracking-[0.2em] text-ruby-400 uppercase">
                                    The hunts
                                </p>
                                <h2 className="max-w-[28ch] text-2xl font-semibold tracking-tight text-balance sm:text-3xl lg:text-4xl">
                                    Two hunts. One chest. One sweet reward.
                                </h2>
                            </div>
                            <Link
                                href="/leaderboard"
                                className="text-sm font-medium whitespace-nowrap text-white/70 hover:text-white"
                            >
                                Full leaderboard →
                            </Link>
                        </div>
                        <ul role="list" className="grid gap-3 sm:grid-cols-2">
                            {hunts.map((hunt, index) => (
                                <li key={hunt.id}>
                                    <Link
                                        href={`/hunts/${hunt.id}`}
                                        prefetch
                                        className="group flex items-center justify-between gap-3 rounded-xl bg-white/[0.03] p-4 ring-1 ring-white/10 transition-colors hover:ring-white/20 sm:gap-4 sm:p-5"
                                    >
                                        <div className="min-w-0">
                                            <div className="mb-1 flex items-center gap-2">
                                                <span className="font-mono text-xs text-white/40 tabular-nums">
                                                    #{pad2(index + 1)}
                                                </span>
                                                <h3 className="truncate text-sm font-semibold tracking-tight transition-colors group-hover:text-ruby-300 sm:text-base">
                                                    {hunt.name}
                                                </h3>
                                            </div>
                                            <p className="text-xs text-white/50">{pluralize(hunt.clues, 'clue')}</p>
                                        </div>
                                        <span className="rounded-md bg-white/5 px-2.5 py-1 text-[10px] font-semibold tracking-wider whitespace-nowrap text-white/50 uppercase ring-1 ring-white/10 transition-colors group-hover:bg-ruby-500/15 group-hover:text-ruby-300 group-hover:ring-ruby-500/30">
                                            View →
                                        </span>
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}

                <footer className="relative mx-auto max-w-7xl border-t border-white/10 px-5 py-10 sm:px-8 sm:py-12 lg:px-10">
                    <p className="text-xs text-white/40">
                        {conference.website_url && (
                            <>
                                <a
                                    href={conference.website_url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="hover:text-ruby-400"
                                >
                                    {conference.name}
                                </a>{' '}
                                ·{' '}
                            </>
                        )}
                        {conference.city}
                    </p>
                </footer>
            </div>
        </AppLayout>
    );
}
