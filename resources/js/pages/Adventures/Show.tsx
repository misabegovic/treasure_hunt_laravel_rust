import { Link, router, usePage } from '@inertiajs/react';
import type { RequestPayload } from '@inertiajs/core';
import { useEffect, useRef, useState } from 'react';

import { Bulb, Check, ChevronLeft, Pin } from '@/components/icons';
import RouteProgress from '@/components/route-progress';
import AppLayout from '@/layouts/app-layout';
import { pluralize } from '@/lib/format';
import type { Progress, SharedProps } from '@/types';

interface Play {
    status: 'in_progress' | 'completed' | 'abandoned';
    hints_used: number;
    progress: Progress;
    all_solved: boolean;
    clue: { number: number; title: string | null; prompt: string | null; has_hints: boolean } | null;
    hints: { revealed: string[]; all_revealed: boolean; next_available_at: string | null };
    solved: {
        id: number;
        name: string;
        city: string;
        country: string;
        description: string | null;
        fun_fact: string | null;
    }[];
    treasure: {
        location: string;
        access_code: string | null;
        hint: string | null;
        image_url: string | null;
        claimed_by: string | null;
    } | null;
}

interface CheckResult {
    can_claim: boolean;
    claim_token: string | null;
    temperature: { message: string; level: 'hot' | 'warm' | 'closer' | 'cold' };
    debug?: {
        distance: number;
        unlock_radius: number;
        user_location: { lat: number; long: number };
        clue_location: { lat: number; long: number };
        accuracy: number | null;
    };
}

interface Props {
    adventure: { id: number };
    hunt: { id: number; name: string; completion_message: string | null };
    team: { name: string; members: string[] } | null;
    can: { play: boolean; force_claim: boolean };
    play: Play;
}

type Tone = 'error' | 'warning' | 'success' | 'info' | 'warm' | 'cold';
type Status = { tone: Tone; title?: string; message: string; tips?: string[] };

const TONES: Record<Tone, string> = {
    error: 'bg-red-500/10 ring-red-500/30 text-red-200',
    warning: 'bg-amber-500/10 ring-amber-500/30 text-amber-200',
    success: 'bg-emerald-500/10 ring-emerald-500/30 text-emerald-200',
    info: 'bg-ruby-500/10 ring-ruby-500/30 text-ruby-200',
    warm: 'bg-orange-500/10 ring-orange-500/30 text-orange-200',
    cold: 'bg-sky-500/10 ring-sky-500/30 text-sky-200',
};

const TEMPERATURE_TONES: Record<CheckResult['temperature']['level'], Tone> = {
    hot: 'success',
    warm: 'warm',
    closer: 'warning',
    cold: 'cold',
};

const GEOLOCATION_ERRORS: Record<number, Status> = {
    1: {
        tone: 'error',
        title: 'Location Permission Denied',
        message: 'You denied the request for geolocation.',
        tips: [
            'Enable Location Services/GPS on your device',
            'Move to an area with better GPS signal (outdoors, near a window)',
            'Enable Wi-Fi and cellular network location',
            'On mobile: Check Settings → Privacy → Location Services',
        ],
    },
    2: {
        tone: 'error',
        title: 'Location Unavailable',
        message: 'Location information is unavailable.',
        tips: [
            'Enable Location Services/GPS on your device',
            'Move to an area with better GPS signal',
            'Enable Wi-Fi and cellular network location',
        ],
    },
    3: {
        tone: 'error',
        title: 'Location Request Timed Out',
        message: 'The location request took too long.',
        tips: [
            'Move to an open area with a clear view of the sky',
            'Wait a few seconds and try again',
            'Ensure Wi-Fi or cellular data is enabled',
        ],
    },
};

const MIN_CHECK_INTERVAL_MS = 2000;

