import { Form, Link, usePage } from '@inertiajs/react';

import Toasts from '@/components/toasts';
import type { SharedProps } from '@/types';

const input =
    'w-full rounded-lg bg-white/[0.04] px-3.5 py-2.5 text-sm text-white ring-1 ring-white/15 transition-all placeholder:text-white/30 focus:bg-white/[0.06] focus:outline-2 focus:-outline-offset-1 focus:outline-ruby-500 max-sm:text-base/6';
const label = 'mb-2 block font-mono text-xs tracking-[0.2em] text-white/55 uppercase';

export default function Login() {
    const { conference } = usePage<SharedProps>().props;

    return (
        <div className="grid min-h-dvh bg-warm-900 font-sans text-white antialiased lg:grid-cols-2">
            <Toasts />

            <div className="relative isolate flex min-h-[260px] items-end overflow-hidden px-6 pt-24 pb-10 sm:px-10 lg:min-h-dvh lg:px-14 lg:py-14">
                <div
                    className="pointer-events-none absolute -top-40 -right-40 size-[26rem] rounded-full bg-ruby-600/30 blur-[140px]"
                    aria-hidden="true"
                />
                <img
                    src="/images/treasure_chest.webp"
                    alt="Treasure chest"
                    className="pointer-events-none absolute inset-0 size-full object-cover opacity-25 mix-blend-luminosity"
                />
                <div
                    className="pointer-events-none absolute inset-0 bg-linear-to-t from-warm-900 via-warm-900/70 to-warm-900/30"
                    aria-hidden="true"
                />
                <div className="relative max-w-md">
                    <Link href="/" className="mb-6 inline-block">
                        {conference.logo ? (
                            <img src={conference.logo} alt={conference.name} className="h-8" />
                        ) : (
                            <span className="text-sm font-semibold">{conference.short_name}</span>
                        )}
                    </Link>
                    <p className="mb-4 text-xs font-medium tracking-[0.2em] text-ruby-400 uppercase">
                        {conference.name} · {conference.city}
                    </p>
                    <h2 className="text-2xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-3xl lg:text-4xl">
                        Two hunts. One €3,000 chest. One sweet reward.
                    </h2>
                    <p className="mt-4 hidden max-w-[44ch] text-sm text-pretty text-white/70 sm:block sm:text-base">
                        Sign in with your conference credentials to start solving riddles across the city.
                    </p>
                </div>
            </div>

            <div className="relative flex items-center justify-center px-6 py-12 sm:px-10 sm:py-16">
                <div className="relative w-full max-w-xs">
                    <p className="mb-3 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">Authenticate</p>
                    <h1 className="font-serif text-3xl leading-[1.05] tracking-tight italic sm:text-4xl">Sign in.</h1>
                    <p className="mt-2 text-sm text-white/55">Welcome back, Rubyist.</p>

                    <Form action="/login" method="post" resetOnError={['password']} className="mt-8 space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <div>
                                    <label htmlFor="email" className={label}>
                                        Email
                                    </label>
                                    <input
                                        id="email"
                                        name="email"
                                        type="email"
                                        required
                                        autoFocus
                                        autoComplete="email"
                                        className={input}
                                    />
                                    {errors.email && <p className="mt-1 text-xs text-ruby-300">{errors.email}</p>}
                                </div>
                                <div>
                                    <label htmlFor="password" className={label}>
                                        Password
                                    </label>
                                    <input
                                        id="password"
                                        name="password"
                                        type="password"
                                        required
                                        autoComplete="current-password"
                                        className={input}
                                    />
                                    {errors.password && <p className="mt-1 text-xs text-ruby-300">{errors.password}</p>}
                                </div>
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="mt-2 w-full cursor-pointer rounded-lg bg-ruby-500 px-5 py-3 text-sm font-semibold text-white shadow-[0_8px_30px_-5px_rgba(227,8,24,0.5)] ring-1 ring-ruby-500 transition-colors hover:bg-ruby-400 disabled:opacity-60"
                                >
                                    {processing ? 'Signing in…' : 'Sign in →'}
                                </button>
                            </>
                        )}
                    </Form>

                    <p className="mt-8 text-xs text-white/40">
                        <Link href="/" className="transition-colors hover:text-white/70">
                            ← Back to home
                        </Link>
                    </p>
                </div>
            </div>
        </div>
    );
}
