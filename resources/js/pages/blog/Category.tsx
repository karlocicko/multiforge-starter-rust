import { Empty, Link, Text } from '@cloudflare/kumo';
import { FileTextIcon } from '@phosphor-icons/react';

import ListPagination from '@/components/admin/list-pagination';
import PostCard from '@/components/blog/post-card';
import { routes } from '@/routes';
import type { Paginator, PostCard as PostCardType } from '@/types';

type Props = {
    category: { id: number; name: string; slug: string; description: string | null };
    posts: Paginator<PostCardType>;
};

export default function BlogCategory({ category, posts }: Props) {
    return (
        <div className="grid gap-10">
            <header className="grid max-w-2xl gap-1.5">
                <Text variant="secondary">
                    <Link
                        href={routes.blog.index()}
                        variant="plain"
                        className="text-kumo-subtle hover:text-kumo-default"
                    >
                        Blog
                    </Link>
                    <span aria-hidden="true"> / </span>
                    Category
                </Text>
                <h1 className="text-4xl font-semibold text-kumo-default md:text-5xl">{category.name}</h1>
                {category.description && (
                    <Text variant="secondary" DANGEROUS_className="text-pretty">
                        {category.description}
                    </Text>
                )}
            </header>

            {posts.data.length === 0 ? (
                <Empty
                    icon={<FileTextIcon size={48} className="text-kumo-inactive" />}
                    title="No posts in this category"
                    description="Published posts assigned here will appear in this list."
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
