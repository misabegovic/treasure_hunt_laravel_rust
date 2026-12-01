import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '@/layouts/app-layout';
import { pluralize } from '@/lib/format';
import type { Progress, SharedProps } from '@/types';

interface Props {
    team: { id: number; name: string; invite_code: string };
    has_completed: boolean;
    members: { id: number; name: string }[];
    progress: { name: string; progress: Progress; completed: boolean }[];
}

const card = 'mb-5 rounded-3xl bg-white/[0.03] p-6 ring-1 ring-white/10 sm:p-7';
const small =
    'inline-flex cursor-pointer items-center rounded-md px-3 py-1.5 text-xs font-semibold text-white/80 ring-1 ring-white/15 transition-all hover:bg-white/5 hover:text-white hover:ring-white/30';

export default function Show({ team, has_completed, members, progress }: Props) {
    const { auth } = usePage<SharedProps>().props;
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        await navigator.clipboard?.writeText(team.invite_code);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
    };

    const leave = () => {
        if (window.confirm(`Leave ${team.name}?`)) router.delete('/team/membership');
    };

    return (
        <AppLayout>
            <div className="relative isolate min-h-dvh overflow-hidden">
                <div
                    className="pointer-events-none absolute -top-40 -right-40 size-[24rem] rounded-full bg-ruby-600/25 blur-[120px] sm:size-[32rem] sm:blur-[140px]"
                    aria-hidden="true"
                />
                <div className="relative mx-auto max-w-2xl px-5 pt-10 pb-20 sm:px-7 sm:pt-16">
                    <header className="mb-10">
                        <p className="mb-3 font-mono text-[10px] tracking-[0.3em] text-ruby-400 uppercase">Crew</p>
                        <h1 className="font-serif text-4xl leading-[1.05] tracking-tight text-balance italic sm:text-5xl">
                            {team.name}
                        </h1>
                        <p className="mt-3 text-sm text-white/55">{pluralize(members.length, 'explorer')} aboard</p>
                    </header>

                    <section className={card}>
                        <p className="mb-3 font-mono text-[10px] tracking-[0.3em] text-white/45 uppercase">
                            Invite code
                        </p>
                        <div className="flex flex-wrap items-center gap-3 sm:gap-4">
                            <code className="font-mono text-3xl font-bold tracking-[0.3em] text-ruby-300 select-all sm:text-4xl">
                                {team.invite_code}
                            </code>
                            <div className="ml-auto flex gap-2">
                                <button type="button" onClick={copy} className={small}>
                                    {copied ? 'Copied' : 'Copy'}
                                </button>
                                <Form action="/team/invite-code" method="put" className="contents">
                                    <button type="submit" className={small}>
                                        Regenerate
                                    </button>
                                </Form>
                            </div>
                        </div>
                        <p className="mt-4 text-xs text-white/45">
                            Share this code so other Rubyists can join your crew.
                        </p>
                    </section>

                    <section className={card}>
                        <p className="mb-4 font-mono text-[10px] tracking-[0.3em] text-white/45 uppercase">Members</p>
                        <ul role="list" className="divide-y divide-white/5">
                            {members.map((member) => (
                                <li key={member.id} className="flex items-center justify-between gap-3 py-3">
                                    <div className="flex min-w-0 items-center gap-3">
                                        <div className="flex size-9 shrink-0 items-center justify-center rounded-full bg-ruby-500/15 text-sm font-semibold text-ruby-200 ring-1 ring-ruby-500/30">
                                            {member.name.charAt(0).toUpperCase()}
                                        </div>
                                        <span className="truncate text-sm font-medium text-white/85 sm:text-base">
                                            {member.name}
                                        </span>
                                    </div>
                                    {member.id === auth.user?.id && (
                                        <span className="rounded-md bg-ruby-500/20 px-2 py-0.5 text-[10px] font-semibold tracking-wider whitespace-nowrap text-ruby-300 uppercase ring-1 ring-ruby-500/30">
                                            You
                                        </span>
                                    )}
                                </li>
                            ))}
                        </ul>
                    </section>

                    {progress.length > 0 && (
                        <section className={card}>
                            <p className="mb-4 font-mono text-[10px] tracking-[0.3em] text-white/45 uppercase">
                                Hunt progress
                            </p>
                            <div className="space-y-5">
                                {progress.map((hunt) => (
                                    <div key={hunt.name}>
                                        <div className="mb-2 flex items-baseline justify-between gap-3 text-sm">
                                            <span className="truncate font-serif text-base text-white/90 italic sm:text-lg">
                                                {hunt.name}
                                            </span>
                                            <span className="font-mono text-xs whitespace-nowrap text-white/55 tabular-nums">
                                                {hunt.progress.solved}/{hunt.progress.total}
                                                {hunt.completed && (
                                                    <span className="ml-2 inline-flex items-center rounded-md bg-emerald-500/15 px-2 py-0.5 text-[10px] font-semibold tracking-wider text-emerald-300 uppercase ring-1 ring-emerald-500/30">
                                                        Finished
                                                    </span>
                                                )}
                                            </span>
                                        </div>
                                        <div
                                            className="relative h-1.5 w-full overflow-hidden rounded-full bg-white/8"
                                            role="progressbar"
                                            aria-valuenow={hunt.progress.solved}
                                            aria-valuemin={0}
                                            aria-valuemax={hunt.progress.total}
                                            aria-label={`${hunt.name} progress`}
                                        >
                                            <div
                                                className="absolute inset-y-0 left-0 w-(--p) rounded-full bg-linear-to-r from-ruby-500 to-ruby-400"
                                                style={{ '--p': `${hunt.progress.pct}%` } as React.CSSProperties}
                                            />
                                        </div>
                                    </div>
                                ))}
                            </div>
                        </section>
                    )}

                    <div className="mt-10 text-center">
                        {has_completed ? (
                            <p className="text-xs text-white/40">You can't leave a team that has claimed treasure.</p>
                        ) : (
                            <button
                                type="button"
                                onClick={leave}
                                className="cursor-pointer px-4 py-2 text-xs text-white/45 transition-colors hover:text-ruby-300"
                            >
                                Leave team
                            </button>
                        )}
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