export default function Show({ adventure, hunt, team, can, play }: Props) {
    const page = usePage<SharedProps & { errors: Record<string, string> }>();
    const { auth } = page.props;
    const errors = page.props.errors ?? {};
    const inProgress = play.status === 'in_progress';
    const base = `/adventures/${adventure.id}`;

    const [check, setCheck] = useState<CheckResult | null>(null);
    const [status, setStatus] = useState<Status | null>(null);
    const [busy, setBusy] = useState<'check' | 'claim' | 'hint' | 'force' | null>(null);
    const [modal, setModal] = useState<'abandon' | 'force' | null>(null);
    const lastCheck = useRef(0);

    // A location check's result arrives once as flash data on the redirect back...
    useEffect(() => {
        const flashed = (page.flash as { check?: CheckResult }).check;
        if (!flashed) return;
        setCheck(flashed);
        const fallback = flashed.can_claim
            ? "You're close enough to claim this clue!"
            : "You're not close enough yet. Keep searching!";
        setStatus({
            tone: TEMPERATURE_TONES[flashed.temperature.level] ?? 'info',
            message: flashed.temperature.message || fallback,
        });
    }, [page.flash]);

    useEffect(() => {
        const message = errors.location ?? errors.claim_token ?? errors.latitude ?? errors.longitude;
        if (message) {
            setCheck(null);
            setStatus({ tone: 'error', message: `Error: ${message}` });
        }
    }, [errors.location, errors.claim_token, errors.latitude, errors.longitude]);

    // A claim moves the adventure on, so a token from the previous clue no longer applies...
    useEffect(() => setCheck(null), [play.progress.solved]);

    const post = (path: string, data: RequestPayload, kind: NonNullable<typeof busy>) => {
        setBusy(kind);
        router.post(`${base}/${path}`, data, { preserveScroll: true, onFinish: () => setBusy(null) });
    };

    const checkLocation = () => {
        const now = Date.now();
        if (busy) return;
        if (now - lastCheck.current < MIN_CHECK_INTERVAL_MS) {
            const remaining = Math.ceil((MIN_CHECK_INTERVAL_MS - (now - lastCheck.current)) / 1000);
            setStatus({
                tone: 'warning',
                message: `Please wait ${remaining} second${remaining !== 1 ? 's' : ''} before checking again.`,
            });
            return;
        }
        if (!('geolocation' in navigator)) {
            setStatus({ tone: 'error', message: 'Geolocation is not supported by your browser.' });
            return;
        }

        lastCheck.current = now;
        setBusy('check');
        setStatus(null);

        const locate = (highAccuracy: boolean) =>
            navigator.geolocation.getCurrentPosition(
                (position) =>
                    post(
                        'location-checks',
                        {
                            latitude: position.coords.latitude,
                            longitude: position.coords.longitude,
                            accuracy: position.coords.accuracy,
                        },
                        'check',
                    ),
                (error) => {
                    if (error.code === error.TIMEOUT && highAccuracy) {
                        setStatus({
                            tone: 'warning',
                            message: 'High accuracy GPS timed out. Trying with standard accuracy...',
                        });
                        locate(false);
                        return;
                    }
                    setBusy(null);
                    setStatus(
                        GEOLOCATION_ERRORS[error.code] ?? {
                            tone: 'error',
                            title: 'Unknown Location Error',
                            message: 'An unexpected error occurred while trying to get your location.',
                            tips: ['Refresh the page', 'Check your browser and device location settings'],
                        },
                    );
                },
                {
                    enableHighAccuracy: highAccuracy,
                    timeout: highAccuracy ? 15000 : 30000,
                    maximumAge: highAccuracy ? 0 : 60000,
                },
            );

        locate(true);
    };

    const claim = () => {
        if (!check?.claim_token) {
            setStatus({ tone: 'error', message: 'No valid claim token. Please check your location again.' });
            return;
        }
        post('claims', { claim_token: check.claim_token }, 'claim');
    };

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

                <div className="relative mx-auto max-w-2xl px-5 pt-10 pb-40 sm:px-7 sm:pt-14">
                    <nav className="mb-6 flex items-center justify-between">
                        <Link
                            href={`/hunts/${hunt.id}`}
                            className="inline-flex items-center gap-1.5 text-xs font-medium text-white/50 hover:text-white"
                        >
                            <ChevronLeft /> Back to brief
                        </Link>
                        {inProgress && can.play && (
                            <button
                                type="button"
                                onClick={() => setModal('abandon')}
                                className="min-h-[44px] min-w-[44px] cursor-pointer rounded-lg px-3 py-2 text-xs font-medium text-white/50 transition-colors hover:bg-white/5 hover:text-ruby-300"
                            >
                                Abandon
                            </button>
                        )}
                    </nav>

                    <header className="mb-6">
                        <p className="mb-2 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">
                            Mission ·{' '}
                            {
                                { in_progress: 'In progress', completed: 'Completed', abandoned: 'Abandoned' }[
                                    play.status
                                ]
                            }
                        </p>
                        <h1 className="mb-4 font-serif text-3xl leading-[1.1] tracking-tight text-balance italic sm:text-4xl">
                            {hunt.name}
                        </h1>
                        <div className="mb-5 flex flex-wrap items-center gap-2">
                            <span className="rounded bg-white/5 px-2.5 py-1 font-mono text-[10px] tracking-wider text-white/60 uppercase tabular-nums ring-1 ring-white/10">
                                {play.progress.solved} / {play.progress.total} clues
                            </span>
                            <span className="rounded bg-ruby-500/15 px-2.5 py-1 font-mono text-[10px] tracking-wider text-ruby-300 uppercase ring-1 ring-ruby-500/30">
                                {pluralize(play.hints_used, 'hint')} used
                            </span>
                            {team && (
                                <span className="inline-flex items-center gap-1.5 rounded bg-white/5 px-2.5 py-1 font-mono text-[10px] tracking-wider text-white/60 uppercase ring-1 ring-white/10">
                                    <span className="flex size-3 items-center justify-center rounded-full bg-ruby-500/30 text-[8px] font-semibold text-ruby-300 ring-1 ring-ruby-500/40">
                                        {team.name.charAt(0).toUpperCase()}
                                    </span>
                                    {team.name}
                                </span>
                            )}
                        </div>
                        {inProgress && play.progress.total > 0 && (
                            <RouteProgress
                                progress={play.progress}
                                label="Hunt progress"
                                active
                                glow={play.all_solved}
                            />
                        )}
                    </header>

                    {play.all_solved && (
                        <Completion hunt={hunt} play={play} team={team} email={auth.user?.email ?? ''} />
                    )}

                    {play.clue && inProgress && (
                        <section className="relative isolate mb-6 rounded-3xl bg-white/[0.03] p-5 ring-1 ring-ruby-500/30 sm:p-7">
                            <div
                                className="pointer-events-none absolute inset-0 -z-10 overflow-hidden rounded-3xl"
                                aria-hidden="true"
                            >
                                <div className="absolute inset-x-0 -top-10 h-40 bg-ruby-500/10 blur-3xl" />
                            </div>
                            <div className="mb-4 flex items-center gap-2">
                                <span className="size-2 animate-pulse rounded-full bg-ruby-400" />
                                <p className="font-mono text-[10px] tracking-[0.3em] text-ruby-300 uppercase">
                                    Clue {play.clue.number} · Up next
                                </p>
                            </div>
                            <h2 className="mb-2 font-serif text-2xl leading-[1.15] text-balance text-white italic sm:text-3xl">
                                {play.clue.title || `Clue ${play.clue.number}`}
                            </h2>
                            <p className="mb-6 text-base leading-relaxed whitespace-pre-wrap text-pretty text-white/75">
                                {play.clue.prompt}
                            </p>

                            {play.clue.has_hints && (
                                <Hints
                                    hints={play.hints}
                                    error={errors.hint}
                                    busy={busy === 'hint'}
                                    canPlay={can.play}
                                    onReveal={() => post('hints', {}, 'hint')}
                                />
                            )}

                            {can.force_claim && (
                                <div className="mb-4 rounded-lg bg-amber-500/10 p-3 ring-1 ring-amber-500/30">
                                    <p className="mb-2 font-mono text-[10px] tracking-wider text-amber-300 uppercase">
                                        Admin override
                                    </p>
                                    <button
                                        type="button"
                                        onClick={() => setModal('force')}
                                        disabled={busy === 'force'}
                                        className="w-full cursor-pointer rounded-lg bg-amber-600 px-4 py-2 text-xs font-semibold text-white transition-colors hover:bg-amber-500"
                                    >
                                        {busy === 'force' ? 'Force Claiming...' : 'Force Claim'}
                                    </button>
                                </div>
                            )}

                            {check?.debug && (
                                <div className="rounded-lg bg-white/5 p-3 font-mono text-xs ring-1 ring-white/10">
                                    <p className="mb-2 text-[10px] tracking-wider text-white/40 uppercase">Debug</p>
                                    <dl className="space-y-0.5 text-white/70">
                                        <div>
                                            <strong>Your Location:</strong> {check.debug.user_location.lat.toFixed(6)},{' '}
                                            {check.debug.user_location.long.toFixed(6)}
                                        </div>
                                        <div>
                                            <strong>Clue Location:</strong> {check.debug.clue_location.lat.toFixed(6)},{' '}
                                            {check.debug.clue_location.long.toFixed(6)}
                                        </div>
                                        <div>
                                            <strong>Distance:</strong> {check.debug.distance} meters
                                        </div>
                                        {check.debug.accuracy !== null && (
                                            <div>
                                                <strong>GPS Accuracy:</strong> ±{check.debug.accuracy.toFixed(2)} meters
                                            </div>
                                        )}
                                        <div>
                                            <strong>Unlock Radius:</strong> {check.debug.unlock_radius} meters
                                        </div>
                                    </dl>
                                </div>
                            )}
                        </section>
                    )}

                    {play.solved.length > 0 && <Solved clues={play.solved} />}
                </div>

                {play.clue && inProgress && can.play && (
                    <div className="fixed right-0 bottom-0 left-0 z-30 border-t border-white/10 bg-warm-900/90 pb-[env(safe-area-inset-bottom)] backdrop-blur-md">
                        <div className="mx-auto max-w-2xl space-y-3 px-5 py-4 sm:px-7">
                            {status && (
                                <div
                                    aria-live="polite"
                                    role="status"
                                    className={`rounded-lg p-3 text-sm ring-1 ${TONES[status.tone]}`}
                                >
                                    {status.title && <p className="mb-2 font-semibold">{status.title}</p>}
                                    <p className={status.title ? 'mb-2' : 'font-semibold'}>{status.message}</p>
                                    {status.tips && (
                                        <ul className="list-disc space-y-1 pl-5">
                                            {status.tips.map((tip) => (
                                                <li key={tip}>{tip}</li>
                                            ))}
                                        </ul>
                                    )}
                                </div>
                            )}
                            {check?.can_claim && check.claim_token && (
                                <button
                                    type="button"
                                    onClick={claim}
                                    disabled={busy === 'claim'}
                                    aria-label="Claim this clue as solved"
                                    className="flex min-h-[52px] w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-accent px-6 py-4 text-base font-semibold text-warm-900 shadow-[0_10px_40px_-10px_rgba(142,199,96,0.6)] ring-1 ring-accent transition-colors hover:bg-accent-light disabled:opacity-60"
                                >
                                    <Check className="size-5" /> {busy === 'claim' ? 'Claiming...' : 'Claim the clue'}
                                </button>
                            )}
                            <button
                                type="button"
                                onClick={checkLocation}
                                disabled={busy === 'check'}
                                aria-label="Check if your current location is close to the clue"
                                className="flex min-h-[52px] w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-ruby-500 px-6 py-4 text-base font-semibold text-white shadow-[0_10px_40px_-10px_rgba(227,8,24,0.6)] ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400 active:bg-ruby-600 disabled:opacity-60"
                            >
                                <Pin /> {busy === 'check' ? 'Checking...' : "Check if I'm close"}
                            </button>
                        </div>
                    </div>
                )}

                {modal === 'abandon' && (
                    <Modal
                        title="Abandon adventure?"
                        body="Your progress will be saved but you can't continue. You can start a new adventure for this hunt."
                        confirm="Abandon"
                        tone="ruby"
                        onCancel={() => setModal(null)}
                        onConfirm={() => router.post(`${base}/abandonments`)}
                    />
                )}
                {modal === 'force' && (
                    <Modal
                        title="Force Claim?"
                        body="This bypasses location verification. Cannot be undone."
                        confirm="Force Claim"
                        tone="amber"
                        onCancel={() => setModal(null)}
                        onConfirm={() => {
                            setModal(null);
                            post('forced-claims', {}, 'force');
                        }}
                    />
                )}
            </div>
        </AppLayout>
    );
}

