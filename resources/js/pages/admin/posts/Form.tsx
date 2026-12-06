import { Button, Input, InputArea, LayerCard, LinkButton, Select, Switch, Tabs, Text } from '@cloudflare/kumo';
import { setLayoutProps, useForm, usePage } from '@inertiajs/react';
import { EyeIcon } from '@phosphor-icons/react';
import type { Content } from '@tiptap/react';
import { useRef, useState, type ReactNode } from 'react';

import MediaPicker from '@/components/admin/media-picker';
import PageHeader from '@/components/admin/page-header';
import StatusBadge from '@/components/admin/status-badge';
import RichTextEditor from '@/components/editor/rich-text-editor';
import { routes } from '@/routes';
import type { AuthorSummary, CategorySummary, MediaItem, PostStatus, StatusOption } from '@/types';

type EditablePost = {
    id: number;
    title: string;
    slug: string;
    excerpt: string | null;
    content: Content;
    category_id: number | null;
    user_id: number;
    featured_image_id: number | null;
    og_image_id: number | null;
    status: PostStatus;
    published_at: string | null;
    seo_title: string | null;
    seo_description: string | null;
    canonical_url: string | null;
    og_title: string | null;
    og_description: string | null;
    noindex: boolean;
    featured_image: MediaItem | null;
    og_image: MediaItem | null;
    slug_locked: boolean;
    public_url: string | null;
};

type Props = {
    post: EditablePost | null;
    categories: CategorySummary[];
    authors: AuthorSummary[];
    statuses: StatusOption[];
};

const none = 'none';
const emptyContent: Content = { type: 'doc', content: [{ type: 'paragraph' }] };

/** An ISO timestamp as the value of a `datetime-local` input, in the editor's time zone. */
function toLocalInput(value: string | null): string {
    if (!value) {
        return '';
    }

    const date = new Date(value);
    const offset = date.getTimezoneOffset() * 60_000;

    return new Date(date.getTime() - offset).toISOString().slice(0, 16);
}

/** A `datetime-local` value as an RFC 3339 timestamp, which the server expects. */
function toTimestamp(value: string): string | null {
    return value ? new Date(value).toISOString() : null;
}

/** The saved publish time and how the date input shows it, to tell whether the editor changed it. */
type SavedPublishedAt = { input: string; timestamp: string | null };

function savedPublishedAt(post: EditablePost | null): SavedPublishedAt {
    return { input: toLocalInput(post?.published_at ?? null), timestamp: post?.published_at ?? null };
}

function blankToNull(value: string): string | null {
    return value.trim() === '' ? null : value;
}

function Section({ title, description, children }: { title: string; description?: string; children: ReactNode }) {
    return (
        <LayerCard>
            <LayerCard.Secondary className="grid gap-0.5">
                <Text bold>{title}</Text>
                {description ? <Text variant="secondary">{description}</Text> : null}
            </LayerCard.Secondary>
            <LayerCard.Primary className="grid gap-4 px-5 py-4">{children}</LayerCard.Primary>
        </LayerCard>
    );
}

function lengthHint(value: string, recommended: number): string {
    return `${value.length} / ${recommended} characters recommended`;
}

