import { Link } from '@inertiajs/react';

import { Badge, ButtonLink, DeleteButton, Header, STATUS_TONES, Table, humanize } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import type { Hunt } from '@/types';

export default function Index({ hunts }: { hunts: Hunt[] }) {
    return (
        <AdminLayout>
            <Header title="Hunts">
                <ButtonLink href="/admin/hunts/create">New Hunt</ButtonLink>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                {hunts.length > 0 ? (
                    <Table headers={['Name', 'Status', 'Type', 'Difficulty', 'Language', 'Actions']}>
                        {hunts.map((hunt) => (
                            <tr key={hunt.id} className="border-b border-gray-100 hover:bg-gray-50">
                                <td className="px-4 py-3">
                                    <Link
                                        href={`/admin/hunts/${hunt.id}`}
                                        className="font-medium text-ruby-600 hover:text-ruby-700"
                                    >
                                        {hunt.name}
                                    </Link>
                                </td>
                                <td className="px-4 py-3">
                                    <Badge tone={STATUS_TONES[hunt.status]}>{humanize(hunt.status)}</Badge>
                                </td>
                                <td className="px-4 py-3">
                                    <Badge>{humanize(hunt.hunt_type)}</Badge>
                                </td>
                                <td className="px-4 py-3">
                                    <Badge>{humanize(hunt.difficulty)}</Badge>
                                </td>
                                <td className="px-4 py-3 text-gray-600">{hunt.language.toUpperCase()}</td>
                                <td className="px-4 py-3 text-right">
                                    <div className="flex items-center justify-end gap-2">
                                        <Link
                                            href={`/admin/hunts/${hunt.id}/edit`}
                                            className="rounded bg-gray-100 px-3 py-1 text-xs font-semibold text-gray-600 transition-colors hover:bg-gray-200"
                                        >
                                            Edit
                                        </Link>
                                        <DeleteButton href={`/admin/hunts/${hunt.id}`} small />
                                    </div>
                                </td>
                            </tr>
                        ))}
                    </Table>
                ) : (
                    <div className="py-12 text-center text-gray-500">
                        <p className="mb-4 text-lg">No hunts found.</p>
                        <ButtonLink href="/admin/hunts/create">Create your first hunt</ButtonLink>
                    </div>
                )}
            </div>
        </AdminLayout>
    );
}
