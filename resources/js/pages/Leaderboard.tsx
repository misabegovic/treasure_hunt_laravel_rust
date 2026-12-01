import { Link, usePage } from '@inertiajs/react';

import AppLayout from '@/layouts/app-layout';
import { pad2, pluralize } from '@/lib/format';

interface Ranked {
    name: string;
    team: boolean;
    member_count: number;
    solved: number;
    total: number;
    completed: boolean;
    rank: number;
    pct: number;
    is_current: boolean;
}

interface Board {
    id: number;
    name: string;
    numeral: string;
    entries: Ranked[];
    you: Ranked | null;
    page: number;
    pages: number;
    total: number;
    from: number;
    to: number;
}

const MEDALS = ['🏆', '🥈', '🥉'];
const MEDAL_LABELS = ['1st place', '2nd place', '3rd place'];

export default function Leaderboard({ boards }: { boards: Board[] }) {
    const { url } = usePage();

    // Page links keep every other board on its current page...
    const pageUrl = (board: Board, page: number) => {
        const params = new URLSearchParams(url.split('?')[1] ?? '');
        params.set(`page_${board.id}`, String(page));
        return `/leaderboard?${params.toString()}`;
    };

    return (
        <AppLayout>
            <div className="relative isolate min-h-dvh overflow-hidden">
                <div
                    className="pointer-events-none absolute -top-40 -right-40 size-[24rem] rounded-full bg-ruby-600/25 blur-[120px] sm:size-[36rem] sm:blur-[140px]"
                    aria-hidden="true"
                />
                <div className="relative mx-auto max-w-4xl px-5 pt-10 pb-20 sm:px-7 sm:pt-16 lg:pt-20">
                    <header className="mb-10 sm:mb-14">
                        <p className="mb-3 flex items-center gap-2 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">
                            <span className="size-1.5 animate-pulse rounded-full bg-ruby-400" aria-hidden="true" /> Live
                            standings
                        </p>
                        <h1 className="font-serif text-4xl leading-[1.05] tracking-tight text-balance italic sm:text-5xl">
                            Leaderboard
                        </h1>
                        <p className="mt-3 max-w-[55ch] text-sm text-pretty text-white/55 sm:text-base">
                            Progress across all treasure hunts. First to finish either route claims it.
                        </p>
                    </header>

                    {boards.length === 0 && (
                        <div className="rounded-3xl bg-white/[0.03] p-10 text-center ring-1 ring-white/10 sm:p-14">
                            <p className="mb-2 font-serif text-2xl text-white/80 italic sm:text-3xl">No hunts yet.</p>
                            <p className="text-sm text-white/50">The game hasn't started — check back soon.</p>
                        </div>
                    )}

                    {boards.map((board) => (
                        <section key={board.id} id={`hunt-${board.id}`} className="mb-10 sm:mb-14">
                            <div className="mb-4 flex items-baseline justify-between gap-3 sm:mb-5">
                                <div className="min-w-0">
                                    <p className="mb-1 font-mono text-[10px] tracking-[0.3em] text-white/40 uppercase">
                                        Route {board.numeral}
                                    </p>
                                    <h2 className="truncate font-serif text-2xl tracking-tight italic sm:text-3xl">
                                        {board.name}
                                    </h2>
                                </div>
                                {board.total > 0 && (
                                    <p className="font-mono text-[10px] tracking-[0.25em] whitespace-nowrap text-white/45 uppercase">
                                        {pluralize(board.total, 'explorer')}
                                    </p>
                                )}
                            </div>

                            {board.total === 0 ? (
                                <div className="rounded-3xl bg-white/[0.03] p-8 text-center ring-1 ring-white/10 sm:p-10">
                                    <p className="text-sm text-white/50">
                                        No one has started this route yet. Be the first.
                                    </p>
                                </div>
                            ) : (
                                <div className="overflow-hidden rounded-3xl bg-white/[0.03] ring-1 ring-white/10">
                                    <ol role="list" className="divide-y divide-white/5">
                                        {board.entries.map((entry) => (
                                            <Row key={`${entry.team}-${entry.name}`} entry={entry} />
                                        ))}
                                        {board.you && (
                                            <div className="border-t border-dashed border-white/15">
                                                <Row entry={board.you} />
                                            </div>
                                        )}
                                    </ol>
                                    {board.pages > 1 && (
                                        <div className="flex items-center justify-between gap-3 border-t border-white/5 bg-white/[0.015] px-4 py-3 sm:px-6">
                                            <span className="font-mono text-[10px] tracking-[0.2em] text-white/40 uppercase">
                                                {board.from}–{board.to} of {board.total}
                                            </span>
                                            <div className="flex gap-2">
                                                {board.page > 1 && (
                                                    <Link
                                                        href={pageUrl(board, board.page - 1)}
                                                        preserveScroll
                                                        className="inline-flex items-center rounded-md px-3 py-1.5 text-xs font-semibold text-white/80 ring-1 ring-white/15 transition-all hover:bg-white/5 hover:text-white hover:ring-white/30"
                                                    >
                                                        ← Prev
                                                    </Link>
                                                )}
                                                {board.page < board.pages && (
                                                    <Link
                                                        href={pageUrl(board, board.page + 1)}
                                                        preserveScroll
                                                        className="inline-flex items-center rounded-md px-3 py-1.5 text-xs font-semibold text-white/80 ring-1 ring-white/15 transition-all hover:bg-white/5 hover:text-white hover:ring-white/30"
                                                    >
                                                        Next →
                                                    </Link>
                                                )}
                                            </div>
                                        </div>
                                    )}
                                </div>
                            )}
                        </section>
                    ))}
                </div>
            </div>
        </AppLayout>
    );
}

