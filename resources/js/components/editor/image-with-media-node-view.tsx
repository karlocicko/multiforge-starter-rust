import { Button, cn, Input } from '@cloudflare/kumo';
import { NodeViewWrapper } from '@tiptap/react';
import { useLayoutEffect, useRef, useState } from 'react';
import type { ReactNodeViewProps } from '@tiptap/react';

import { commitMediaAltIfStillSelected } from '@/lib/commit-media-alt';

/** An image in the editor with an alt text field that also saves to the media library. */
export default function ImageWithMediaNodeView({ node, updateAttributes, selected }: ReactNodeViewProps) {
    const mediaId = typeof node.attrs.mediaId === 'number' ? node.attrs.mediaId : null;
    const attrAlt = typeof node.attrs.alt === 'string' ? node.attrs.alt : '';
    const mediaIdRef = useRef<number | null>(mediaId);
    const abortRef = useRef<AbortController | null>(null);
    const [alt, setAlt] = useState(attrAlt);
    const [syncedMediaId, setSyncedMediaId] = useState(mediaId);
    const [syncedAttrAlt, setSyncedAttrAlt] = useState(attrAlt);
    const [saving, setSaving] = useState(false);

    if (mediaId !== syncedMediaId || attrAlt !== syncedAttrAlt) {
        setSyncedMediaId(mediaId);
        setSyncedAttrAlt(attrAlt);
        setAlt(attrAlt);
    }

    useLayoutEffect(() => {
        mediaIdRef.current = mediaId;
    }, [mediaId]);

    useLayoutEffect(() => {
        const controller = new AbortController();
        abortRef.current = controller;

        return () => {
            controller.abort();
        };
    }, [mediaId]);

    const src = typeof node.attrs.src === 'string' ? node.attrs.src : '';

    const handleSave = async (): Promise<void> => {
        if (saving) {
            return;
        }

        const nextAlt = alt;
        const submittedMediaId = mediaId;

        if (submittedMediaId === null) {
            updateAttributes({ alt: nextAlt });

            return;
        }

        setSaving(true);

        try {
            const result = await commitMediaAltIfStillSelected({
                submittedMediaId,
                submittedAlt: nextAlt,
                getSelectedMediaId: () => mediaIdRef.current,
                signal: abortRef.current?.signal,
            });

            if (result.stillSelected) {
                updateAttributes({ alt: result.altText ?? '' });
                setAlt(result.altText ?? '');
            }
        } catch (error) {
            if (error instanceof DOMException && error.name === 'AbortError') {
                return;
            }

            window.alert(error instanceof Error ? error.message : 'Failed to update alt text.');
        } finally {
            setSaving(false);
        }
    };

    return (
        <NodeViewWrapper
            as="figure"
            data-image-with-media
            className={cn(
                'my-4 overflow-hidden rounded-md border border-kumo-line bg-kumo-elevated',
                selected && 'ring-2 ring-kumo-focus',
            )}
        >
            {src ? (
                <img src={src} alt={alt} className="my-0 max-h-[28rem] w-full object-contain" draggable={false} />
            ) : null}

            <div
                className="not-prose flex flex-wrap items-end gap-2 border-t border-kumo-line bg-kumo-tint px-3 py-2"
                contentEditable={false}
                data-image-alt-panel
            >
                <div className="min-w-[12rem] flex-1">
                    <Input
                        label="Alt text"
                        size="sm"
                        value={alt}
                        disabled={saving}
                        onChange={(event) => setAlt(event.target.value)}
                        onKeyDown={(event) => {
                            if (event.key === 'Enter') {
                                event.preventDefault();
                                void handleSave();
                            }
                        }}
                        placeholder="Describe this image…"
                        maxLength={255}
                    />
                </div>
                <Button
                    type="button"
                    size="sm"
                    loading={saving}
                    onClick={() => {
                        void handleSave();
                    }}
                >
                    Save
                </Button>
            </div>
        </NodeViewWrapper>
    );
}