function Hints({
    hints,
    error,
    busy,
    canPlay,
    onReveal,
}: {
    hints: Play['hints'];
    error?: string;
    busy: boolean;
    canPlay: boolean;
    onReveal: () => void;
}) {
    const remaining = useCountdown(hints.next_available_at);
    const coolingDown = remaining !== null && remaining > 0;
    const disabled = busy || hints.all_revealed || coolingDown || !canPlay;

    return (
        <div className="mb-6 rounded-2xl bg-warm-900/60 p-4 ring-1 ring-white/10 sm:p-5">
            <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
                <p className="font-mono text-[10px] tracking-[0.25em] text-white/50 uppercase">Hints</p>
                <button
                    type="button"
                    onClick={onReveal}
                    disabled={disabled}
                    aria-label="Reveal a hint for the current clue"
                    className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-ruby-500 px-4 py-2 text-xs font-semibold text-white ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400 disabled:cursor-not-allowed disabled:bg-white/10 disabled:text-white/40 disabled:ring-white/10"
                >
                    <Bulb /> {busy ? 'Revealing...' : hints.all_revealed ? 'All Hints Revealed' : 'Reveal hint'}
                </button>
            </div>
            {error && (
                <div className="mt-2 rounded-lg bg-ruby-500/10 p-3 ring-1 ring-ruby-500/30">
                    <p className="text-sm font-medium text-ruby-300">{error}</p>
                </div>
            )}
            {coolingDown && !hints.all_revealed && (
                <div className="mt-2 rounded-lg bg-amber-500/10 p-3 ring-1 ring-amber-500/30">
                    <p className="font-mono text-xs font-medium tracking-wider text-amber-300 uppercase">
                        Next hint in <span className="tabular-nums">{formatCountdown(remaining)}</span>
                    </p>
                </div>
            )}
            {hints.revealed.length > 0 && (
                <div className="mt-4" aria-live="polite">
                    <p className="mb-2 font-mono text-[10px] tracking-wider text-white/40 uppercase">Revealed</p>
                    <ul role="list" className="space-y-2">
                        {hints.revealed.map((hint) => (
                            <li
                                key={hint}
                                className="rounded-lg bg-white/5 p-3 text-sm text-pretty text-white/85 ring-1 ring-white/10"
                            >
                                {hint}
                            </li>
                        ))}
                    </ul>
                </div>
            )}
        </div>
    );
}