function Row({ entry }: { entry: Ranked }) {
    return (
        <li
            className={`flex items-center gap-3 px-4 py-3.5 sm:gap-5 sm:px-6 sm:py-4 ${entry.is_current ? 'bg-ruby-500/[0.06] ring-1 ring-ruby-500/25 ring-inset' : ''}`}
        >
            <div className="w-9 shrink-0 text-center sm:w-10">
                {entry.rank < 3 ? (
                    <span className="text-xl sm:text-2xl" aria-label={MEDAL_LABELS[entry.rank]}>
                        {MEDALS[entry.rank]}
                    </span>
                ) : (
                    <span className="font-mono text-xs text-white/40 tabular-nums sm:text-sm">
                        {pad2(entry.rank + 1)}
                    </span>
                )}
            </div>
            <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-2">
                    <span
                        className={`truncate text-sm font-semibold tracking-tight sm:text-base ${entry.is_current ? 'text-white' : 'text-white/85'}`}
                    >
                        {entry.name}
                    </span>
                    {entry.team && (
                        <span className="font-mono text-[10px] tracking-wider whitespace-nowrap text-white/40 uppercase">
                            {entry.member_count} crew
                        </span>
                    )}
                    {entry.completed && (
                        <span className="inline-flex items-center rounded-md bg-emerald-500/15 px-2 py-0.5 text-[10px] font-semibold tracking-wider text-emerald-300 uppercase ring-1 ring-emerald-500/30">
                            Finished
                        </span>
                    )}
                    {entry.is_current && (
                        <span className="inline-flex items-center rounded-md bg-ruby-500/20 px-2 py-0.5 text-[10px] font-semibold tracking-wider text-ruby-300 uppercase ring-1 ring-ruby-500/30">
                            You
                        </span>
                    )}
                </div>
            </div>
            <div className="flex shrink-0 items-center gap-2.5 sm:gap-3">
                <div
                    className="relative h-1.5 w-20 overflow-hidden rounded-full bg-white/8 sm:w-32"
                    role="progressbar"
                    aria-valuenow={entry.solved}
                    aria-valuemin={0}
                    aria-valuemax={entry.total}
                    aria-label={`${entry.name} progress`}
                >
                    <div
                        className="absolute inset-y-0 left-0 w-(--p) rounded-full bg-linear-to-r from-ruby-500 to-ruby-400"
                        style={{ '--p': `${entry.pct}%` } as React.CSSProperties}
                    />
                </div>
                <span className="w-9 text-right font-mono text-[11px] text-white/55 tabular-nums sm:text-xs">
                    {entry.solved}/{entry.total}
                </span>
            </div>
        </li>
    );
}
