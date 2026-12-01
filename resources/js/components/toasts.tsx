import { usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import type { SharedProps } from '@/types';

interface Toast {
    id: number;
    tone: 'notice' | 'alert';
    message: string;
}

/** Flashed `notice` and `alert` messages (and the session `status`) as toasts that dismiss themselves. */
export default function Toasts() {
    const page = usePage<SharedProps>();
    const [toasts, setToasts] = useState<Toast[]>([]);
    const timers = useRef(new Set<ReturnType<typeof setTimeout>>());
    const nextId = useRef(0);

    const dismiss = (id: number) => setToasts((current) => current.filter((toast) => toast.id !== id));

    useEffect(() => {
        const { notice, alert } = page.flash as { notice?: unknown; alert?: unknown };
        const fresh: Toast[] = [];
        if (typeof notice === 'string') fresh.push({ id: nextId.current++, tone: 'notice', message: notice });
        if (typeof alert === 'string') fresh.push({ id: nextId.current++, tone: 'alert', message: alert });
        if (typeof page.props.status === 'string')
            fresh.push({ id: nextId.current++, tone: 'alert', message: page.props.status });
        if (fresh.length === 0) return;

        // Keep the newest few; each toast dismisses itself on its own timer...
        setToasts((current) => [...current, ...fresh].slice(-3));
        for (const toast of fresh) {
            const timer = setTimeout(
                () => {
                    timers.current.delete(timer);
                    dismiss(toast.id);
                },
                toast.tone === 'alert' ? 6000 : 4000,
            );
            timers.current.add(timer);
        }
    }, [page.flash, page.props.status]);

    useEffect(() => {
        const pending = timers.current;
        return () => pending.forEach(clearTimeout);
    }, []);

    return (
        <div
            className="pointer-events-none fixed top-16 left-1/2 z-50 flex w-full max-w-md -translate-x-1/2 flex-col gap-2 px-4"
            role="status"
            aria-live="polite"
        >
            {toasts.map((toast) => (
                <button
                    key={toast.id}
                    type="button"
                    onClick={() => dismiss(toast.id)}
                    className={`pointer-events-auto cursor-pointer rounded-lg px-4 py-3 text-left text-sm font-medium shadow-lg ring-1 backdrop-blur-md ${
                        toast.tone === 'notice'
                            ? 'bg-emerald-500/15 text-emerald-200 ring-emerald-500/30'
                            : 'bg-ruby-500/15 text-ruby-200 ring-ruby-500/30'
                    }`}
                >
                    {toast.message}
                </button>
            ))}
        </div>
    );
}