/** Seconds until the given time, ticking every second; null until mounted so server and client renders match. */
function useCountdown(until: string | null): number | null {
    const [now, setNow] = useState<number | null>(null);

    useEffect(() => {
        setNow(Date.now());
        if (!until) return;
        const timer = setInterval(() => setNow(Date.now()), 1000);
        return () => clearInterval(timer);
    }, [until]);

    if (!until || now === null) return null;
    return Math.max(0, Math.floor((new Date(until).getTime() - now) / 1000));
}

function formatCountdown(seconds: number): string {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const rest = seconds % 60;

    if (hours > 0) return `${hours}h ${minutes}m ${rest}s`;
    if (minutes > 0) return `${minutes}m ${rest}s`;
    return `${rest}s`;
}

function Completion({
    hunt,
    play,
    team,
    email,
}: {
    hunt: Props['hunt'];
    play: Play;
    team: Props['team'];
    email: string;
}) {
    const treasure = play.treasure;

    return (
        <>
            <section className="relative mb-6 overflow-hidden rounded-3xl bg-linear-to-br from-ruby-700 via-ruby-600 to-ruby-700 p-6 text-center shadow-[0_30px_80px_-20px_rgba(227,8,24,0.5)] ring-1 ring-ruby-400/40 sm:p-8">
                <div
                    className="pointer-events-none absolute inset-0 [background-image:radial-gradient(ellipse_at_top,rgba(255,255,255,0.15),transparent_50%)]"
                    aria-hidden="true"
                />
                <div className="relative">
                    <p className="mb-3 font-mono text-[10px] tracking-[0.3em] text-ruby-200 uppercase">
                        ✦ Route cleared ✦
                    </p>
                    {hunt.completion_message ? (
                        <div className="text-base leading-relaxed whitespace-pre-wrap text-pretty text-white sm:text-lg">
                            {hunt.completion_message}
                        </div>
                    ) : (
                        <>
                            <h2 className="mb-3 font-serif text-3xl text-balance text-white italic sm:text-4xl">
                                Congratulations, Rubyist.
                            </h2>
                            <p className="text-ruby-100">All clues solved. The X is yours to claim.</p>
                        </>
                    )}
                </div>
            </section>

            {treasure && (
                <section className="relative mb-6 overflow-hidden rounded-3xl bg-black ring-1 ring-white/10 select-none">
                    <div className="relative p-6 sm:p-8">
                        <div className="relative mb-6 text-center">
                            {/* Watermarked with the player's email to discourage sharing screenshots */}
                            <div
                                className="pointer-events-none absolute inset-0 flex rotate-[-12deg] items-center justify-center opacity-[0.06]"
                                aria-hidden="true"
                            >
                                <span className="text-3xl font-bold whitespace-nowrap text-white">{email}</span>
                            </div>
                            <div className="relative">
                                <p className="mb-2 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">
                                    X marks the spot
                                </p>
                                <h3 className="font-serif text-2xl text-white italic sm:text-3xl">Mission complete.</h3>
                            </div>
                        </div>

                        {treasure.image_url && (
                            <div className="relative mb-6">
                                <div className="mx-auto flex max-w-sm items-center justify-center rounded-2xl bg-white p-4 sm:p-6">
                                    <img
                                        src={treasure.image_url}
                                        className="h-auto max-h-96 w-full object-contain"
                                        alt="Treasure claim QR code"
                                    />
                                </div>
                                <p className="mt-3 text-center font-mono text-[10px] tracking-[0.25em] text-white/55 uppercase">
                                    Show or scan this code at the spot
                                </p>
                            </div>
                        )}

                        {treasure.claimed_by && (
                            <div className="mb-5 rounded-lg bg-amber-500/15 px-4 py-3 text-center ring-1 ring-amber-500/30">
                                <p className="mb-1 font-mono text-[10px] tracking-[0.25em] text-amber-300 uppercase">
                                    Already claimed
                                </p>
                                <p className="text-sm text-amber-100">{treasure.claimed_by} got here first.</p>
                            </div>
                        )}

                        {hunt.completion_message && (
                            <p className="mb-6 font-serif text-base leading-relaxed text-pretty text-white/80 italic">
                                {hunt.completion_message}
                            </p>
                        )}

                        <ol className="mb-6 space-y-3">
                            <Step number={1} label="Get to the spot">
                                <p className="pl-9 text-base leading-relaxed whitespace-pre-wrap text-pretty text-white">
                                    {treasure.location}
                                </p>
                            </Step>
                            {treasure.access_code && (
                                <Step number={2} label="Show this code" highlight>
                                    <p className="pl-9 font-mono text-xl font-semibold tracking-[0.3em] text-white select-all sm:text-2xl">
                                        {treasure.access_code}
                                    </p>
                                </Step>
                            )}
                            {treasure.hint && (
                                <Step number={treasure.access_code ? 3 : 2} label="Look for this">
                                    <p className="pl-9 text-sm leading-relaxed text-pretty text-white/85 sm:text-base">
                                        {treasure.hint}
                                    </p>
                                </Step>
                            )}
                        </ol>

                        {team && (
                            <div className="mb-4 rounded-2xl bg-white/[0.03] p-4 ring-1 ring-white/10">
                                <p className="mb-1 font-mono text-[10px] tracking-[0.25em] text-white/45 uppercase">
                                    Shared with {team.name}
                                </p>
                                <p className="text-sm text-white/75">{team.members.join(', ')}</p>
                            </div>
                        )}

                        <p className="text-center font-mono text-[10px] tracking-[0.25em] text-white/40 uppercase">
                            First to arrive claims it
                        </p>
                    </div>
                </section>
            )}
        </>
    );
}

