import { Form } from '@inertiajs/react';

import { ButtonLink, ErrorSummary, Field, Header, Select, Submit, TextArea, TextInput } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import type { Choice, Hunt } from '@/types';

interface Props {
    hunt: Hunt | null;
    statuses: Choice[];
    difficulties: Choice[];
    hunt_types: Choice[];
}

export default function HuntForm({ hunt, statuses, difficulties, hunt_types }: Props) {
    return (
        <AdminLayout>
            <Header title={hunt ? 'Edit Hunt' : 'New Hunt'}>
                <ButtonLink href="/admin/hunts" variant="secondary">
                    Back to Hunts
                </ButtonLink>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                <Form
                    action={hunt ? `/admin/hunts/${hunt.id}` : '/admin/hunts'}
                    method={hunt ? 'put' : 'post'}
                    className="space-y-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <ErrorSummary errors={errors} />
                            <TextInput
                                name="name"
                                label="Name *"
                                defaultValue={hunt?.name}
                                error={errors.name}
                                required
                            />
                            <TextArea
                                name="description"
                                label="Description"
                                defaultValue={hunt?.description}
                                error={errors.description}
                            />
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
                                <Select
                                    name="status"
                                    label="Status *"
                                    choices={statuses}
                                    defaultValue={hunt?.status ?? 'draft'}
                                    error={errors.status}
                                />
                                <Select
                                    name="difficulty"
                                    label="Difficulty *"
                                    choices={difficulties}
                                    defaultValue={hunt?.difficulty ?? 'easy'}
                                    error={errors.difficulty}
                                />
                                <Select
                                    name="hunt_type"
                                    label="Hunt Type *"
                                    choices={hunt_types}
                                    defaultValue={hunt?.hunt_type ?? 'for_fun'}
                                    error={errors.hunt_type}
                                />
                            </div>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <TextInput
                                    name="language"
                                    label="Language *"
                                    defaultValue={hunt?.language ?? 'en'}
                                    placeholder="e.g., en, fr, es"
                                    help="ISO 639-1 language code"
                                    error={errors.language}
                                />
                                <TextInput
                                    name="estimated_duration_min"
                                    label="Estimated Duration (minutes)"
                                    type="number"
                                    defaultValue={hunt?.estimated_duration_min}
                                    error={errors.estimated_duration_min}
                                />
                            </div>
                            <TextInput
                                name="tag_list"
                                label="Tags (comma-separated)"
                                defaultValue={hunt?.tags.join(', ')}
                                placeholder="e.g., outdoor, adventure, family-friendly"
                                help="Enter tags separated by commas"
                            />
                            <TextArea
                                name="completion_message"
                                label="Completion Message"
                                defaultValue={hunt?.completion_message}
                                placeholder="Custom message shown when users complete the hunt. Leave blank for default."
                                help="This message will be shown to users when they complete the hunt. Leave blank to use the default message."
                            />

                            <div className="space-y-6 border-t border-gray-200 pt-6">
                                <h2 className="text-lg font-semibold text-gray-900">Endgame / Treasure</h2>
                                <TextArea
                                    name="treasure_location"
                                    label="Treasure Location"
                                    rows={3}
                                    defaultValue={hunt?.treasure_location}
                                    placeholder="Address or description of where the storage box is hidden"
                                />
                                <TextInput
                                    name="treasure_access_code"
                                    label="Access Code / Combination"
                                    defaultValue={hunt?.treasure_access_code}
                                    placeholder="e.g., 4-digit code or key location"
                                />
                                <TextArea
                                    name="treasure_hint"
                                    label="Additional Hint"
                                    rows={2}
                                    defaultValue={hunt?.treasure_hint}
                                    placeholder="Optional extra clue to help find the exact spot"
                                />
                                <Field
                                    name="treasure_image"
                                    label="Treasure Photo"
                                    error={errors.treasure_image}
                                    help="Photo shown on the reveal screen so the finder knows exactly what they're looking for."
                                >
                                    {hunt?.treasure_image_path && (
                                        <img
                                            src={`/hunts/${hunt.id}/treasure-image`}
                                            alt="Current treasure photo"
                                            className="mb-2 max-h-40 rounded-lg border border-gray-200"
                                        />
                                    )}
                                    <input
                                        id="treasure_image"
                                        name="treasure_image"
                                        type="file"
                                        accept="image/*"
                                        className="block text-sm text-gray-700"
                                    />
                                </Field>
                            </div>

                            <Submit
                                label={hunt ? 'Update Hunt' : 'Create Hunt'}
                                cancel={hunt ? `/admin/hunts/${hunt.id}` : '/admin/hunts'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </div>
        </AdminLayout>
    );
}
