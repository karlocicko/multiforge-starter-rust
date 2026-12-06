import { Banner, Button, Empty, Input, LayerCard, Text } from '@cloudflare/kumo';
import { Form, router, usePage } from '@inertiajs/react';
import { ImageIcon, UploadSimpleIcon, WarningIcon } from '@phosphor-icons/react';
import { useRef, useState } from 'react';

import ConfirmDeleteButton from '@/components/admin/confirm-delete-button';
import ListPagination from '@/components/admin/list-pagination';
import PageHeader from '@/components/admin/page-header';
import SearchFilter from '@/components/admin/search-filter';
import { uploadMedia } from '@/lib/upload-media';
import { routes } from '@/routes';
import type { MediaItem, Paginator } from '@/types';

type Props = {
    media: Paginator<MediaItem>;
    filters: { search: string };
};

const reload = ['media', 'filters'];

function formatSize(bytes: number): string {
    return bytes >= 1024 * 1024
        ? `${(bytes / 1024 / 1024).toFixed(1)} MB`
        : `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

export default function MediaIndex({ media, filters }: Props) {
    const fileInput = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [uploadError, setUploadError] = useState<string | null>(null);
    const deleteError = usePage<{ errors: Record<string, string> }>().props.errors.media;

    const upload = async (event: React.ChangeEvent<HTMLInputElement>): Promise<void> => {
        const file = event.target.files?.[0];
        event.target.value = '';

        if (!file) {
            return;
        }

        setUploading(true);
        setUploadError(null);

        try {
            await uploadMedia(file);
            router.reload({ only: ['media'] });
        } catch (error) {
            setUploadError(error instanceof Error ? error.message : 'Upload failed.');
        } finally {
            setUploading(false);
        }
    };

    const uploadButton = (
        <Button
            variant="primary"
            icon={<UploadSimpleIcon />}
            loading={uploading}
            onClick={() => fileInput.current?.click()}
        >
            Upload image
        </Button>
    );

    return (
        <div className="grid gap-6">
            <PageHeader
                title="Media"
                description="Upload and manage images used across the blog."
                actions={uploadButton}
            />

            <input
                ref={fileInput}
                type="file"
                accept="image/jpeg,image/png,image/webp"
                className="hidden"
                onChange={upload}
            />

            {uploadError || deleteError ? (
                <Banner variant="error" icon={<WarningIcon />} description={uploadError ?? deleteError} />
            ) : null}

            <SearchFilter
                url={routes.admin.media.index()}
                value={filters.search}
                placeholder="Search filename or alt text…"
                only={reload}
            />

            {media.data.length === 0 ? (
                <Empty
                    icon={<ImageIcon size={48} className="text-kumo-inactive" />}
                    title={filters.search ? 'No matching media' : 'No media yet'}
                    description="Upload an image to use as a featured or OG image."
                    contents={uploadButton}
                />
            ) : (
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                    {media.data.map((item) => (
                        <LayerCard key={item.id} className="overflow-hidden p-0">
                            <img
                                src={item.variants.thumbnail}
                                alt={item.alt_text ?? item.original_filename}
                                loading="lazy"
                                className="aspect-video w-full bg-kumo-tint object-cover"
                            />
                            <div className="grid gap-4 p-4">
                                <div className="grid min-w-0 gap-0.5">
                                    <Text bold truncate>
                                        {item.original_filename}
                                    </Text>
                                    <Text variant="secondary" size="xs">
                                        #{item.id} · {item.width}×{item.height} · {formatSize(item.size)}
                                    </Text>
                                </div>

                                <Form
                                    action={routes.admin.media.update(item.id)}
                                    method="patch"
                                    options={{ preserveScroll: true }}
                                    className="grid gap-3"
                                >
                                    {({ processing, errors }) => (
                                        <>
                                            <Input
                                                label="Alt text"
                                                name="alt_text"
                                                size="sm"
                                                defaultValue={item.alt_text ?? ''}
                                                error={errors.alt_text}
                                            />
                                            <Input
                                                label="Caption"
                                                name="caption"
                                                size="sm"
                                                defaultValue={item.caption ?? ''}
                                                error={errors.caption}
                                            />
                                            <div className="flex gap-2">
                                                <Button type="submit" size="sm" loading={processing}>
                                                    Save
                                                </Button>
                                                <ConfirmDeleteButton
                                                    action={routes.admin.media.destroy(item.id)}
                                                    title="Delete this image?"
                                                    description="Images used by posts or site settings can't be deleted until they're unlinked."
                                                />
                                            </div>
                                        </>
                                    )}
                                </Form>
                            </div>
                        </LayerCard>
                    ))}
                </div>
            )}

            <ListPagination paginator={media} only={reload} />
        </div>
    );
}

MediaIndex.layout = {
    breadcrumbs: [{ title: 'Media', href: routes.admin.media.index() }],
};
