import { Empty, LayerCard, Link, LinkButton, Table, Text } from '@cloudflare/kumo';
import { NewspaperIcon, PlusIcon } from '@phosphor-icons/react';

import PageHeader from '@/components/admin/page-header';
import StatusBadge from '@/components/admin/status-badge';
import { formatDateTime } from '@/lib/format-date';
import { routes } from '@/routes';
import type { PostStatus } from '@/types';

type RecentPost = {
    id: number;
    title: string;
    status: PostStatus;
    updated_at: string;
    category: string | null;
    author: string;
};

type Props = {
    stats: { published: number; drafts: number; scheduled: number };
    recentPosts: RecentPost[];
};

export default function Dashboard({ stats, recentPosts }: Props) {
    const newPost = (
        <LinkButton href={routes.admin.posts.create()} variant="primary" icon={<PlusIcon />}>
            New post
        </LinkButton>
    );

    return (
        <div className="grid gap-6">
            <PageHeader title="Dashboard" description="Overview of your blog content." actions={newPost} />

            <div className="grid gap-4 sm:grid-cols-3">
                {[
                    { label: 'Published', value: stats.published },
                    { label: 'Drafts', value: stats.drafts },
                    { label: 'Scheduled', value: stats.scheduled },
                ].map((stat) => (
                    <LayerCard key={stat.label}>
                        <LayerCard.Primary className="grid gap-1 px-5 py-4">
                            <Text variant="secondary">{stat.label}</Text>
                            <Text variant="heading" size="lg" as="p">
                                {stat.value}
                            </Text>
                        </LayerCard.Primary>
                    </LayerCard>
                ))}
            </div>

            <section className="grid gap-4">
                <div className="flex items-center justify-between gap-3">
                    <Text variant="heading" size="lg" as="h2">
                        Recent posts
                    </Text>
                    <LinkButton href={routes.admin.posts.index()} size="sm">
                        View all
                    </LinkButton>
                </div>

                {recentPosts.length === 0 ? (
                    <Empty
                        icon={<NewspaperIcon size={48} className="text-kumo-inactive" />}
                        title="No posts yet"
                        description="Create your first post to get started."
                        contents={newPost}
                    />
                ) : (
                    <LayerCard className="p-0">
                        <Table>
                            <Table.Header>
                                <Table.Row>
                                    <Table.Head>Title</Table.Head>
                                    <Table.Head>Status</Table.Head>
                                    <Table.Head>Category</Table.Head>
                                    <Table.Head>Updated</Table.Head>
                                </Table.Row>
                            </Table.Header>
                            <Table.Body>
                                {recentPosts.map((post) => (
                                    <Table.Row key={post.id}>
                                        <Table.Cell>
                                            <div className="grid gap-0.5">
                                                <Link href={routes.admin.posts.edit(post.id)} variant="plain">
                                                    <Text bold>{post.title}</Text>
                                                </Link>
                                                <Text variant="secondary" size="xs">
                                                    {post.author}
                                                </Text>
                                            </div>
                                        </Table.Cell>
                                        <Table.Cell>
                                            <StatusBadge status={post.status} />
                                        </Table.Cell>
                                        <Table.Cell>
                                            <Text variant="secondary">{post.category ?? '—'}</Text>
                                        </Table.Cell>
                                        <Table.Cell>
                                            <Text variant="secondary">{formatDateTime(post.updated_at)}</Text>
                                        </Table.Cell>
                                    </Table.Row>
                                ))}
                            </Table.Body>
                        </Table>
                    </LayerCard>
                )}
            </section>
        </div>
    );
}

Dashboard.layout = {
    breadcrumbs: [{ title: 'Dashboard', href: routes.admin.dashboard() }],
};
