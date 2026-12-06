import { Button, cn, Input, Label, Text } from '@cloudflare/kumo';
import { ImageIcon, TrashIcon, UploadSimpleIcon } from '@phosphor-icons/react';
import { useEffect, useId, useRef, useState } from 'react';
import type { ChangeEvent } from 'react';

import { commitMediaAltIfStillSelected } from '@/lib/commit-media-alt';
import { uploadMedia } from '@/lib/upload-media';
import type { MediaItem } from '@/types';

type MediaPickerProps = {
    value: MediaItem | null;
    onChange: (media: MediaItem | null) => void;
    name?: string;
    label?: string;
    helpText?: string;
    className?: string;
};

const EMPTY_VARIANTS: MediaItem['variants'] = { thumbnail: '', card: '', article: '', og: '' };

/** Picks one image for a form: upload a new one or enter a media ID, then edit its alt text in place. */
export default function MediaPicker({ value, onChange, name, label = 'Image', helpText, className }: MediaPickerProps) {
    const inputRef = useRef<HTMLInputElement>(null);
    const selectedMediaIdRef = useRef<number | null>(value?.id ?? null);
    const abortRef = useRef<AbortController | null>(null);
    /** Bumped on every manual selection, so an upload that finishes later doesn't override it. */
    const selectionGeneration = useRef(0);
    const generatedAltInputId = useId();
    const altInputId = name ? `${name}-alt-text` : generatedAltInputId;
    const [uploading, setUploading] = useState(false);
    const [savingAlt, setSavingAlt] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [manualId, setManualId] = useState('');
    const [altText, setAltText] = useState(value?.alt_text ?? '');
    const [syncedMediaId, setSyncedMediaId] = useState(value?.id ?? null);

    // Reset the alt text draft when another image is picked, but not when the same image's alt text is saved.
    if ((value?.id ?? null) !== syncedMediaId) {
        setSyncedMediaId(value?.id ?? null);
        setAltText(value?.alt_text ?? '');
    }

    useEffect(() => {
        selectedMediaIdRef.current = value?.id ?? null;

        const controller = new AbortController();
        abortRef.current = controller;

        return () => {
            controller.abort();
        };
    }, [value?.id]);

    const handleUpload = async (event: ChangeEvent<HTMLInputElement>): Promise<void> => {
        const file = event.target.files?.[0];
        event.target.value = '';

        if (!file) {
            return;
        }

        setUploading(true);
        setError(null);
        const generation = selectionGeneration.current;

        try {
            const media = await uploadMedia(file);

            if (generation !== selectionGeneration.current) {
                return;
            }

            selectedMediaIdRef.current = media.id;
            setAltText(media.alt_text ?? '');
            onChange(media);
        } catch (uploadError) {
            setError(uploadError instanceof Error ? uploadError.message : 'Upload failed.');
        } finally {
            setUploading(false);
        }
    };

    const applyManualId = (): void => {
        const id = Number(manualId);

        if (!Number.isFinite(id) || id <= 0) {
            setError('Enter a valid media ID.');

            return;
        }

        const reuseMetadata = value?.id === id;
        selectionGeneration.current += 1;

        setAltText(reuseMetadata ? (value.alt_text ?? '') : '');
        selectedMediaIdRef.current = id;
        onChange(
            reuseMetadata
                ? value
                : {
                      id,
                      url: '',
                      alt_text: null,
                      caption: null,
                      width: null,
                      height: null,
                      mime_type: 'image/*',
                      original_filename: `media-${id}`,
                      size: 0,
                      variants: EMPTY_VARIANTS,
                  },
        );
        setError(null);
    };

    const handleSaveAlt = async (): Promise<void> => {
        if (!value || savingAlt) {
            return;
        }

        const submitted = value;

        setSavingAlt(true);
        setError(null);

        try {
            const result = await commitMediaAltIfStillSelected({
                submittedMediaId: submitted.id,
                submittedAlt: altText,
                // A placeholder from "Use ID" doesn't know the caption, so leave it out and the server keeps it.
                submittedCaption: submitted.url === '' ? undefined : submitted.caption,
                getSelectedMediaId: () => selectedMediaIdRef.current,
                signal: abortRef.current?.signal,
            });

            if (result.stillSelected) {
                setAltText(result.altText ?? '');
                onChange({ ...submitted, alt_text: result.altText });
            }
        } catch (saveError) {
            if (saveError instanceof DOMException && saveError.name === 'AbortError') {
                return;
            }

            setError(saveError instanceof Error ? saveError.message : 'Failed to update alt text.');
        } finally {
            setSavingAlt(false);
        }
    };

    const previewUrl = value?.variants?.card || value?.variants?.thumbnail || value?.url || '';

    return (
        <div className={cn('grid gap-3', className)}>
            <div className="flex items-center justify-between gap-3">
                <Label>{label}</Label>
                {value ? (
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        icon={<TrashIcon />}
                        onClick={() => {
                            selectedMediaIdRef.current = null;
                            setAltText('');
                            selectionGeneration.current += 1;
                            onChange(null);
                        }}
                    >
                        Clear
                    </Button>
                ) : null}
            </div>

            {name ? <input type="hidden" name={name} value={value?.id ?? ''} /> : null}

            <div className="overflow-hidden rounded-lg border border-dashed border-kumo-line bg-kumo-elevated">
                {previewUrl ? (
                    <img
                        src={previewUrl}
                        alt={value?.alt_text ?? 'Selected media'}
                        className="aspect-video w-full object-cover"
                    />
                ) : value ? (
                    <div className="flex aspect-video w-full flex-col items-center justify-center gap-2 text-kumo-subtle">
                        <ImageIcon size={32} />
                        <Text variant="secondary">Media #{value.id} selected (preview unavailable)</Text>
                    </div>
                ) : (
                    <button
                        type="button"
                        disabled={uploading}
                        onClick={() => inputRef.current?.click()}
                        className="flex aspect-video w-full flex-col items-center justify-center gap-2 text-kumo-subtle hover:bg-kumo-tint hover:text-kumo-default"
                    >
                        <span className="flex size-10 items-center justify-center rounded-full bg-kumo-tint">
                            <ImageIcon size={20} />
                        </span>
                        <span className="grid gap-0.5 text-center">
                            <span className="text-sm font-medium">
                                {uploading ? 'Uploading…' : 'Click to upload image'}
                            </span>
                            <span className="text-xs">PNG, JPG, or WebP</span>
                        </span>
                    </button>
                )}
            </div>

            <div className="flex flex-wrap items-center gap-2">
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    icon={<UploadSimpleIcon />}
                    loading={uploading}
                    onClick={() => inputRef.current?.click()}
                >
                    Upload
                </Button>

                <div className="flex items-center gap-2">
                    <Input
                        type="text"
                        size="sm"
                        inputMode="numeric"
                        pattern="[0-9]*"
                        placeholder="Media ID"
                        aria-label="Media ID"
                        value={manualId}
                        onChange={(event) => setManualId(event.target.value.replace(/\D/g, ''))}
                        className="w-28"
                    />
                    <Button type="button" size="sm" onClick={applyManualId}>
                        Use ID
                    </Button>
                </div>
            </div>

            {value ? (
                <div className="flex flex-wrap items-end gap-2" data-media-picker-alt>
                    <div className="min-w-[12rem] flex-1">
                        <Input
                            id={altInputId}
                            label="Alt text"
                            size="sm"
                            value={altText}
                            disabled={savingAlt}
                            onChange={(event) => setAltText(event.target.value)}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') {
                                    event.preventDefault();
                                    void handleSaveAlt();
                                }
                            }}
                            placeholder="Describe this image…"
                            maxLength={255}
                        />
                    </div>
                    <Button
                        type="button"
                        size="sm"
                        loading={savingAlt}
                        onClick={() => {
                            void handleSaveAlt();
                        }}
                    >
                        Save
                    </Button>
                </div>
            ) : null}

            <input ref={inputRef} type="file" accept="image/*" className="hidden" onChange={handleUpload} />

            {helpText ? (
                <Text variant="secondary" size="xs">
                    {helpText}
                </Text>
            ) : null}
            {error ? (
                <p role="alert" aria-live="polite" className="text-sm text-kumo-danger">
                    {error}
                </p>
            ) : null}
        </div>
    );
}
