import { Link } from '@inertiajs/react';

import {
    Badge,
    ButtonLink,
    Card,
    DeleteButton,
    Detail,
    Header,
    Muted,
    Tags,
    Timestamps,
    humanize,
} from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import { Coordinates } from '@/pages/Admin/Locations/Show';
import type { Clue, Hunt, Location } from '@/types';

export default function Show({ clue, hunt, location }: { clue: Clue; hunt: Hunt; location: Location }) {
    const text = clue.riddle || clue.description;

    return (
        <AdminLayout>
            <Header title={clue.title || 'Clue Details'}>
                <ButtonLink href={`/admin/clues/${clue.id}/edit`}>Edit</ButtonLink>
                <DeleteButton href={`/admin/clues/${clue.id}`} confirm="Are you sure you want to delete this clue?" />
                <ButtonLink href="/admin/clues" variant="secondary">
                    Back to Clues
                </ButtonLink>
            </Header>
            <div className="mb-8 grid grid-cols-1 gap-6 lg:grid-cols-2">
                <Card title="Clue Information">
                    <dl>
                        <Detail term="Hunt">
                            <Link href={`/admin/hunts/${hunt.id}`} className="text-ruby-600 hover:text-ruby-700">
                                {hunt.name}
                            </Link>
                        </Detail>
                        <Detail term="Location">
                            <Link
                                href={`/admin/locations/${location.id}`}
                                className="text-ruby-600 hover:text-ruby-700"
                            >
                                {location.name}
                            </Link>
                        </Detail>
                        <Detail term="Difficulty">
                            <Badge>{humanize(clue.difficulty)}</Badge>
                        </Detail>
                        <Detail term="Riddle">
                            {text ? <span className="whitespace-pre-wrap">{text}</span> : <Muted>No riddle</Muted>}
                        </Detail>
                        {clue.riddle && clue.description && <Detail term="Description">{clue.description}</Detail>}
                    </dl>
                </Card>
                <Card title="Location Details">
                    <dl>
                        <Detail term="City">{location.city}</Detail>
                        <Detail term="Country">{location.country}</Detail>
                        <Detail term="Coordinates">
                            <Coordinates location={location} />
                        </Detail>
                        <Detail term="Unlock Radius">
                            {location.unlock_radius ? `${location.unlock_radius} meters` : 'Not set'}
                        </Detail>
                        <Detail term="Tags">
                            <Tags tags={location.tags} />
                        </Detail>
                    </dl>
                </Card>
            </div>
            {clue.reasoning && (
                <Card title="Reasoning" className="mb-8">
                    <p className="whitespace-pre-wrap text-gray-700">{clue.reasoning}</p>
                </Card>
            )}
            {clue.hints.length > 0 && (
                <Card title="Hints" className="mb-8">
                    <ul className="list-disc space-y-1 pl-5 text-gray-700">
                        {clue.hints.map((hint) => (
                            <li key={hint}>{hint}</li>
                        ))}
                    </ul>
                </Card>
            )}
            {clue.fun_fact && (
                <Card title="Fun Fact" className="mb-8">
                    <p className="whitespace-pre-wrap text-gray-700">{clue.fun_fact}</p>
                </Card>
            )}
            <Timestamps created={clue.created_at} updated={clue.updated_at} />
        </AdminLayout>
    );
}
