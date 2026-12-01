/** `pluralize(3, 'clue')` is "3 clues", like Rails' `pluralize`. */
export function pluralize(count: number, word: string): string {
    return `${count} ${count === 1 ? word : `${word}s`}`;
}

/** Two-digit numbers for counters and ranks: 7 becomes "07". */
export function pad2(n: number): string {
    return String(n).padStart(2, '0');
}

/** "in_progress" becomes "In progress". */
export function humanize(text: string): string {
    const spaced = text.replaceAll('_', ' ');
    return spaced.charAt(0).toUpperCase() + spaced.slice(1);
}

/** Formats a timestamp in UTC so server and client renders match. */
export function formatDate(iso: string, options: Intl.DateTimeFormatOptions = { dateStyle: 'medium' }): string {
    return new Intl.DateTimeFormat('en-US', { timeZone: 'UTC', ...options }).format(new Date(iso));
}

/** Shortens text to `length` characters, ending in "...", like Rails' `truncate`. */
export function truncate(text: string, length: number): string {
    return text.length <= length ? text : `${text.slice(0, Math.max(0, length - 3))}...`;
}