function Step({
    number,
    label,
    highlight = false,
    children,
}: {
    number: number;
    label: string;
    highlight?: boolean;
    children: React.ReactNode;
}) {
    return (
        <li
            className={`rounded-2xl p-5 ring-1 ${highlight ? 'bg-ruby-500/10 ring-ruby-500/30' : 'bg-white/5 ring-white/10'}`}
        >
            <div className="mb-2 flex items-baseline gap-3">
                <span
                    className={`flex size-6 shrink-0 items-center justify-center rounded-full font-mono text-xs font-semibold ring-1 ${highlight ? 'bg-ruby-500/25 text-ruby-200 ring-ruby-500/40' : 'bg-ruby-500/20 text-ruby-300 ring-ruby-500/30'}`}
                >
                    {number}
                </span>
                <p
                    className={`font-mono text-[10px] tracking-[0.25em] uppercase ${highlight ? 'text-ruby-300' : 'text-white/45'}`}
                >
                    {label}
                </p>
            </div>
            {children}
        </li>
    );
}

function Solved({ clues }: { clues: Play['solved'] }) {
    const [open, setOpen] = useState<number[]>([]);

    return (
        <section>
            <p className="mb-4 font-mono text-[10px] tracking-[0.25em] text-white/40 uppercase">
                Solved · {clues.length}
            </p>
            <ol role="list" className="space-y-3">
                {clues.map((clue) => (
                    <li key={clue.id} className="rounded-2xl bg-white/[0.03] p-4 ring-1 ring-accent/30 sm:p-5">
                        <div className="mb-2 flex items-start gap-3">
                            <span className="flex size-7 shrink-0 items-center justify-center rounded-full bg-accent text-warm-900">
                                <Check />
                            </span>
                            <div className="min-w-0 flex-1">
                                <h3 className="font-serif text-lg leading-tight text-white italic">{clue.name}</h3>
                                <p className="mt-0.5 font-mono text-[10px] tracking-wider text-white/40 uppercase">
                                    {clue.city} · {clue.country}
                                </p>
                            </div>
                        </div>
                        {clue.description && (
                            <p className="mb-3 ml-10 text-sm leading-relaxed text-pretty text-white/65">
                                {clue.description}
                            </p>
                        )}
                        {clue.fun_fact && (
                            <div className="ml-10">
                                <button
                                    type="button"
                                    onClick={() =>
                                        setOpen((ids) =>
                                            ids.includes(clue.id)
                                                ? ids.filter((id) => id !== clue.id)
                                                : [...ids, clue.id],
                                        )
                                    }
                                    className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-ruby-500/10 px-3 py-1.5 font-mono text-[11px] tracking-wider text-ruby-300 uppercase ring-1 ring-ruby-500/30 transition-colors hover:bg-ruby-500/20"
                                >
                                    {open.includes(clue.id) ? 'Hide' : 'Show'} fun fact
                                </button>
                                {open.includes(clue.id) && (
                                    <div className="mt-3 rounded-lg bg-white/5 p-3 ring-1 ring-white/10">
                                        <p className="text-sm leading-relaxed text-pretty text-white/80">
                                            {clue.fun_fact}
                                        </p>
                                    </div>
                                )}
                            </div>
                        )}
                    </li>
                ))}
            </ol>
        </section>
    );
}

