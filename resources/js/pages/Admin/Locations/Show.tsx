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
import type { Location } from '@/types';

export function Coordinates({ location }: { location: Location }) {
    return (
        <>
            {location.lat}, {location.long}
            <br />
            <small>
                <a
                    href={`https://www.google.com/maps?q=${location.lat},${location.long}`}
                    target="_blank"
                    rel="noreferrer"
                    className="text-ruby-600 hover:text-ruby-700"
                >
                    View on Google Maps
                </a>
            </small>
        </>
    );
}

export default function Show({ location }: { location: Location }) {
    return (
        <AdminLayout>
            <Header title={location.name}>
                <ButtonLink href={`/admin/locations/${location.id}/edit`}>Edit</ButtonLink>
                <DeleteButton
                    href={`/admin/locations/${location.id}`}
                    confirm="Are you sure you want to delete this location?"
                />
                <ButtonLink href="/admin/locations" variant="secondary">
                    Back to Locations
                </ButtonLink>
            </Header>
            <div className="mb-8 grid grid-cols-1 gap-6 lg:grid-cols-2">
                <Card title="Basic Information">
                    <dl>
                        <Detail term="Name">{location.name}</Detail>
                        <Detail term="City">{location.city}</Detail>
                        <Detail term="Country">{location.country}</Detail>
                        <Detail term="Coordinates">
                            <Coordinates location={location} />
                        </Detail>
                        <Detail term="Description">{location.description ?? <Muted>No description</Muted>}</Detail>
                    </dl>
                </Card>
                <Card title="Treasure Hunt Details">
                    <dl>
                        <Detail term="Difficulty">
                            <Badge>{humanize(location.difficulty)}</Badge>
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
            {location.reasoning && (
                <Card title="Reasoning" className="mb-8">
                    <p className="whitespace-pre-wrap text-gray-700">{location.reasoning}</p>
                </Card>
            )}
            <Timestamps created={location.created_at} updated={location.updated_at} />
        </AdminLayout>
    );
}