export default function PostForm({ post, categories, authors, statuses }: Props) {
    const editing = post !== null;
    const viewer = usePage<{ auth: { user: { id: number } | null } }>().props.auth.user;
    const [tab, setTab] = useState('seo');
    const [featuredImage, setFeaturedImage] = useState<MediaItem | null>(post?.featured_image ?? null);
    const [ogImage, setOgImage] = useState<MediaItem | null>(post?.og_image ?? null);

    setLayoutProps({
        breadcrumbs: [
            { title: 'Posts', href: routes.admin.posts.index() },
            {
                title: editing ? 'Edit' : 'Create',
                href: editing ? routes.admin.posts.edit(post.id) : routes.admin.posts.create(),
            },
        ],
    });

    const form = useForm({
        title: post?.title ?? '',
        slug: post?.slug ?? '',
        excerpt: post?.excerpt ?? '',
        content: (post?.content ?? emptyContent) as Content,
        category_id: post?.category_id ?? null,
        author_id: post?.user_id ?? viewer?.id ?? null,
        featured_image_id: post?.featured_image_id ?? null,
        og_image_id: post?.og_image_id ?? null,
        status: post?.status ?? ('draft' as PostStatus),
        published_at: toLocalInput(post?.published_at ?? null),
        seo_title: post?.seo_title ?? '',
        seo_description: post?.seo_description ?? '',
        canonical_url: post?.canonical_url ?? '',
        og_title: post?.og_title ?? '',
        og_description: post?.og_description ?? '',
        noindex: post?.noindex ?? false,
    });
    const { data, setData, errors, processing } = form;
    const saved = useRef(savedPublishedAt(post));

    /** Saves with the given status, sending the TipTap document as JSON and blanks as null. */
    const save = (status: PostStatus) => {
        const submitted = { status: data.status, slug: data.slug, published_at: data.published_at };

        form.transform((values) => ({
            ...values,
            status,
            slug: blankToNull(values.slug),
            excerpt: blankToNull(values.excerpt),
            // The minute-precision input would drop the seconds, so an untouched date sends the stored value.
            published_at:
                values.published_at === saved.current.input
                    ? saved.current.timestamp
                    : toTimestamp(values.published_at),
            seo_title: blankToNull(values.seo_title),
            seo_description: blankToNull(values.seo_description),
            canonical_url: blankToNull(values.canonical_url),
            og_title: blankToNull(values.og_title),
            og_description: blankToNull(values.og_description),
        }));

        const options = {
            preserveScroll: true,
            // Take the status and publish time the server stored, such as "scheduled" for a future date.
            onSuccess: (page: { props: unknown }) => {
                const fresh = (page.props as Partial<Props>).post;

                if (fresh) {
                    saved.current = savedPublishedAt(fresh);
                    // Fields edited while the save was pending keep the newer edit.
                    setData((current) => ({
                        ...current,
                        status: current.status === submitted.status ? fresh.status : current.status,
                        published_at:
                            current.published_at === submitted.published_at
                                ? saved.current.input
                                : current.published_at,
                        slug: current.slug === submitted.slug ? fresh.slug : current.slug,
                    }));
                }
            },
        };

        if (editing) {
            form.put(routes.admin.posts.update(post.id), options);
        } else {
            form.post(routes.admin.posts.store(), options);
        }
    };

    const isLive = data.status === 'published' || data.status === 'scheduled';

    return (
        <div className="grid gap-6">
            <PageHeader
                title={editing ? 'Edit post' : 'Create post'}
                description={editing ? `/blog/${post.slug}` : 'Write a new blog post.'}
                actions={
                    <div className="flex flex-wrap items-center gap-2">
                        {editing ? (
                            <LinkButton
                                href={routes.admin.posts.preview(post.id)}
                                icon={<EyeIcon />}
                                target="_blank"
                                external
                            >
                                Preview
                            </LinkButton>
                        ) : null}
                        <Button loading={processing} onClick={() => save(isLive ? data.status : 'draft')}>
                            {isLive ? 'Save' : 'Save draft'}
                        </Button>
                        <Button variant="primary" loading={processing} onClick={() => save('published')}>
                            {isLive ? 'Update' : 'Publish'}
                        </Button>
                    </div>
                }
            />

            <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_20rem]">
                <div className="grid content-start gap-6">
                    <Section title="Post" description="The article readers see.">
                        <RichTextEditor value={data.content} onChange={(content) => setData('content', content)} />
                        {errors.content ? <Text variant="error">{errors.content}</Text> : null}
                    </Section>

                    <div className="grid gap-4">
                        <Tabs
                            variant="underline"
                            value={tab}
                            onValueChange={setTab}
                            tabs={[
                                { value: 'seo', label: 'SEO' },
                                { value: 'social', label: 'Social' },
                            ]}
                        />

                        {tab === 'seo' ? (
                            <Section
                                title="Search engine optimization"
                                description="How the post shows up in search results."
                            >
                                <Input
                                    label="SEO title"
                                    value={data.seo_title}
                                    onChange={(event) => setData('seo_title', event.target.value)}
                                    placeholder={data.title}
                                    description={lengthHint(data.seo_title, 60)}
                                    error={errors.seo_title}
                                />
                                <InputArea
                                    label="SEO description"
                                    rows={3}
                                    value={data.seo_description}
                                    onChange={(event) => setData('seo_description', event.target.value)}
                                    description={lengthHint(data.seo_description, 160)}
                                    error={errors.seo_description}
                                />
                                <Input
                                    label="Canonical URL"
                                    type="url"
                                    value={data.canonical_url}
                                    onChange={(event) => setData('canonical_url', event.target.value)}
                                    placeholder="https://"
                                    description="Leave empty to use the post's own URL."
                                    error={errors.canonical_url}
                                />
                                <Switch
                                    label="Hide from search engines"
                                    checked={data.noindex}
                                    onCheckedChange={(checked) => setData('noindex', checked)}
                                />
                            </Section>
                        ) : (
                            <Section title="Social sharing" description="How the post looks when shared.">
                                <Input
                                    label="OG title"
                                    value={data.og_title}
                                    onChange={(event) => setData('og_title', event.target.value)}
                                    placeholder={data.seo_title || data.title}
                                    error={errors.og_title}
                                />
                                <InputArea
                                    label="OG description"
                                    rows={3}
                                    value={data.og_description}
                                    onChange={(event) => setData('og_description', event.target.value)}
                                    error={errors.og_description}
                                />
                                <MediaPicker
                                    label="OG image"
                                    name="og_image_id"
                                    helpText="Shown at 1200×630. Falls back to the featured image."
                                    value={ogImage}
                                    onChange={(media) => {
                                        setOgImage(media);
                                        setData('og_image_id', media?.id ?? null);
                                    }}
                                />
                            </Section>
                        )}
                    </div>
                </div>

                <div className="grid content-start gap-6">
                    <Section title="Details">
                        <Input
                            label="Title"
                            required
                            value={data.title}
                            onChange={(event) => setData('title', event.target.value)}
                            error={errors.title}
                        />
                        <Input
                            label="Slug"
                            value={data.slug}
                            onChange={(event) => setData('slug', event.target.value)}
                            placeholder="generated from the title"
                            description={
                                post?.slug_locked
                                    ? 'Changing a live slug redirects the old URL.'
                                    : 'Used in /blog/{slug}.'
                            }
                            error={errors.slug}
                        />
                        <InputArea
                            label="Excerpt"
                            rows={3}
                            value={data.excerpt}
                            onChange={(event) => setData('excerpt', event.target.value)}
                            error={errors.excerpt}
                        />
                        <Select
                            label="Author"
                            value={data.author_id ? String(data.author_id) : none}
                            onValueChange={(value) => setData('author_id', value === none ? null : Number(value))}
                            items={Object.fromEntries(authors.map((author) => [String(author.id), author.name]))}
                            error={errors.author_id}
                        />
                        <Select
                            label="Category"
                            value={data.category_id ? String(data.category_id) : none}
                            onValueChange={(value) => setData('category_id', value === none ? null : Number(value))}
                            items={{
                                [none]: 'No category',
                                ...Object.fromEntries(
                                    categories.map((category) => [String(category.id), category.name]),
                                ),
                            }}
                            error={errors.category_id}
                        />
                    </Section>

                    <Section title="Featured image">
                        <MediaPicker
                            label="Featured image"
                            name="featured_image_id"
                            value={featuredImage}
                            onChange={(media) => {
                                setFeaturedImage(media);
                                setData('featured_image_id', media?.id ?? null);
                            }}
                        />
                    </Section>

                    <Section title="Publishing">
                        <div className="flex items-center justify-between gap-2">
                            <Text variant="secondary">Current status</Text>
                            <StatusBadge status={post?.status ?? 'draft'} />
                        </div>
                        <Select
                            label="Status"
                            value={data.status}
                            onValueChange={(value) => setData('status', value as PostStatus)}
                            items={Object.fromEntries(statuses.map((status) => [status.value, status.label]))}
                            error={errors.status}
                        />
                        <Input
                            label="Publish date"
                            type="datetime-local"
                            value={data.published_at}
                            onChange={(event) => setData('published_at', event.target.value)}
                            description="A future date schedules the post. Empty publishes it now."
                            error={errors.published_at}
                        />
                        <Button
                            variant="primary"
                            loading={processing}
                            onClick={() => save(data.status)}
                            className="justify-center"
                        >
                            Save changes
                        </Button>
                        {post?.public_url ? (
                            <LinkButton href={post.public_url} target="_blank" external>
                                View live post
                            </LinkButton>
                        ) : null}
                    </Section>
                </div>
            </div>
        </div>
    );
}
