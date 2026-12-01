import { Deferred, Link } from '@inertiajs/react';

import { ArrowRight } from '@/components/icons';
import RouteProgress from '@/components/route-progress';
import AppLayout from '@/layouts/app-layout';
import { pad2, pluralize } from '@/lib/format';
import type { Progress, SharedProps } from '@/types';
import { usePage } from '@inertiajs/react';

interface Route {
    id: number;
    name: string;
    description: string | null;
    numeral: string;
    state: 'active' | 'done' | 'idle';
    adventure_id: number | null;
    progress: Progress;
}

interface Explorer {
    name: string;
    team: boolean;
    total_solved: number;
    is_current: boolean;
}

interface Props {
    greeting: string;
    routes: Route[];
    explorers?: Explorer[];
}

export default function Dashboard({ greeting, routes, explorers }: Props) {
    const { auth, conference } = usePage<SharedProps>().props;

    return (
        <AppLayout>
            <div className="relative isolate min-h-dvh overflow-hidden">
                <div
                    className="pointer-events-none absolute inset-0 [background-image:linear-gradient(to_right,white_1px,transparent_1px),linear-gradient(to_bottom,white_1px,transparent_1px)] [background-size:48px_48px] opacity-[0.05]"
                    aria-hidden="true"
                />
                <div
                    className="pointer-events-none absolute inset-0 [background-image:radial-gradient(ellipse_at_center,transparent_40%,rgba(28,25,23,0.8)_100%)]"
                    aria-hidden="true"
                />
                <div
                    className="pointer-events-none absolute -top-32 -right-32 size-[26rem] rounded-full bg-ruby-600/20 blur-[140px]"
                    aria-hidden="true"
                />

                <div className="relative mx-auto max-w-5xl px-5 py-10 sm:px-8 sm:py-14">
                    <div className="mb-10 flex flex-wrap items-start justify-between gap-4 sm:mb-14">
                        <div>
                            <p className="mb-2 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">
                                {conference.city} · Two routes · Two rewards
                            </p>
                            <h1 className="font-serif text-3xl tracking-tight italic sm:text-4xl">
                                Greetings, {greeting}.
                            </h1>
                            <p className="mt-2 max-w-[55ch] text-sm text-pretty text-white/55">
                                Each route ends at its own X. One holds €3,000 in the chest. The other holds something
                                sweet. You won't know which is which until you reach the end.
                            </p>
                        </div>
                        {!auth.team && (
                            <Link href="/team/create" className="text-xs font-medium text-ruby-300 hover:text-ruby-200">
                                Join crew →
                            </Link>
                        )}
                    </div>

                    <div className="grid gap-6 sm:gap-8 lg:grid-cols-2">
                        {routes.map((route) => (
                            <RouteCard key={route.id} route={route} />
                        ))}
                    </div>

                    <Deferred
                        data="explorers"
                        fallback={
                            <p className="mt-12 font-mono text-[10px] tracking-[0.3em] text-white/30 uppercase">
                                Loading explorers…
                            </p>
                        }
                    >
                        {explorers && explorers.length > 0 ? (
                            <aside className="mt-12 border-t border-white/10 pt-10 sm:mt-16">
                                <div className="mb-5 flex items-baseline justify-between">
                                    <p className="font-mono text-[10px] tracking-[0.3em] text-white/50 uppercase">
                                        Fellow explorers
                                    </p>
                                    <Link
                                        href="/leaderboard"
                                        className="font-mono text-[10px] tracking-wider text-white/50 uppercase hover:text-white"
                                    >
                                        Full →
                                    </Link>
                                </div>
                                <ul role="list" className="grid gap-x-8 gap-y-1.5 sm:grid-cols-2">
                                    {explorers.map((entry, index) => (
                                        <li
                                            key={`${entry.team}-${entry.name}`}
                                            className="flex items-baseline gap-3 py-1"
                                        >
                                            <span
                                                className={`w-6 font-mono text-xs tabular-nums ${index < 3 ? 'text-ruby-300' : 'text-white/40'}`}
                                            >
                                                {pad2(index + 1)}
                                            </span>
                                            <span
                                                className={`flex-1 truncate font-serif italic ${entry.is_current ? 'text-ruby-300' : 'text-white/85'}`}
                                            >
                                                {entry.name}
                                                {entry.is_current && ' (you)'}
                                            </span>
                                            <span className="font-mono text-xs text-white/50 tabular-nums">
                                                {entry.total_solved}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            </aside>
                        ) : null}
                    </Deferred>
                </div>
            </div>
        </AppLayout>
    );
}

function RouteCard({ route }: { route: Route }) {
    const active = route.state === 'active';
    const done = route.state === 'done';

    return (
        <article
            className={`relative overflow-hidden rounded-3xl bg-white/[0.025] p-6 ring-1 sm:p-7 ${active ? 'ring-ruby-500/40' : 'ring-white/10'}`}
        >
            {active && (
                <div
                    className="pointer-events-none absolute -inset-x-10 -top-20 h-40 bg-ruby-500/15 blur-3xl"
                    aria-hidden="true"
                />
            )}
            <div className="relative">
                <div className="mb-2 flex flex-wrap items-baseline gap-3">
                    <p
                        className={`font-mono text-[10px] tracking-[0.3em] uppercase ${active ? 'text-ruby-300' : done ? 'text-accent' : 'text-white/40'}`}
                    >
                        Route {route.numeral} · {active ? 'Currently exploring' : done ? 'Cleared' : 'Awaiting'}
                    </p>
                    {active && (
                        <span className="font-mono text-[10px] text-ruby-300/70 tabular-nums">
                            {route.progress.pct}%
                        </span>
                    )}
                </div>
                <h2 className="mb-2 font-serif text-2xl text-balance text-white italic sm:text-3xl">{route.name}</h2>
                {route.description ? (
                    <p className="mb-6 line-clamp-2 text-sm text-pretty text-white/55">{route.description}</p>
                ) : (
                    <div className="mb-6" />
                )}

                <div className="mb-3">
                    <RouteProgress
                        progress={route.progress}
                        label={`${route.name} progress`}
                        active={active}
                        done={done}
                        glow={active}
                    />
                </div>
                <div className="mb-6 flex items-center justify-between gap-3 font-mono text-[10px] tracking-widest text-white/40 uppercase tabular-nums">
                    <span>Start</span>
                    <span className="truncate">
                        {route.adventure_id ? `${route.progress.solved} of ` : ''}
                        {pluralize(route.progress.total, 'clue')}
                    </span>
                    <span className={done ? 'text-accent' : 'text-ruby-300/70'}>{done ? 'Reached X' : 'X · ?'}</span>
                </div>

                {active ? (
                    <Link
                        href={`/adventures/${route.adventure_id}`}
                        className="group inline-flex items-center gap-2 rounded-lg bg-ruby-500 px-4 py-2.5 text-sm font-semibold text-white ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400"
                    >
                        Resume <ArrowRight />
                    </Link>
                ) : done ? (
                    <Link
                        href={`/hunts/${route.id}`}
                        className="group inline-flex items-center gap-1.5 text-sm font-semibold text-accent hover:text-accent-light"
                    >
                        Revisit <ArrowRight />
                    </Link>
                ) : (
                    <Link
                        href={`/hunts/${route.id}`}
                        prefetch
                        className="group inline-flex items-center gap-2 rounded-lg px-4 py-2.5 text-sm font-semibold text-white/85 ring-1 ring-white/15 transition-all hover:bg-white/5 hover:text-white hover:ring-white/30"
                    >
                        Set out <ArrowRight />
                    </Link>
                )}
            </div>
        </article>
    );
}
