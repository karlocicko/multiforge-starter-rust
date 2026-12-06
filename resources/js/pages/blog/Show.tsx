import { Badge, Banner, Link, Text } from '@cloudflare/kumo';
import { EyeIcon } from '@phosphor-icons/react';

import AuthorByline from '@/components/blog/author-byline';
import TipTapRenderer from '@/components/editor/tiptap-renderer';
import { formatDate } from '@/lib/format-date';
import { routes } from '@/routes';
import type { PostDetail } from '@/types';

type Props = {
    post: PostDetail;
};

export default function BlogShow({ post }: Props) {
    const imageUrl = post.featured_image?.variants.article || post.featured_image?.url || null;

    return (
        <article className="mx-auto grid max-w-3xl gap-10">
            {post.is_preview && (
                <Banner
                    variant="alert"
                    icon={<EyeIcon weight="fill" />}
                    title="Preview"
                    description="This post may not be publicly visible yet."
                    action={
                        <Banner.Action href={routes.admin.posts.edit(post.id)} variant="secondary">
                            Back to editor
                        </Banner.Action>
                    }
                />
            )}

            <header className="grid gap-5">
                <div className="flex flex-wrap items-center gap-3 text-sm text-kumo-subtle">
                    <Link
                        href={routes.blog.index()}
                        variant="plain"
                        className="text-kumo-subtle hover:text-kumo-default"
                    >
                        Blog
                    </Link>
                    {post.category && (
                        <>
                            <span aria-hidden="true">/</span>
                            <Link
                                href={routes.blog.category(post.category.slug)}
                                variant="plain"
                                className="text-kumo-subtle hover:text-kumo-default"
                            >
                                {post.category.name}
                            </Link>
                        </>
                    )}
                </div>

                <h1 className="text-4xl font-semibold text-balance text-kumo-default sm:text-5xl">{post.title}</h1>

                <div className="flex flex-wrap items-center gap-3 text-sm text-kumo-subtle">
                    {post.published_at && <time dateTime={post.published_at}>{formatDate(post.published_at)}</time>}
                    <AuthorByline author={post.author} prefix="By " />
                    {post.category && <Badge variant="secondary">{post.category.name}</Badge>}
                </div>

                {post.excerpt && (
                    <Text variant="secondary" DANGEROUS_className="text-pretty">
                        {post.excerpt}
                    </Text>
                )}
            </header>

            {imageUrl && (
                <img
                    src={imageUrl}
                    alt={post.featured_image?.alt_text || post.title}
                    className="aspect-video w-full rounded-xl object-cover ring ring-kumo-line"
                />
            )}

            <TipTapRenderer
                content={post.content}
                className="prose max-w-none prose-neutral in-data-[mode=dark]:prose-invert"
            />
        </article>
    );
}
