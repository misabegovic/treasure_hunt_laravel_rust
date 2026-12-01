import { Form } from '@inertiajs/react';

import { ButtonLink, ErrorSummary, Header, Select, Submit, TextArea, TextInput } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import type { Choice, Location } from '@/types';

export default function LocationForm({
    location,
    difficulties,
}: {
    location: Location | null;
    difficulties: Choice[];
}) {
    return (
        <AdminLayout>
            <Header title={location ? 'Edit Location' : 'New Location'}>
                <ButtonLink href="/admin/locations" variant="secondary">
                    Back to Locations
                </ButtonLink>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                <Form
                    action={location ? `/admin/locations/${location.id}` : '/admin/locations'}
                    method={location ? 'put' : 'post'}
                    className="space-y-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <ErrorSummary errors={errors} />
                            <TextInput
                                name="name"
                                label="Name *"
                                defaultValue={location?.name}
                                error={errors.name}
                                required
                            />
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <TextInput
                                    name="lat"
                                    label="Latitude *"
                                    type="number"
                                    step="any"
                                    defaultValue={location?.lat}
                                    error={errors.lat}
                                    required
                                />
                                <TextInput
                                    name="long"
                                    label="Longitude *"
                                    type="number"
                                    step="any"
                                    defaultValue={location?.long}
                                    error={errors.long}
                                    required
                                />
                            </div>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <TextInput
                                    name="country"
                                    label="Country *"
                                    defaultValue={location?.country}
                                    error={errors.country}
                                    required
                                />
                                <TextInput
                                    name="city"
                                    label="City *"
                                    defaultValue={location?.city}
                                    error={errors.city}
                                    required
                                />
                            </div>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <Select
                                    name="difficulty"
                                    label="Difficulty *"
                                    choices={difficulties}
                                    defaultValue={location?.difficulty ?? 'easy'}
                                    error={errors.difficulty}
                                />
                                <TextInput
                                    name="unlock_radius"
                                    label="Unlock Radius (meters)"
                                    type="number"
                                    defaultValue={location?.unlock_radius}
                                    error={errors.unlock_radius}
                                />
                            </div>
                            <TextArea name="description" label="Description" defaultValue={location?.description} />
                            <TextArea name="reasoning" label="Reasoning" defaultValue={location?.reasoning} />
                            <TextInput
                                name="tag_list"
                                label="Tags (comma-separated)"
                                defaultValue={location?.tags.join(', ')}
                                placeholder="e.g., outdoor, park, family-friendly"
                                help="Enter tags separated by commas"
                            />
                            <Submit
                                label={location ? 'Update Location' : 'Create Location'}
                                cancel={location ? `/admin/locations/${location.id}` : '/admin/locations'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </div>
        </AdminLayout>
    );
}
