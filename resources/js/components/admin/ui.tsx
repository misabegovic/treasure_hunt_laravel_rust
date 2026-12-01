import { Link, router } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { humanize } from '@/lib/format';
import type { Choice } from '@/types';

export const inputClass =
    'w-full rounded-lg border border-gray-300 px-3 py-2 text-gray-900 focus:border-ruby-500 focus:ring-2 focus:ring-ruby-500 focus:outline-none';

export function Header({ title, children }: { title: string; children?: ReactNode }) {
    return (
        <div className="mb-8 flex flex-wrap items-center justify-between gap-3 rounded-lg bg-white p-6 shadow-md">
            <h1 className="text-2xl font-semibold text-gray-900">{title}</h1>
            <div className="flex flex-wrap items-center gap-3">{children}</div>
        </div>
    );
}

export function Card({ title, children, className = '' }: { title?: string; children: ReactNode; className?: string }) {
    return (
        <div className={`rounded-lg bg-white p-6 shadow-md ${className}`}>
            {title && <h2 className="mb-4 text-lg font-semibold text-gray-900">{title}</h2>}
            {children}
        </div>
    );
}

export function ButtonLink({
    href,
    children,
    variant = 'primary',
}: {
    href: string;
    children: ReactNode;
    variant?: 'primary' | 'secondary';
}) {
    return (
        <Link
            href={href}
            className={`inline-block rounded-lg px-4 py-2 text-sm font-semibold transition-colors ${variant === 'primary' ? 'bg-ruby-600 text-white hover:bg-ruby-700' : 'bg-gray-100 text-gray-700 hover:bg-gray-200'}`}
        >
            {children}
        </Link>
    );
}

export function DeleteButton({
    href,
    confirm = 'Are you sure?',
    label = 'Delete',
    small = false,
}: {
    href: string;
    confirm?: string;
    label?: string;
    small?: boolean;
}) {
    return (
        <button
            type="button"
            onClick={() => window.confirm(confirm) && router.delete(href)}
            className={`cursor-pointer font-semibold text-white transition-colors hover:bg-red-700 ${small ? 'rounded bg-red-600 px-3 py-1 text-xs' : 'rounded-lg bg-red-600 px-4 py-2 text-sm'}`}
        >
            {label}
        </button>
    );
}

const TONES = {
    gray: 'bg-gray-100 text-gray-600',
    green: 'bg-green-50 text-green-700',
    yellow: 'bg-yellow-50 text-yellow-700',
    red: 'bg-red-50 text-red-700',
    ruby: 'bg-ruby-50 text-ruby-700',
};

export function Badge({ children, tone = 'gray' }: { children: ReactNode; tone?: keyof typeof TONES }) {
    return <span className={`rounded px-2 py-1 text-xs font-semibold ${TONES[tone]}`}>{children}</span>;
}

export const STATUS_TONES = { draft: 'yellow', approved: 'green', archived: 'red' } as const;

export function Detail({ term, children }: { term: string; children: ReactNode }) {
    return (
        <div className="border-b border-gray-100 py-3 last:border-0">
            <dt className="mb-1 text-sm font-semibold text-gray-500">{term}</dt>
            <dd className="text-gray-900">{children}</dd>
        </div>
    );
}

export function Muted({ children }: { children: ReactNode }) {
    return <span className="text-gray-400 italic">{children}</span>;
}

export function Tags({ tags }: { tags: string[] }) {
    if (tags.length === 0) return <Muted>No tags</Muted>;
    return (
        <div className="flex flex-wrap gap-2">
            {tags.map((tag) => (
                <span key={tag} className="rounded bg-ruby-50 px-2 py-1 text-xs font-medium text-ruby-700">
                    {tag}
                </span>
            ))}
        </div>
    );
}

export function Field({
    name,
    label,
    error,
    help,
    children,
}: {
    name: string;
    label: string;
    error?: string;
    help?: string;
    children: ReactNode;
}) {
    return (
        <div>
            <label htmlFor={name} className="mb-1 block text-sm font-semibold text-gray-700">
                {label}
            </label>
            {children}
            {help && <p className="mt-1 text-xs text-gray-500">{help}</p>}
            {error && <p className="mt-1 text-xs text-red-600">{error}</p>}
        </div>
    );
}

