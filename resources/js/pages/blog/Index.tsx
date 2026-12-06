import { Empty, Text } from '@cloudflare/kumo';
import { FileTextIcon } from '@phosphor-icons/react';

import ListPagination from '@/components/admin/list-pagination';
import PostCard from '@/components/blog/post-card';
import type { Paginator, PostCard as PostCardType } from '@/types';

type Props = {
    posts: Paginator<PostCardType>;
};

export default function BlogIndex({ posts }: Props) {
    return (
        <div className="grid gap-10">
            <header className="grid max-w-2xl gap-1.5">
                <h1 className="text-4xl font-semibold text-kumo-default md:text-5xl">Blog</h1>
                <Text variant="secondary">Essays, updates, and notes from the team.</Text>
            </header>

            {posts.data.length === 0 ? (
                <Empty
                    icon={<FileTextIcon size={48} className="text-kumo-inactive" />}
                    title="No posts published yet"
                    description="Check back soon for new writing."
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
