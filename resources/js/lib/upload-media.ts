import { routes } from '@/routes';
import type { MediaItem } from '@/types';

/** The CSRF token Laravel puts in the `XSRF-TOKEN` cookie, which `fetch` does not send by itself. */
function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

/** Uploads an image to the media library and returns it, or throws with the validation message. */
export async function uploadMedia(
    file: File,
    extras: { alt_text?: string; caption?: string } = {},
): Promise<MediaItem> {
    const body = new FormData();
    body.append('file', file);

    if (extras.alt_text) {
        body.append('alt_text', extras.alt_text);
    }

    if (extras.caption) {
        body.append('caption', extras.caption);
    }

    const response = await fetch(routes.admin.media.store(), {
        method: 'POST',
        headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrfToken() },
        credentials: 'same-origin',
        body,
    });

    if (!response.ok) {
        const error = (await response.json().catch(() => null)) as {
            message?: string;
            errors?: Record<string, string[] | string>;
        } | null;
        const fileError = error?.errors?.file;

        throw new Error((Array.isArray(fileError) ? fileError[0] : fileError) ?? error?.message ?? 'Upload failed.');
    }

    return ((await response.json()) as { media: MediaItem }).media;
}
