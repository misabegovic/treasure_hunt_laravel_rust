import { Link } from '@inertiajs/react';

import { Badge, ButtonLink, DeleteButton, Header, Muted, Table, humanize } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import { truncate } from '@/lib/format';
import type { Clue } from '@/types';

export default function Index({ clues }: { clues: Clue[] }) {
    return (
        <AdminLayout>
            <Header title="Clues">
                <ButtonLink href="/admin/clues/create">New Clue</ButtonLink>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                {clues.length > 0 ? (
                    <Table headers={['Hunt', 'Location', 'Riddle', 'Difficulty', 'Actions']}>
                        {clues.map((clue) => {
                            const text = clue.riddle || clue.description;
                            return (
                                <tr key={clue.id} className="border-b border-gray-100 hover:bg-gray-50">
                                    <td className="px-4 py-3">
                                        <Link
                                            href={`/admin/hunts/${clue.hunt_id}`}
                                            className="font-medium text-ruby-600 hover:text-ruby-700"
                                        >
                                            {clue.hunt?.name}
                                        </Link>
                                    </td>
                                    <td className="px-4 py-3">
                                        <Link
                                            href={`/admin/locations/${clue.location_id}`}
                                            className="text-ruby-600 hover:text-ruby-700"
                                        >
                                            {clue.location?.name}
                                        </Link>
                                    </td>
                                    <td className="px-4 py-3 text-gray-600">
                                        <Link href={`/admin/clues/${clue.id}`} className="hover:text-gray-900">
                                            {text ? truncate(text, 50) : <Muted>No riddle</Muted>}
                                        </Link>
                                    </td>
                                    <td className="px-4 py-3">
                                        <Badge>{humanize(clue.difficulty)}</Badge>
                                    </td>
                                    <td className="px-4 py-3 text-right">
                                        <div className="flex items-center justify-end gap-2">
                                            <Link
                                                href={`/admin/clues/${clue.id}/edit`}
                                                className="rounded bg-gray-100 px-3 py-1 text-xs font-semibold text-gray-600 transition-colors hover:bg-gray-200"
                                            >
                                                Edit
                                            </Link>
                                            <DeleteButton href={`/admin/clues/${clue.id}`} small />
                                        </div>
                                    </td>
                                </tr>
                            );
                        })}
                    </Table>
                ) : (
                    <div className="py-12 text-center text-gray-500">
                        <p className="mb-4 text-lg">No clues found.</p>
                        <ButtonLink href="/admin/clues/create">Create your first clue</ButtonLink>
                    </div>
                )}
            </div>
        </AdminLayout>
    );
}
