import { router } from '@inertiajs/react';

import { ButtonLink, Card, Header } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';

interface Props {
    stats: Record<string, number>;
    flagged_users: { id: number; name: string; email: string; flag_reason: string | null; flagged_at: string }[];
}

export default function Dashboard({ stats, flagged_users }: Props) {
    const cards: { title: string; numbers: [string, number, boolean][]; action?: [string, string] }[] = [
        {
            title: 'Users',
            numbers: [
                ['Total Users', stats.users_total, true],
                ['Admin Users', stats.users_admin, false],
            ],
        },
        {
            title: 'Locations',
            numbers: [
                ['Total Locations', stats.locations_total, true],
                ['Unique Tags', stats.locations_tags, false],
            ],
            action: ['Manage Locations →', '/admin/locations'],
        },
        {
            title: 'Hunts',
            numbers: [
                ['Total Hunts', stats.hunts_total, true],
                ['Draft', stats.hunts_draft, false],
                ['Approved', stats.hunts_approved, false],
                ['Archived', stats.hunts_archived, false],
                ['Unique Tags', stats.hunts_tags, false],
            ],
            action: ['Manage Hunts →', '/admin/hunts'],
        },
        {
            title: 'Clues',
            numbers: [['Total Clues', stats.clues_total, true]],
            action: ['Manage Clues →', '/admin/clues'],
        },
        {
            title: 'Adventures',
            numbers: [
                ['Total Adventures', stats.adventures_total, true],
                ['In Progress', stats.adventures_in_progress, false],
                ['Completed', stats.adventures_completed, false],
            ],
        },
    ];

    return (
        <AdminLayout>
            <Header title="Dashboard" />

            <div className="mb-8 grid grid-cols-1 gap-6 md:grid-cols-2 xl:grid-cols-3">
                {cards.map((card) => (
                    <Card key={card.title} title={card.title}>
                        {card.numbers.map(([label, number, primary]) =>
                            primary ? (
                                <p key={label} className="mb-2 text-gray-600">
                                    {label}: <strong className="text-2xl text-gray-900">{number}</strong>
                                </p>
                            ) : (
                                <p key={label} className="text-sm text-gray-500">
                                    {label}: <strong>{number}</strong>
                                </p>
                            ),
                        )}
                        {card.action && (
                            <div className="mt-4">
                                <ButtonLink href={card.action[1]}>{card.action[0]}</ButtonLink>
                            </div>
                        )}
                    </Card>
                ))}
            </div>

            {flagged_users.length > 0 && (
                <div className="mb-8 rounded-lg border border-red-200 bg-red-50 p-6 shadow-md">
                    <h2 className="mb-4 text-lg font-semibold text-red-900">Flagged Users ({flagged_users.length})</h2>
                    <div className="overflow-x-auto">
                        <table className="w-full text-sm">
                            <thead>
                                <tr className="border-b border-red-200 text-left text-red-800">
                                    <th className="py-2 pr-4">User</th>
                                    <th className="py-2 pr-4">Reason</th>
                                    <th className="py-2 pr-4">Flagged At</th>
                                    <th className="py-2 text-right">Action</th>
                                </tr>
                            </thead>
                            <tbody>
                                {flagged_users.map((user) => (
                                    <tr key={user.id} className="border-b border-red-100">
                                        <td className="py-2 pr-4 text-gray-900">
                                            {user.name} ({user.email})
                                        </td>
                                        <td className="py-2 pr-4 text-gray-700">{user.flag_reason}</td>
                                        <td className="py-2 pr-4 text-gray-500">
                                            {new Date(user.flagged_at).toUTCString()}
                                        </td>
                                        <td className="py-2 text-right">
                                            <button
                                                type="button"
                                                onClick={() => router.delete(`/admin/attendees/${user.id}/flag`)}
                                                className="cursor-pointer rounded bg-green-600 px-3 py-1 text-sm font-semibold text-white transition-colors hover:bg-green-700"
                                            >
                                                Unflag
                                            </button>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </div>
            )}

            <Card title="Quick Actions">
                <div className="flex flex-wrap gap-3">
                    <ButtonLink href="/admin/locations/create">Create New Location</ButtonLink>
                    <ButtonLink href="/admin/hunts/create">Create New Hunt</ButtonLink>
                    <ButtonLink href="/admin/clues/create">Create New Clue</ButtonLink>
                </div>
            </Card>
        </AdminLayout>
    );
}
