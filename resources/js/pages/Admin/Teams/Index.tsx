import { Link } from '@inertiajs/react';

import { Header, Table } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';

interface TeamRow {
    id: number;
    name: string;
    invite_code: string;
    member_count: number;
    created_at: string;
}

export default function Index({ teams }: { teams: TeamRow[] }) {
    return (
        <AdminLayout>
            <Header title="Teams">
                <span className="text-sm text-gray-500">{teams.length} total</span>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                <Table
                    headers={['Name', 'Members', 'Invite Code', 'Created', '']}
                    empty={teams.length === 0 && <p className="py-12 text-center text-gray-500">No teams yet.</p>}
                >
                    {teams.map((team) => (
                        <tr key={team.id} className="border-b border-gray-100 hover:bg-gray-50">
                            <td className="px-4 py-3 font-medium text-gray-900">{team.name}</td>
                            <td className="px-4 py-3 text-gray-600">{team.member_count}</td>
                            <td className="px-4 py-3 font-mono text-gray-600">{team.invite_code}</td>
                            <td className="px-4 py-3 text-gray-600">
                                {formatDate(team.created_at, { dateStyle: 'medium', timeStyle: 'short' })}
                            </td>
                            <td className="px-4 py-3 text-right">
                                <Link
                                    href={`/admin/teams/${team.id}`}
                                    className="text-sm font-semibold text-ruby-600 hover:text-ruby-700"
                                >
                                    View
                                </Link>
                            </td>
                        </tr>
                    ))}
                </Table>
            </div>
        </AdminLayout>
    );
}
