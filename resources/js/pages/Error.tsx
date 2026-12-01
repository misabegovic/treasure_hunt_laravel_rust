import { Link, usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const COPY: Record<number, { heading: string; body: string }> = {
    404: {
        heading: 'Treasure Not Found',
        body: "This page doesn't exist. Maybe the clue led you somewhere else? Head back to the hunt and try again.",
    },
    403: {
        heading: 'Off Limits',
        body: "You don't have access to this page.",
    },
    419: {
        heading: 'Request Rejected',
        body: "Your request couldn't be processed. This can happen if your session expired. Please go back and try again.",
    },
    500: {
        heading: 'Something Went Wrong',
        body: "We hit an unexpected error. Don't worry, your adventure progress is safe. Try refreshing or head back to the home page.",
    },
};

export default function Error({ error }: Props) {
    const conference = (usePage<Partial<SharedProps>>().props.conference ?? null) as SharedProps['conference'] | null;
    const copy =
        COPY[error.status] ??
        (error.status >= 500
            ? COPY[500]
            : { heading: error.message, body: "Your request couldn't be processed. Please go back and try again." });

    return (
        <div className="flex min-h-dvh items-center justify-center bg-[#faf9f7] px-6 font-sans text-[#1a1a2e]">
            <main className="max-w-md text-center">
                <p className="mb-2 text-8xl leading-none font-extrabold text-ruby-500">{error.status}</p>
                <h1 className="mb-3 text-2xl font-bold">{copy.heading}</h1>
                <p className="mb-6 text-[0.95rem] leading-relaxed text-gray-500">{copy.body}</p>
                <Link
                    href="/"
                    className="inline-block rounded-lg bg-ruby-500 px-8 py-3 text-[0.95rem] font-semibold text-white transition-colors hover:bg-ruby-600"
                >
                    Back to Home
                </Link>
                {conference && (
                    <p className="mt-8 text-xs text-gray-400">
                        {conference.website_url ? (
                            <a href={conference.website_url} className="text-ruby-500">
                                {conference.name}
                            </a>
                        ) : (
                            conference.name
                        )}{' '}
                        &middot; {conference.city}
                    </p>
                )}
            </main>
        </div>
    );
}
