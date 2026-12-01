import { usePage } from '@inertiajs/react';

import { ButtonLink, DeleteButton, Header, Table } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';

interface Attendee {
    id: number;
    name: string | null;
    email: string;
    registered_at: string;
    adventures: number;
}

export default function Index({ attendees }: { attendees: Attendee[] }) {
    const credentials = (usePage().flash as { credentials?: { email: string; password: string } }).credentials;

    return (
        <AdminLayout>
            <Header title="Attendees">
                <span className="text-sm text-gray-500">{attendees.length} registered</span>
                <ButtonLink href="/admin/attendees/create">Add Single</ButtonLink>
                <ButtonLink href="/admin/attendees/import" variant="secondary">
                    Bulk Import
                </ButtonLink>
            </Header>

            {credentials && (
                <div className="mb-6 rounded-lg border border-green-200 bg-green-50 p-4 text-green-800">
                    Attendee {credentials.email} created. Password:{' '}
                    <code className="font-mono font-semibold select-all">{credentials.password}</code>
                    <p className="mt-1 text-sm font-semibold text-amber-700">
                        Copy the password now — it cannot be retrieved later.
                    </p>
                </div>
            )}

            <div className="rounded-lg bg-white p-6 shadow-md">
                {attendees.length > 0 ? (
                    <Table headers={['Name', 'Email', 'Registered', 'Adventures', 'Actions']}>
                        {attendees.map((attendee) => (
                            <tr key={attendee.id} className="border-b border-gray-100 hover:bg-gray-50">
                                <td className="px-4 py-3 text-gray-900">{attendee.name ?? '—'}</td>
                                <td className="px-4 py-3 text-gray-600">{attendee.email}</td>
                                <td className="px-4 py-3 text-gray-600">{formatDate(attendee.registered_at)}</td>
                                <td className="px-4 py-3 text-gray-600">{attendee.adventures}</td>
                                <td className="px-4 py-3 text-right">
                                    <DeleteButton
                                        href={`/admin/attendees/${attendee.id}`}
                                        confirm={`Remove ${attendee.email}?`}
                                        label="Remove"
                                        small
                                    />
                                </td>
                            </tr>
                        ))}
                    </Table>
                ) : (
                    <div className="py-12 text-center text-gray-500">
                        <p className="mb-4 text-lg">No attendees registered yet.</p>
                        <ButtonLink href="/admin/attendees/create">Add first attendee</ButtonLink>
                    </div>
                )}
            </div>
        </AdminLayout>
    );
}
