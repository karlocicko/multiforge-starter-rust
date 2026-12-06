import { Badge, Link, Text } from '@cloudflare/kumo';

import AuthorByline from '@/components/blog/author-byline';
import { formatDate } from '@/lib/format-date';
import { routes } from '@/routes';
import type { PostCard as PostCardType } from '@/types';

/** One post in a blog listing: image, meta line, title, excerpt, and a read-more link. */
export default function PostCard({ post }: { post: PostCardType }) {
    const imageUrl = post.featured_image?.variants.card || post.featured_image?.url || null;

    return (
        <article className="group grid gap-5 border-b border-kumo-line py-8 first:pt-0 last:border-b-0 sm:grid-cols-[240px_1fr] sm:gap-10">
            {imageUrl ? (
                <Link
                    href={routes.blog.show(post.slug)}
                    variant="plain"
                    className="block overflow-hidden rounded-xl bg-kumo-tint ring ring-kumo-line"
                >
                    <img
                        src={imageUrl}
                        alt={post.featured_image?.alt_text || post.title}
                        className="aspect-4/3 h-full w-full object-cover transition-transform duration-500 group-hover:scale-[1.03]"
                    />
                </Link>
            ) : (
                <div className="hidden aspect-4/3 rounded-xl bg-kumo-tint ring ring-kumo-line sm:block" />
            )}

            <div className="flex min-w-0 flex-col justify-center gap-3">
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-kumo-subtle">
                    {post.published_at && <time dateTime={post.published_at}>{formatDate(post.published_at)}</time>}
                    <AuthorByline author={post.author} />
                    {post.category && (
                        <Link href={routes.blog.category(post.category.slug)} variant="plain">
                            <Badge variant="secondary">{post.category.name}</Badge>
                        </Link>
                    )}
                </div>

                <div className="grid gap-1.5">
                    <h2 className="text-xl font-semibold text-balance text-kumo-default">
                        <Link
                            href={routes.blog.show(post.slug)}
                            variant="plain"
                            className="text-kumo-default hover:text-kumo-subtle"
                        >
                            {post.title}
                        </Link>
                    </h2>

                    {post.excerpt && (
                        <Text variant="secondary" DANGEROUS_className="max-w-2xl text-pretty">
                            {post.excerpt}
                        </Text>
                    )}
                </div>

                <div>
                    <Link href={routes.blog.show(post.slug)}>Read more</Link>
                </div>
            </div>
        </article>
    );
}
