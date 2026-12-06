import { Button, Input, InputArea, LayerCard, Text } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import MediaPicker from '@/components/admin/media-picker';
import PageHeader from '@/components/admin/page-header';
import { routes } from '@/routes';
import type { MediaItem } from '@/types';

type SocialNetwork = 'twitter' | 'facebook' | 'linkedin' | 'instagram' | 'github';

type Props = {
    settings: {
        site_name: string;
        site_description: string;
        default_seo_title: string | null;
        default_seo_description: string | null;
        default_og_image_id: number | null;
        publisher_name: string | null;
        logo_media_id: number | null;
        social_links: Record<SocialNetwork, string | null>;
        posts_per_page: number;
    };
    logo: MediaItem | null;
    default_og_image: MediaItem | null;
};

const networks: { key: SocialNetwork; label: string }[] = [
    { key: 'twitter', label: 'X (Twitter)' },
    { key: 'facebook', label: 'Facebook' },
    { key: 'linkedin', label: 'LinkedIn' },
    { key: 'instagram', label: 'Instagram' },
    { key: 'github', label: 'GitHub' },
];

function Section({ title, description, children }: { title: string; description: string; children: ReactNode }) {
    return (
        <LayerCard>
            <LayerCard.Secondary className="grid gap-0.5">
                <Text bold>{title}</Text>
                <Text variant="secondary">{description}</Text>
            </LayerCard.Secondary>
            <LayerCard.Primary className="grid gap-4 px-5 py-4">{children}</LayerCard.Primary>
        </LayerCard>
    );
}

export default function SettingsEdit({ settings, logo: initialLogo, default_og_image }: Props) {
    const [logo, setLogo] = useState<MediaItem | null>(initialLogo);
    const [defaultOgImage, setDefaultOgImage] = useState<MediaItem | null>(default_og_image);

    return (
        <div className="mx-auto grid w-full max-w-3xl gap-6">
            <PageHeader title="Settings" description="Site-wide blog configuration and defaults." />

            <Form
                action={routes.admin.settings.update()}
                method="put"
                options={{ preserveScroll: true }}
                transform={(data) => ({
                    ...data,
                    logo_media_id: logo?.id ?? null,
                    default_og_image_id: defaultOgImage?.id ?? null,
                })}
                className="grid gap-6"
            >
                {({ processing, errors }) => (
                    <>
                        <Section title="General" description="How the blog introduces itself.">
                            <Input
                                label="Site name"
                                name="site_name"
                                required
                                defaultValue={settings.site_name}
                                error={errors.site_name}
                            />
                            <InputArea
                                label="Site description"
                                name="site_description"
                                rows={3}
                                defaultValue={settings.site_description}
                                error={errors.site_description}
                            />
                            <div className="grid items-start gap-4 md:grid-cols-2">
                                <Input
                                    label="Publisher name"
                                    name="publisher_name"
                                    defaultValue={settings.publisher_name ?? ''}
                                    description="Defaults to the site name."
                                    error={errors.publisher_name}
                                />
                                <Input
                                    label="Posts per page"
                                    name="posts_per_page"
                                    type="number"
                                    min={1}
                                    max={100}
                                    required
                                    defaultValue={String(settings.posts_per_page)}
                                    description="Between 1 and 100."
                                    error={errors.posts_per_page}
                                />
                            </div>
                        </Section>

                        <Section title="SEO defaults" description="Used by the blog index and pages without their own.">
                            <Input
                                label="Default SEO title"
                                name="default_seo_title"
                                defaultValue={settings.default_seo_title ?? ''}
                                error={errors.default_seo_title}
                            />
                            <InputArea
                                label="Default SEO description"
                                name="default_seo_description"
                                rows={3}
                                defaultValue={settings.default_seo_description ?? ''}
                                error={errors.default_seo_description}
                            />
                        </Section>

                        <Section
                            title="Branding and social image"
                            description="The logo and the fallback sharing image."
                        >
                            <div className="grid items-start gap-6 md:grid-cols-2">
                                <MediaPicker
                                    label="Logo"
                                    name="logo_media_id"
                                    helpText="Shown in structured data for search engines."
                                    value={logo}
                                    onChange={setLogo}
                                />
                                <MediaPicker
                                    label="Default OG image"
                                    name="default_og_image_id"
                                    helpText="Used when a post has no image of its own."
                                    value={defaultOgImage}
                                    onChange={setDefaultOgImage}
                                />
                            </div>
                        </Section>

                        <Section title="Social links" description="Profiles linked from the site.">
                            <div className="grid gap-4 md:grid-cols-2">
                                {networks.map((network) => (
                                    <Input
                                        key={network.key}
                                        label={network.label}
                                        name={`social_links[${network.key}]`}
                                        type="url"
                                        placeholder="https://"
                                        defaultValue={settings.social_links[network.key] ?? ''}
                                        error={errors[`social_links.${network.key}`]}
                                    />
                                ))}
                            </div>
                        </Section>

                        <div>
                            <Button type="submit" variant="primary" loading={processing}>
                                Save settings
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </div>
    );
}

SettingsEdit.layout = {
    breadcrumbs: [{ title: 'Settings', href: routes.admin.settings.edit() }],
};
