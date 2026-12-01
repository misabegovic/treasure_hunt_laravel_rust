import { Form, Link } from '@inertiajs/react';

import AppLayout from '@/layouts/app-layout';

const card = 'rounded-3xl bg-white/[0.03] p-6 ring-1 ring-white/10 sm:p-7';
const label = 'mb-2 block font-mono text-xs tracking-[0.2em] text-white/55 uppercase';

export default function Create() {
    return (
        <AppLayout>
            <div className="relative isolate min-h-dvh overflow-hidden">
                <div
                    className="pointer-events-none absolute -top-40 -right-40 size-[24rem] rounded-full bg-ruby-600/25 blur-[120px] sm:size-[32rem] sm:blur-[140px]"
                    aria-hidden="true"
                />
                <div className="relative mx-auto max-w-lg px-5 pt-10 pb-20 sm:px-7 sm:pt-16">
                    <header className="mb-10">
                        <p className="mb-3 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">Crew</p>
                        <h1 className="font-serif text-4xl leading-[1.05] tracking-tight italic sm:text-5xl">
                            Team up.
                        </h1>
                        <p className="mt-3 max-w-[50ch] text-sm text-white/55 sm:text-base">
                            Form a squad to share progress and split the search. Solo works too.
                        </p>
                    </header>

                    <section className={`${card} mb-5`}>
                        <h2 className="mb-5 font-serif text-xl tracking-tight italic sm:text-2xl">Create a team.</h2>
                        <Form action="/team" method="post" className="space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label htmlFor="name" className={label}>
                                            Team name
                                        </label>
                                        <input
                                            id="name"
                                            name="name"
                                            maxLength={50}
                                            autoFocus
                                            placeholder="e.g. Ruby Hunters"
                                            className="w-full rounded-lg bg-white/[0.04] px-3.5 py-2.5 text-sm text-white ring-1 ring-white/15 transition-all placeholder:text-white/30 focus:bg-white/[0.06] focus:outline-2 focus:-outline-offset-1 focus:outline-ruby-500 max-sm:text-base/6"
                                        />
                                        {errors.name && <p className="mt-1 text-xs text-ruby-300">{errors.name}</p>}
                                    </div>
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="mt-1 w-full cursor-pointer rounded-lg bg-ruby-500 px-5 py-3 text-sm font-semibold text-white shadow-[0_8px_30px_-5px_rgba(227,8,24,0.5)] ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400 disabled:opacity-60"
                                    >
                                        Create team →
                                    </button>
                                </>
                            )}
                        </Form>
                    </section>

                    <div className="relative my-6 flex items-center" aria-hidden="true">
                        <div className="h-px flex-1 bg-white/10" />
                        <span className="px-3 font-mono text-[10px] tracking-[0.3em] text-white/40 uppercase">or</span>
                        <div className="h-px flex-1 bg-white/10" />
                    </div>

                    <section className={card}>
                        <h2 className="mb-5 font-serif text-xl tracking-tight italic sm:text-2xl">Join with code.</h2>
                        <Form action="/team/membership" method="post" className="space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label htmlFor="invite_code" className={label}>
                                            Invite code
                                        </label>
                                        <input
                                            id="invite_code"
                                            name="invite_code"
                                            maxLength={6}
                                            placeholder="ABC123"
                                            className="w-full rounded-lg bg-white/[0.04] px-3.5 py-3 text-center font-mono text-lg tracking-[0.4em] text-white uppercase ring-1 ring-white/15 transition-all placeholder:text-white/25 focus:bg-white/[0.06] focus:outline-2 focus:-outline-offset-1 focus:outline-ruby-500"
                                        />
                                        {errors.invite_code && (
                                            <p className="mt-1 text-xs text-ruby-300">{errors.invite_code}</p>
                                        )}
                                    </div>
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="mt-1 w-full cursor-pointer rounded-lg bg-white/[0.05] px-5 py-3 text-sm font-semibold text-white/90 ring-1 ring-white/15 transition-colors hover:bg-white/[0.08] hover:text-white hover:ring-white/25 disabled:opacity-60"
                                    >
                                        Join team →
                                    </button>
                                </>
                            )}
                        </Form>
                    </section>

                    <p className="mt-8 text-center text-xs text-white/45">
                        Teams are optional — you can also{' '}
                        <Link
                            href="/dashboard"
                            className="text-ruby-300 underline-offset-4 transition-colors hover:text-ruby-200 hover:underline"
                        >
                            play solo
                        </Link>
                        .
                    </p>
                </div>
            </div>
        </AppLayout>
    );
}
