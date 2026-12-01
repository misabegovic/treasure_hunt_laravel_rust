import { Link } from '@inertiajs/react';

import { Card } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';
import type { Progress } from '@/types';

interface Props {
    team: { id: number; name: string; invite_code: string; created_at: string };
    members: { email: string; joined_at: string | null }[];
    progress: { name: string; progress: Progress; completed: boolean }[];
}

export default function Show({ team, members, progress }: Props) {
    return (
        <AdminLayout>
            <Link href="/admin/teams" className="mb-4 inline-block text-sm text-gray-600 hover:text-gray-900">
                ← Back to Teams
            </Link>
            <div className="mb-8 flex flex-wrap items-start justify-between gap-3 rounded-lg bg-white p-6 shadow-md">
                <div>
                    <h1 className="text-2xl font-semibold text-gray-900">{team.name}</h1>
                    <p className="mt-1 text-gray-600">
                        Invite code: <code className="font-mono">{team.invite_code}</code>
                    </p>
                </div>
                <span className="text-sm text-gray-500">
                    Created {formatDate(team.created_at, { dateStyle: 'medium', timeStyle: 'short' })}
                </span>
            </div>
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
                <Card title={`Members (${members.length})`}>
                    <ul className="divide-y divide-gray-100">
                        {members.map((member) => (
                            <li key={member.email} className="flex justify-between gap-3 py-2">
                                <span className="text-gray-900">{member.email}</span>
                                {member.joined_at && (
                                    <span className="text-sm text-gray-500">
                                        joined {formatDate(member.joined_at, { month: 'short', day: 'numeric' })}
                                    </span>
                                )}
                            </li>
                        ))}
                    </ul>
                </Card>
                <Card title="Hunt Progress">
                    {progress.length === 0 && <p className="text-gray-500">No hunts started yet.</p>}
                    {progress.map((hunt) => (
                        <div key={hunt.name} className="mb-4">
                            <div className="mb-1 flex justify-between text-sm">
                                <span className="font-medium text-gray-900">{hunt.name}</span>
                                <span className="text-gray-600">
                                    {hunt.progress.solved}/{hunt.progress.total}
                                    {hunt.completed && (
                                        <span className="ml-2 rounded bg-green-50 px-2 py-0.5 text-xs font-semibold text-green-700">
                                            Completed
                                        </span>
                                    )}
                                </span>
                            </div>
                            <div className="h-2 w-full overflow-hidden rounded-full bg-gray-100">
                                <div
                                    className="h-full w-(--p) rounded-full bg-ruby-600"
                                    style={{ '--p': `${hunt.progress.pct}%` } as React.CSSProperties}
                                />
                            </div>
                        </div>
                    ))}
                </Card>
            </div>
        </AdminLayout>
    );
}
