import { Link } from '@inertiajs/react';

import { Badge, ButtonLink, DeleteButton, Header, Table, humanize } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import type { Location } from '@/types';

export default function Index({ locations }: { locations: Location[] }) {
    return (
        <AdminLayout>
            <Header title="Locations">
                <ButtonLink href="/admin/locations/create">New Location</ButtonLink>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                {locations.length > 0 ? (
                    <Table headers={['Name', 'City', 'Country', 'Difficulty', 'Unlock Radius', 'Actions']}>
                        {locations.map((location) => (
                            <tr key={location.id} className="border-b border-gray-100 hover:bg-gray-50">
                                <td className="px-4 py-3">
                                    <Link
                                        href={`/admin/locations/${location.id}`}
                                        className="font-medium text-ruby-600 hover:text-ruby-700"
                                    >
                                        {location.name}
                                    </Link>
                                </td>
                                <td className="px-4 py-3 text-gray-600">{location.city}</td>
                                <td className="px-4 py-3 text-gray-600">{location.country}</td>
                                <td className="px-4 py-3">
                                    <Badge>{humanize(location.difficulty)}</Badge>
                                </td>
                                <td className="px-4 py-3 text-gray-600">
                                    {location.unlock_radius ? `${location.unlock_radius}m` : '-'}
                                </td>
                                <td className="px-4 py-3 text-right">
                                    <div className="flex items-center justify-end gap-2">
                                        <Link
                                            href={`/admin/locations/${location.id}/edit`}
                                            className="rounded bg-gray-100 px-3 py-1 text-xs font-semibold text-gray-600 transition-colors hover:bg-gray-200"
                                        >
                                            Edit
                                        </Link>
                                        <DeleteButton href={`/admin/locations/${location.id}`} small />
                                    </div>
                                </td>
                            </tr>
                        ))}
                    </Table>
                ) : (
                    <div className="py-12 text-center text-gray-500">
                        <p className="mb-4 text-lg">No locations found.</p>
                        <ButtonLink href="/admin/locations/create">Create your first location</ButtonLink>
                    </div>
                )}
            </div>
        </AdminLayout>
    );
}
