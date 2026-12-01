export function ArrowRight({ className = 'size-4' }: { className?: string }) {
    return (
        <svg
            className={`${className} transition-transform group-hover:translate-x-0.5`}
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
        >
            <path d="M3 8h10m0 0L9 4m4 4l-4 4" />
        </svg>
    );
}

export function ChevronLeft() {
    return (
        <svg
            className="size-3.5"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
        >
            <path d="M10 4L6 8l4 4" />
        </svg>
    );
}

export function ChevronRight() {
    return (
        <svg
            className="size-3.5 text-white/40 group-hover:text-white"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
        >
            <path d="M6 4l4 4-4 4" />
        </svg>
    );
}

export function Play() {
    return (
        <svg className="size-4" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d="M8 5v14l11-7z" />
        </svg>
    );
}

export function Check({ className = 'size-3.5' }: { className?: string }) {
    return (
        <svg
            className={className}
            viewBox="0 0 12 12"
            fill="none"
            stroke="currentColor"
            strokeWidth="3"
            aria-hidden="true"
        >
            <path d="M2.5 6L5 8.5 9.5 3.5" />
        </svg>
    );
}

export function Pin({ className = 'size-5' }: { className?: string }) {
    return (
        <svg
            className={className}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
        >
            <path d="M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0118 0z" />
            <circle cx="12" cy="10" r="3" />
        </svg>
    );
}

export function Bulb() {
    return (
        <svg
            className="size-3.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
        >
            <path d="M9 21h6m-3-18a7 7 0 00-4 12.7V18h8v-2.3A7 7 0 0012 3z" />
        </svg>
    );
}
