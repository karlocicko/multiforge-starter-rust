import { router } from '@inertiajs/react';

import { routes } from '@/routes';

/**
 * Saves an image's alt text in the media library without leaving the page.
 *
 * The server answers with a redirect back, so this is an Inertia visit that keeps scroll and local state.
 * Resolves to the saved alt text (`null` when cleared), or `null` with `stillSelected: false` when another
 * image was picked while the request was in flight. Rejects with an `AbortError` when `signal` aborts.
 */
export function commitMediaAltIfStillSelected(options: {
    submittedMediaId: number;
    submittedAlt: string;
    /** Sent along because the server replaces both fields; omit when unknown. */
    submittedCaption?: string | null;
    getSelectedMediaId: () => number | null | undefined;
    signal?: AbortSignal;
}): Promise<{ stillSelected: boolean; altText: string | null }> {
    const altText = options.submittedAlt === '' ? null : options.submittedAlt;

    return new Promise((resolve, reject) => {
        const abortError = () => new DOMException('The alt text update was aborted.', 'AbortError');

        if (options.signal?.aborted) {
            reject(abortError());

            return;
        }

        let cancelToken: { cancel: () => void } | null = null;
        const onAbort = (): void => {
            cancelToken?.cancel();
            reject(abortError());
        };
        options.signal?.addEventListener('abort', onAbort, { once: true });

        router.patch(
            routes.admin.media.update(options.submittedMediaId),
            {
                alt_text: altText,
                ...(options.submittedCaption !== undefined ? { caption: options.submittedCaption } : {}),
            },
            {
                preserveScroll: true,
                preserveState: true,
                onCancelToken: (token) => {
                    cancelToken = token;
                },
                onSuccess: () =>
                    resolve({
                        stillSelected: options.getSelectedMediaId() === options.submittedMediaId,
                        altText,
                    }),
                onError: (errors) =>
                    reject(new Error(errors.alt_text ?? errors.caption ?? 'Failed to update alt text.')),
                onHttpException: () => {
                    reject(new Error('Failed to update alt text.'));
                },
                onNetworkError: () => {
                    reject(new Error('Failed to update alt text.'));
                },
                onCancel: () => reject(abortError()),
                onFinish: () => options.signal?.removeEventListener('abort', onAbort),
            },
        );
    });
}
