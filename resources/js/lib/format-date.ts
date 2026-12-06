/** "Dec 6, 2026" in the reader's locale, or an em dash when there is no date. */
export function formatDate(value: string | null): string {
    return value ? new Date(value).toLocaleDateString(undefined, { dateStyle: 'medium' }) : '—';
}

/** "Dec 6, 2026, 18:56" in the reader's locale, or an em dash when there is no date. */
export function formatDateTime(value: string | null): string {
    return value ? new Date(value).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' }) : '—';
}
