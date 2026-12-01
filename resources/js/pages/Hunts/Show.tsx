import { Form, Link, usePage } from '@inertiajs/react';

import { ArrowRight, ChevronLeft, ChevronRight, Play } from '@/components/icons';
import RouteProgress from '@/components/route-progress';
import AppLayout from '@/layouts/app-layout';
import { formatDate, pad2, pluralize } from '@/lib/format';
import type { Progress, SharedProps } from '@/types';

interface Props {
    hunt: {
        id: number;
        name: string;
        description: string | null;
        estimated_duration_min: number | null;
    };
    progress: Progress;
    adventure_id: number | null;
    past?: {
        data: { id: number; solved: number; hints_used: number; finished_at: string }[];
        count: number;
        page: number;
        pages: number;
        from: number;
        to: number;
    };
}

const cta =
    'group flex w-full items-center justify-center gap-2 rounded-xl bg-ruby-500 px-6 py-4 text-base font-semibold text-white shadow-[0_10px_40px_-10px_rgba(227,8,24,0.6)] ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400';

export default function Show({ hunt, progress, adventure_id, past }: Props) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <AppLayout>
            <div className="relative isolate min-h-dvh overflow-hidden">
                <div
                    className="pointer-events-none absolute -top-40 -right-40 size-[28rem] rounded-full bg-ruby-600/25 blur-[140px]"
                    aria-hidden="true"
                />
                <div
                    className="pointer-events-none absolute inset-0 [background-image:linear-gradient(to_right,white_1px,transparent_1px),linear-gradient(to_bottom,white_1px,transparent_1px)] [background-size:48px_48px] opacity-[0.04]"
                    aria-hidden="true"
                />

                <div className="relative mx-auto max-w-3xl px-5 py-8 sm:px-8 sm:py-12">
                    <Link
                        href={auth.user ? '/dashboard' : '/'}
                        className="mb-8 inline-flex items-center gap-1.5 text-xs font-medium text-white/50 hover:text-white"
                    >
                        <ChevronLeft /> Back
                    </Link>

                    <div className="mb-8">
                        <p className="mb-3 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">
                            Mission brief
                        </p>
                        <h1 className="font-serif text-4xl leading-[1.05] tracking-tight text-balance italic sm:text-5xl lg:text-6xl">
                            {hunt.name}
                        </h1>
                    </div>

                    <dl className="mb-8 grid grid-cols-3 gap-px overflow-hidden rounded-xl bg-white/10 text-center ring-1 ring-white/10">
                        <div className="bg-warm-900 p-4">
                            <dt className="mb-1 font-mono text-[10px] tracking-wider text-white/40 uppercase">
                                Locations
                            </dt>
                            <dd className="text-xl font-semibold tabular-nums">{pad2(progress.total)}</dd>
                        </div>
                        <div className="bg-warm-900 p-4">
                            <dt className="mb-1 font-mono text-[10px] tracking-wider text-white/40 uppercase">
                                Duration
                            </dt>
                            <dd className="text-xl font-semibold tabular-nums">
                                {hunt.estimated_duration_min ? `~${hunt.estimated_duration_min}m` : '—'}
                            </dd>
                        </div>
                        <div className="bg-warm-900 p-4">
                            <dt className="mb-1 font-mono text-[10px] tracking-wider text-white/40 uppercase">
                                Reward
                            </dt>
                            <dd className="font-serif text-xl font-semibold text-ruby-300 italic">X · ?</dd>
                        </div>
                    </dl>

                    {hunt.description && (
                        <p className="mb-10 max-w-[60ch] text-base leading-relaxed whitespace-pre-wrap text-pretty text-white/70 sm:text-lg">
                            {hunt.description}
                        </p>
                    )}

                    {progress.total > 0 && (
                        <div className="mb-10">
                            <p className="mb-3 font-mono text-[10px] tracking-[0.25em] text-white/40 uppercase">
                                The route
                            </p>
                            <RouteProgress
                                progress={progress}
                                label="Route progress"
                                active={adventure_id !== null}
                                size="lg"
                            />
                            <div className="mt-3 flex items-center justify-between font-mono text-[10px] tracking-widest text-white/40 uppercase tabular-nums">
                                <span>Start</span>
                                <span>
                                    {adventure_id ? `${progress.solved} of ` : ''}
                                    {pluralize(progress.total, 'clue')}
                                </span>
                                <span className="text-ruby-300/70">X · ?</span>
                            </div>
                        </div>
                    )}

                    <div className="mb-10 rounded-2xl bg-white/[0.03] p-6 ring-1 ring-white/10 sm:p-8">
                        {!auth.user ? (
                            <Link href="/login" className={cta}>
                                Log in to begin <ArrowRight />
                            </Link>
                        ) : progress.total === 0 ? (
                            <p className="text-center text-sm text-white/50 italic">
                                This hunt has no clues yet and cannot be started.
                            </p>
                        ) : adventure_id ? (
                            <>
                                <p className="mb-3 text-center font-mono text-[10px] tracking-[0.25em] text-accent uppercase">
                                    Adventure in progress
                                </p>
                                <Link href={`/adventures/${adventure_id}`} className={cta}>
                                    <Play /> Resume mission
                                </Link>
                            </>
                        ) : (
                            <Form action={`/hunts/${hunt.id}/adventures`} method="post">
                                {({ processing }) => (
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className={`${cta} cursor-pointer disabled:opacity-60`}
                                    >
                                        <Play /> Start adventure
                                    </button>
                                )}
                            </Form>
                        )}
                    </div>

                    {past && past.count > 0 && (
                        <div>
                            <p className="mb-4 font-mono text-[10px] tracking-[0.25em] text-white/40 uppercase">
                                Past attempts · {past.count}
                            </p>
                            <ul role="list" className="divide-y divide-white/5">
                                {past.data.map((adventure) => (
                                    <li key={adventure.id}>
                                        <Link
                                            href={`/adventures/${adventure.id}`}
                                            className="group -mx-2 flex items-center justify-between gap-4 rounded-lg px-2 py-3 transition-colors hover:bg-white/[0.02]"
                                        >
                                            <div className="flex min-w-0 items-center gap-3">
                                                <span className="size-2 shrink-0 rounded-full bg-accent" />
                                                <div className="min-w-0">
                                                    <p className="truncate text-sm font-medium text-white/85">
                                                        Cleared · {adventure.solved}/{progress.total}
                                                    </p>
                                                    <p className="mt-0.5 font-mono text-[10px] tracking-wider text-white/40 uppercase">
                                                        {formatDate(adventure.finished_at)} ·{' '}
                                                        {pluralize(adventure.hints_used, 'hint')}
                                                    </p>
                                                </div>
                                            </div>
                                            <ChevronRight />
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                            {past.pages > 1 && (
                                <div className="mt-4 flex items-center justify-between border-t border-white/10 pt-4">
                                    <span className="font-mono text-[10px] tracking-wider text-white/40 uppercase tabular-nums">
                                        {past.from}–{past.to} of {past.count}
                                    </span>
                                    <div className="flex gap-2">
                                        {past.page > 1 && (
                                            <Link
                                                href={`/hunts/${hunt.id}?past_page=${past.page - 1}`}
                                                preserveScroll
                                                only={['past']}
                                                className="rounded px-3 py-1.5 text-xs font-medium text-white/70 ring-1 ring-white/10 hover:text-white hover:ring-white/25"
                                            >
                                                ← Prev
                                            </Link>
                                        )}
                                        {past.page < past.pages && (
                                            <Link
                                                href={`/hunts/${hunt.id}?past_page=${past.page + 1}`}
                                                preserveScroll
                                                only={['past']}
                                                className="rounded px-3 py-1.5 text-xs font-medium text-white/70 ring-1 ring-white/10 hover:text-white hover:ring-white/25"
                                            >
                                                Next →
                                            </Link>
                                        )}
                                    </div>
                                </div>
                            )}
                        </div>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
