import type { Progress } from '@/types';

interface Props {
    progress: Progress;
    label: string;
    active?: boolean;
    done?: boolean;
    glow?: boolean;
    size?: 'sm' | 'lg';
}

/** A route: start ━━━━ X, with a tick per clue when there are 12 or fewer. */
export default function RouteProgress({
    progress,
    label,
    active = false,
    done = false,
    glow = true,
    size = 'sm',
}: Props) {
    const style = { '--p': `${progress.pct}%` } as React.CSSProperties;
    const large = size === 'lg';

    return (
        <div
            className="flex items-center gap-2 sm:gap-3"
            role="progressbar"
            aria-valuenow={progress.solved}
            aria-valuemin={0}
            aria-valuemax={progress.total}
            aria-label={label}
        >
            <span
                className="size-3.5 shrink-0 rounded-full bg-white/30 ring-2 ring-white/10 ring-offset-2 ring-offset-warm-900"
                aria-label="Start"
            />
            <div className={`relative flex-1 overflow-hidden rounded-full bg-white/8 ${large ? 'h-2.5' : 'h-2'}`}>
                <div
                    className={`absolute inset-y-0 left-0 w-(--p) rounded-full bg-linear-to-r transition-all duration-500 ${done ? 'from-accent to-accent-dark' : 'from-ruby-400 to-ruby-500'}`}
                    style={style}
                />
                {active && progress.pct > 0 && progress.pct < 100 && (
                    <>
                        <span
                            className={`absolute top-1/2 left-(--p) -translate-x-1/2 -translate-y-1/2 rounded-full bg-ruby-300 ring-2 ring-warm-900 ${large ? 'size-3.5' : 'size-3'}`}
                            style={style}
                        />
                        <span
                            className={`pointer-events-none absolute top-1/2 left-(--p) -translate-x-1/2 -translate-y-1/2 animate-ping rounded-full bg-ruby-400/40 ${large ? 'size-6' : 'size-5'}`}
                            style={style}
                            aria-hidden="true"
                        />
                    </>
                )}
                {progress.ticks.map((tick) => (
                    <span
                        key={tick}
                        className="absolute top-0 bottom-0 left-(--t) w-px bg-warm-900/40"
                        style={{ '--t': `${tick}%` } as React.CSSProperties}
                        aria-hidden="true"
                    />
                ))}
            </div>
            {done ? (
                <span
                    className="flex size-7 shrink-0 items-center justify-center rounded-full bg-accent shadow-[0_0_20px_rgba(142,199,96,0.4)]"
                    aria-label="Reached X"
                >
                    <svg
                        className="size-4 text-white"
                        viewBox="0 0 12 12"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="3"
                    >
                        <path d="M2.5 6L5 8.5 9.5 3.5" />
                    </svg>
                </span>
            ) : (
                <span
                    className={`flex size-7 shrink-0 items-center justify-center rounded-full bg-linear-to-br from-ruby-500 to-ruby-700 ${glow ? 'shadow-[0_0_24px_rgba(227,8,24,0.45)]' : ''}`}
                    aria-label="Reward terminus"
                >
                    <span className="font-serif text-sm text-white italic">✕</span>
                </span>
            )}
        </div>
    );
}
