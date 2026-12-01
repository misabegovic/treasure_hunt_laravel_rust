import { Link, router } from '@inertiajs/react';

import {
    Badge,
    ButtonLink,
    Card,
    DeleteButton,
    Detail,
    Header,
    Muted,
    STATUS_TONES,
    Tags,
    Timestamps,
    humanize,
} from '@/components/admin/ui';
import AdminLayout from '@/layouts/admin-layout';
import { truncate } from '@/lib/format';
import type { Difficulty, Hunt } from '@/types';

interface Props {
    hunt: Hunt;
    clues: { id: number; difficulty: Difficulty; text: string | null; location: { id: number; name: string } }[];
}

export default function Show({ hunt, clues }: Props) {
    const claimed = hunt.treasure_claimed_at !== null;

    return (
        <AdminLayout>
            <Header title={hunt.name}>
                <ButtonLink href={`/admin/hunts/${hunt.id}/edit`}>Edit</ButtonLink>
                <DeleteButton href={`/admin/hunts/${hunt.id}`} confirm="Are you sure you want to delete this hunt?" />
                <ButtonLink href="/admin/hunts" variant="secondary">
                    Back to Hunts
                </ButtonLink>
            </Header>

            <div className="mb-8 grid grid-cols-1 gap-6 lg:grid-cols-2">
                <Card title="Basic Information">
                    <dl>
                        <Detail term="Name">{hunt.name}</Detail>
                        <Detail term="Status">
                            <Badge tone={STATUS_TONES[hunt.status]}>{humanize(hunt.status)}</Badge>
                        </Detail>
                        <Detail term="Hunt Type">
                            <Badge>{humanize(hunt.hunt_type)}</Badge>
                        </Detail>
                        <Detail term="Language">{hunt.language.toUpperCase()}</Detail>
                        <Detail term="Description">
                            {hunt.description ? (
                                <span className="whitespace-pre-wrap">{hunt.description}</span>
                            ) : (
                                <Muted>No description</Muted>
                            )}
                        </Detail>
                        <Detail term="Completion Message">
                            {hunt.completion_message ? (
                                <span className="whitespace-pre-wrap">{hunt.completion_message}</span>
                            ) : (
                                <Muted>No custom message (default will be shown)</Muted>
                            )}
                        </Detail>
                    </dl>
                </Card>
                <Card title="Hunt Details">
                    <dl>
                        <Detail term="Difficulty">
                            <Badge>{humanize(hunt.difficulty)}</Badge>
                        </Detail>
                        <Detail term="Estimated Duration">
                            {hunt.estimated_duration_min ? `${hunt.estimated_duration_min} minutes` : 'Not set'}
                        </Detail>
                        <Detail term="Locations">
                            {clues.length > 0 ? (
                                <>
                                    <div className="mb-2 flex flex-wrap gap-2">
                                        {clues.map((clue) => (
                                            <Link
                                                key={clue.id}
                                                href={`/admin/locations/${clue.location.id}`}
                                                className="text-sm text-ruby-600 hover:text-ruby-700"
                                            >
                                                {clue.location.name}
                                            </Link>
                                        ))}
                                    </div>
                                    <p className="text-xs text-gray-500">
                                        Locations are linked through clues.{' '}
                                        <Link href={`/admin/clues?hunt_id=${hunt.id}`} className="text-ruby-600">
                                            Manage clues →
                                        </Link>
                                    </p>
                                </>
                            ) : (
                                <>
                                    <Muted>No locations</Muted>
                                    <p className="mt-1 text-xs">
                                        <Link href={`/admin/clues/create?hunt_id=${hunt.id}`} className="text-ruby-600">
                                            Add clues to link locations →
                                        </Link>
                                    </p>
                                </>
                            )}
                        </Detail>
                        <Detail term="Tags">
                            <Tags tags={hunt.tags} />
                        </Detail>
                    </dl>
                </Card>
            </div>

            {clues.length > 0 && (
                <Card className="mb-8">
                    <div className="mb-4 flex items-center justify-between">
                        <h2 className="text-lg font-semibold text-gray-900">Clues ({clues.length})</h2>
                        <Link
                            href={`/admin/clues?hunt_id=${hunt.id}`}
                            className="text-sm text-ruby-600 hover:text-ruby-700"
                        >
                            Manage Clues →
                        </Link>
                    </div>
                    <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                        {clues.map((clue) => (
                            <div key={clue.id} className="rounded-lg border border-gray-200 p-4">
                                <div className="mb-2 flex items-start justify-between gap-2">
                                    <Link
                                        href={`/admin/locations/${clue.location.id}`}
                                        className="font-semibold text-ruby-600 hover:text-ruby-700"
                                    >
                                        {clue.location.name}
                                    </Link>
                                    <Badge>{humanize(clue.difficulty)}</Badge>
                                </div>
                                {clue.text && <p className="mb-2 text-sm text-gray-600">{truncate(clue.text, 100)}</p>}
                                <Link
                                    href={`/admin/clues/${clue.id}`}
                                    className="text-sm text-ruby-600 hover:text-ruby-700"
                                >
                                    View Clue →
                                </Link>
                            </div>
                        ))}
                    </div>
                </Card>
            )}

            {hunt.treasure_location && (
                <Card title="Endgame / Treasure" className="mb-8">
                    <dl>
                        <Detail term="Location">
                            <span className="whitespace-pre-wrap">{hunt.treasure_location}</span>
                        </Detail>
                        {hunt.treasure_access_code && (
                            <Detail term="Access Code">
                                <code className="font-mono">{hunt.treasure_access_code}</code>
                            </Detail>
                        )}
                        {hunt.treasure_hint && <Detail term="Hint">{hunt.treasure_hint}</Detail>}
                        {hunt.treasure_image_path && (
                            <Detail term="Photo">
                                <img
                                    src={`/hunts/${hunt.id}/treasure-image`}
                                    alt="Treasure photo"
                                    className="max-h-48 rounded-lg border border-gray-200"
                                />
                            </Detail>
                        )}
                        <Detail term="Status">
                            <div className="flex flex-wrap items-center gap-3">
                                {claimed ? (
                                    <>
                                        <Badge tone="yellow">
                                            Claimed by {hunt.treasure_claimed_by} at{' '}
                                            {new Date(hunt.treasure_claimed_at!).toUTCString()}
                                        </Badge>
                                        <button
                                            type="button"
                                            onClick={() => router.delete(`/admin/hunts/${hunt.id}/treasure-claim`)}
                                            className="cursor-pointer text-sm text-gray-600 underline hover:text-gray-900"
                                        >
                                            Mark as available
                                        </button>
                                    </>
                                ) : (
                                    <>
                                        <Badge tone="green">Available</Badge>
                                        <button
                                            type="button"
                                            onClick={() => router.post(`/admin/hunts/${hunt.id}/treasure-claim`)}
                                            className="cursor-pointer rounded bg-ruby-600 px-3 py-1 text-sm font-semibold text-white transition-colors hover:bg-ruby-700"
                                        >
                                            Mark as Claimed
                                        </button>
                                    </>
                                )}
                            </div>
                        </Detail>
                    </dl>
                </Card>
            )}

            <Timestamps created={hunt.created_at} updated={hunt.updated_at} />
        </AdminLayout>
    );
}
