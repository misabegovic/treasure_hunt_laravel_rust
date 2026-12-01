import { Form, usePage } from '@inertiajs/react';

import { ButtonLink, Card, ErrorSummary, Header, Submit, TextArea } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';

interface Results {
    created: { email: string; password: string }[];
    failed: { email: string; errors: string[] }[];
}

export default function Import() {
    const results = (usePage().flash as { import?: Results }).import;

    return (
        <AdminLayout>
            <Header title={results ? 'Import Results' : 'Bulk Import Attendees'}>
                <ButtonLink href="/admin/attendees" variant="secondary">
                    {results ? 'View All Attendees' : 'Back to Attendees'}
                </ButtonLink>
            </Header>

            {results ? (
                <>
                    {results.created.length > 0 && (
                        <Card className="mb-8">
                            <h2 className="mb-4 text-lg font-semibold text-green-800">
                                Created ({results.created.length})
                            </h2>
                            <div className="overflow-x-auto">
                                <table className="w-full font-mono text-sm">
                                    <thead>
                                        <tr className="border-b-2 border-gray-200 text-left text-gray-500">
                                            <th className="px-4 py-2">Email</th>
                                            <th className="px-4 py-2">Password</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {results.created.map((entry) => (
                                            <tr key={entry.email} className="border-b border-gray-100">
                                                <td className="px-4 py-2">{entry.email}</td>
                                                <td className="px-4 py-2 select-all">{entry.password}</td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                            <p className="mt-4 text-sm font-semibold text-amber-700">
                                Copy the passwords now — they cannot be retrieved later.
                            </p>
                        </Card>
                    )}
                    {results.failed.length > 0 && (
                        <div className="mb-8 rounded-lg border border-red-200 bg-red-50 p-6 shadow-md">
                            <h2 className="mb-4 text-lg font-semibold text-red-800">
                                Errors ({results.failed.length})
                            </h2>
                            <ul className="space-y-1 text-sm">
                                {results.failed.map((entry) => (
                                    <li key={entry.email}>
                                        <span className="font-mono text-red-900">{entry.email}</span>{' '}
                                        <span className="text-red-700">— {entry.errors.join(', ')}</span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <ButtonLink href="/admin/attendees/import" variant="secondary">
                        Import More
                    </ButtonLink>
                </>
            ) : (
                <div className="max-w-2xl rounded-lg bg-white p-6 shadow-md">
                    <p className="mb-6 text-gray-600">
                        Enter email addresses, one per line. A random password will be generated for each.
                    </p>
                    <Form action="/admin/attendees/import" method="post" className="space-y-6">
                        {({ errors, processing }) => (
                            <>
                                <ErrorSummary errors={errors} />
                                <TextArea
                                    name="emails"
                                    label="Email Addresses"
                                    rows={12}
                                    placeholder={'alice@example.com\nbob@example.com\ncharlie@example.com'}
                                    help="Separate emails by newlines, commas, or semicolons. Duplicates are automatically removed."
                                />
                                <Submit label="Import Attendees" cancel="/admin/attendees" processing={processing} />
                            </>
                        )}
                    </Form>
                </div>
            )}
        </AdminLayout>
    );
}