function Modal({
    title,
    body,
    confirm,
    tone,
    onCancel,
    onConfirm,
}: {
    title: string;
    body: string;
    confirm: string;
    tone: 'ruby' | 'amber';
    onCancel: () => void;
    onConfirm: () => void;
}) {
    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm"
            role="dialog"
            aria-modal="true"
            aria-labelledby="modal-title"
        >
            <div className="mx-4 w-full max-w-sm rounded-2xl bg-warm-900 p-6 shadow-2xl ring-1 ring-white/15">
                <h3 id="modal-title" className="mb-2 text-lg font-semibold tracking-tight text-white">
                    {title}
                </h3>
                <p className="mb-5 text-sm text-white/60">{body}</p>
                <div className="flex justify-end gap-3">
                    <button
                        type="button"
                        onClick={onCancel}
                        className="cursor-pointer rounded-lg px-4 py-2 text-sm font-semibold text-white/80 ring-1 ring-white/15 hover:text-white hover:ring-white/30"
                    >
                        Cancel
                    </button>
                    <button
                        type="button"
                        onClick={onConfirm}
                        className={`cursor-pointer rounded-lg px-4 py-2 text-sm font-semibold text-white ${tone === 'ruby' ? 'bg-ruby-500 hover:bg-ruby-400' : 'bg-amber-600 hover:bg-amber-500'}`}
                    >
                        {confirm}
                    </button>
                </div>
            </div>
        </div>
    );
}
