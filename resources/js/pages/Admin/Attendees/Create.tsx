import { Form } from '@inertiajs/react';

import { ButtonLink, ErrorSummary, Header, Submit, TextInput } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';

export default function Create() {
    return (
        <AdminLayout>
            <Header title="Add Attendee">
                <ButtonLink href="/admin/attendees" variant="secondary">
                    Back to Attendees
                </ButtonLink>
            </Header>
            <div className="max-w-2xl rounded-lg bg-white p-6 shadow-md">
                <Form action="/admin/attendees" method="post" className="space-y-6">
                    {({ errors, processing }) => (
                        <>
                            <ErrorSummary errors={errors} />
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <TextInput name="first_name" label="First Name" />
                                <TextInput name="last_name" label="Last Name" />
                            </div>
                            <TextInput
                                name="email"
                                label="Email"
                                type="email"
                                required
                                help="A random password will be auto-generated"
                                error={errors.email}
                            />
                            <Submit label="Create Attendee" cancel="/admin/attendees" processing={processing} />
                        </>
                    )}
                </Form>
            </div>
        </AdminLayout>
    );
}
