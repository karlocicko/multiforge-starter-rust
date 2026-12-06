import { Empty, Link, Text } from '@cloudflare/kumo';
import { FileTextIcon } from '@phosphor-icons/react';

import ListPagination from '@/components/admin/list-pagination';
import PostCard from '@/components/blog/post-card';
import { routes } from '@/routes';
import type { Paginator, PostCard as PostCardType } from '@/types';

type Props = {
    author: {
        id: number;
        name: string;
        slug: string | null;
        bio: string | null;
        website_url: string | null;
        linkedin_url: string | null;
        x_url: string | null;
    };
    posts: Paginator<PostCardType>;
};

export default function BlogAuthor({ author, posts }: Props) {
    const links = [
        { href: author.website_url, label: 'Website' },
        { href: author.linkedin_url, label: 'LinkedIn' },
        { href: author.x_url, label: 'X' },
    ].filter((link): link is { href: string; label: string } => Boolean(link.href));

    return (
        <div className="grid gap-10">
            <header className="grid max-w-2xl gap-4">
                <div className="grid gap-1.5">
                    <Text variant="secondary">
                        <Link
                            href={routes.blog.index()}
                            variant="plain"
                            className="text-kumo-subtle hover:text-kumo-default"
                        >
                            Blog
                        </Link>
                        <span aria-hidden="true"> / </span>
                        Author
                    </Text>
                    <h1 className="text-4xl font-semibold text-kumo-default md:text-5xl">{author.name}</h1>
                    {author.bio && (
                        <Text variant="secondary" DANGEROUS_className="text-pretty">
                            {author.bio}
                        </Text>
                    )}
                </div>

                {links.length > 0 && (
                    <div className="flex flex-wrap gap-4 text-sm">
                        {links.map((link) => (
                            <Link key={link.label} href={link.href} target="_blank" rel="noopener noreferrer">
                                {link.label}
                                <Link.ExternalIcon />
                            </Link>
                        ))}
                    </div>
                )}
            </header>

            {posts.data.length === 0 ? (
                <Empty
                    icon={<FileTextIcon size={48} className="text-kumo-inactive" />}
                    title="No posts yet"
                    description="Published posts by this author will appear here."
                />
            ) : (
                <div>
                    {posts.data.map((post) => (
                        <PostCard key={post.id} post={post} />
                    ))}
                </div>
            )}

            <ListPagination paginator={posts} only={['posts']} />
        </div>
    );
}