export function TextInput({
    name,
    label,
    defaultValue,
    error,
    help,
    type = 'text',
    step,
    placeholder,
    required = false,
}: {
    name: string;
    label: string;
    defaultValue?: string | number | null;
    error?: string;
    help?: string;
    type?: string;
    step?: string;
    placeholder?: string;
    required?: boolean;
}) {
    return (
        <Field name={name} label={label} error={error} help={help}>
            <input
                id={name}
                name={name}
                type={type}
                step={step}
                required={required}
                placeholder={placeholder}
                defaultValue={defaultValue ?? ''}
                className={inputClass}
            />
        </Field>
    );
}

export function TextArea({
    name,
    label,
    defaultValue,
    error,
    help,
    rows = 4,
    placeholder,
}: {
    name: string;
    label: string;
    defaultValue?: string | null;
    error?: string;
    help?: string;
    rows?: number;
    placeholder?: string;
}) {
    return (
        <Field name={name} label={label} error={error} help={help}>
            <textarea
                id={name}
                name={name}
                rows={rows}
                placeholder={placeholder}
                defaultValue={defaultValue ?? ''}
                className={inputClass}
            />
        </Field>
    );
}

export function Select({
    name,
    label,
    choices,
    defaultValue,
    error,
    prompt,
}: {
    name: string;
    label: string;
    choices: Choice[];
    defaultValue?: string | number | null;
    error?: string;
    prompt?: string;
}) {
    return (
        <Field name={name} label={label} error={error}>
            <select
                id={name}
                name={name}
                defaultValue={defaultValue === null || defaultValue === undefined ? '' : String(defaultValue)}
                className={`${inputClass} bg-white`}
            >
                {prompt && <option value="">{prompt}</option>}
                {choices.map((choice) => (
                    <option key={choice.value} value={choice.value}>
                        {choice.label}
                    </option>
                ))}
            </select>
        </Field>
    );
}

export function Submit({ label, cancel, processing }: { label: string; cancel: string; processing: boolean }) {
    return (
        <div className="flex items-center gap-3 pt-2">
            <button
                type="submit"
                disabled={processing}
                className="cursor-pointer rounded-lg bg-ruby-600 px-6 py-2 text-sm font-semibold text-white transition-colors hover:bg-ruby-700 disabled:opacity-60"
            >
                {label}
            </button>
            <Link
                href={cancel}
                className="rounded-lg bg-gray-100 px-6 py-2 text-sm font-semibold text-gray-700 transition-colors hover:bg-gray-200"
            >
                Cancel
            </Link>
        </div>
    );
}

export function ErrorSummary({ errors }: { errors: Record<string, string> }) {
    const messages = Object.values(errors);
    if (messages.length === 0) return null;

    return (
        <div className="mb-6 rounded-lg border border-red-200 bg-red-50 p-4">
            <p className="mb-2 font-semibold text-red-800">Please fix the following errors:</p>
            <ul className="list-disc space-y-1 pl-5 text-sm text-red-700">
                {messages.map((message) => (
                    <li key={message}>{message}</li>
                ))}
            </ul>
        </div>
    );
}

export function Table({ headers, children, empty }: { headers: string[]; children: ReactNode; empty?: ReactNode }) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full">
                <thead>
                    <tr className="border-b-2 border-gray-200 text-left text-sm font-semibold text-gray-500">
                        {headers.map((header, index) => (
                            <th
                                key={header || index}
                                className={`px-4 py-3 ${index === headers.length - 1 && header === 'Actions' ? 'text-right' : ''}`}
                            >
                                {header}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>{children}</tbody>
            </table>
            {empty}
        </div>
    );
}

export function Timestamps({ created, updated }: { created: string; updated: string }) {
    const format = (iso: string) =>
        new Intl.DateTimeFormat('en-US', { timeZone: 'UTC', dateStyle: 'long', timeStyle: 'short' }).format(
            new Date(iso),
        );
    return (
        <div className="text-sm text-gray-500">
            <p>Created: {format(created)}</p>
            <p>Last updated: {format(updated)}</p>
        </div>
    );
}

export { humanize };
