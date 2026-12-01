import { Form } from '@inertiajs/react';

import { ButtonLink, ErrorSummary, Header, Select, Submit, TextArea, TextInput } from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import type { Choice, Clue } from '@/types';

interface Props {
    clue: Clue | null;
    hunt_id: number | null;
    hunts: Choice[];
    locations: Choice[];
    difficulties: Choice[];
}

export default function ClueForm({ clue, hunt_id, hunts, locations, difficulties }: Props) {
    return (
        <AdminLayout>
            <Header title={clue ? 'Edit Clue' : 'New Clue'}>
                <ButtonLink href="/admin/clues" variant="secondary">
                    Back to Clues
                </ButtonLink>
            </Header>
            <div className="rounded-lg bg-white p-6 shadow-md">
                <Form
                    action={clue ? `/admin/clues/${clue.id}` : '/admin/clues'}
                    method={clue ? 'put' : 'post'}
                    className="space-y-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <ErrorSummary errors={errors} />
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <Select
                                    name="hunt_id"
                                    label="Hunt *"
                                    choices={hunts}
                                    defaultValue={clue?.hunt_id ?? hunt_id}
                                    prompt="Select a hunt"
                                    error={errors.hunt_id}
                                />
                                <Select
                                    name="location_id"
                                    label="Location *"
                                    choices={locations}
                                    defaultValue={clue?.location_id}
                                    prompt="Select a location"
                                    error={errors.location_id}
                                />
                            </div>
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <TextInput
                                    name="title"
                                    label="Title"
                                    defaultValue={clue?.title}
                                    placeholder="e.g., The Tall Tower"
                                />
                                <Select
                                    name="difficulty"
                                    label="Difficulty *"
                                    choices={difficulties}
                                    defaultValue={clue?.difficulty ?? 'easy'}
                                    error={errors.difficulty}
                                />
                            </div>
                            <TextArea
                                name="riddle"
                                label="Riddle"
                                defaultValue={clue?.riddle}
                                placeholder="What players read to find the location."
                            />
                            <TextArea
                                name="description"
                                label="Description"
                                defaultValue={clue?.description}
                                help="Shown under the location once the clue is solved, and as the riddle when no riddle is set."
                            />
                            <TextArea name="reasoning" label="Reasoning" defaultValue={clue?.reasoning} />
                            <TextInput
                                name="hints"
                                label="Hints (comma-separated)"
                                defaultValue={clue?.hints.join(', ')}
                                placeholder="e.g., Look for a red door, Check near the entrance, Ask the guard"
                                help="Enter hints separated by commas"
                            />
                            <TextArea
                                name="fun_fact"
                                label="Fun Fact"
                                rows={3}
                                defaultValue={clue?.fun_fact}
                                placeholder="e.g., This location was built in 1920 and is featured in a famous movie"
                                help="Enter a fun fact about this location. This will be shown to users after they claim the clue."
                            />
                            <Submit
                                label={clue ? 'Update Clue' : 'Create Clue'}
                                cancel={clue ? `/admin/clues/${clue.id}` : '/admin/clues'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </div>
        </AdminLayout>
    );
}
