import { Empty, LayerCard, Link, LinkButton, Select, Table, Text } from '@cloudflare/kumo';
import { router } from '@inertiajs/react';
import { useState } from 'react';
import { NewspaperIcon, PlusIcon } from '@phosphor-icons/react';

import ConfirmDeleteButton from '@/components/admin/confirm-delete-button';
import ListPagination from '@/components/admin/list-pagination';
import PageHeader from '@/components/admin/page-header';
import SearchFilter from '@/components/admin/search-filter';
import StatusBadge from '@/components/admin/status-badge';
import { formatDate } from '@/lib/format-date';
import { routes } from '@/routes';
import type { AuthorSummary, CategorySummary, MediaItem, Paginator, PostStatus, StatusOption } from '@/types';

type PostRow = {
    id: number;
    title: string;
    slug: string;
    status: PostStatus;
    published_at: string | null;
    updated_at: string;
    category: CategorySummary | null;
    author: AuthorSummary;
    featured_image: MediaItem | null;
};

type Filters = {
    search: string;
    status: PostStatus | null;
    category_id: number | null;
    sort: 'updated_at' | 'published_at';
    direction: 'asc' | 'desc';
};

type Props = {
    posts: Paginator<PostRow>;
    filters: Filters;
    categories: CategorySummary[];
    statuses: StatusOption[];
};

const reload = ['posts', 'filters'];
const all = 'all';

export default function PostsIndex({ posts, filters: serverFilters, categories, statuses }: Props) {
    // The filters as selected, ahead of a pending reload, so the next change sent meanwhile keeps them.
    const [filters, setFilters] = useState(serverFilters);
    const [syncedFilters, setSyncedFilters] = useState(serverFilters);

    if (serverFilters !== syncedFilters) {
        setSyncedFilters(serverFilters);
        setFilters(serverFilters);
    }

    /** The filters as query parameters, without empty ones. */
    const queryFrom = (values: Partial<Filters>) =>
        Object.fromEntries(Object.entries(values).filter(([, value]) => value !== null && value !== '')) as Record<
            string,
            string | number
        >;

    /** Reloads the list with one filter changed, keeping the others. */
    const applyFilter = (changes: Partial<Filters>) => {
        const next = { ...filters, ...changes };
        setFilters(next);

        router.get(routes.admin.posts.index(), queryFrom(next), {
            only: reload,
            preserveState: true,
            replace: true,
            // A failed reload keeps the old results, so the selects go back to the filters they show.
            // The search box keeps its own text, so the search stays as typed for the next request.
            // A newer selection cancels this visit instead of failing it, so it is never reset here.
            onHttpException: () => setFilters((current) => ({ ...serverFilters, search: current.search })),
            onNetworkError: () => setFilters((current) => ({ ...serverFilters, search: current.search })),
        });
    };

    const newPost = (
        <LinkButton href={routes.admin.posts.create()} variant="primary" icon={<PlusIcon />}>
            New post
        </LinkButton>
    );

    return (
        <div className="grid gap-6">
            <PageHeader title="Posts" description="Create, filter, and manage blog posts." actions={newPost} />

            <div className="flex flex-wrap items-center gap-3">
                <SearchFilter
                    url={routes.admin.posts.index()}
                    value={filters.search}
                    placeholder="Search titles…"
                    only={reload}
                    onSearch={(search) => applyFilter({ search })}
                />
                <Select
                    aria-label="Status"
                    className="w-44"
                    value={filters.status ?? all}
                    onValueChange={(value) => applyFilter({ status: value === all ? null : (value as PostStatus) })}
                    items={{
                        [all]: 'All statuses',
                        ...Object.fromEntries(statuses.map((status) => [status.value, status.label])),
                    }}
                />
                <Select
                    aria-label="Category"
                    className="w-48"
                    value={filters.category_id ? String(filters.category_id) : all}
                    onValueChange={(value) => applyFilter({ category_id: value === all ? null : Number(value) })}
                    items={{
                        [all]: 'All categories',
                        ...Object.fromEntries(categories.map((category) => [String(category.id), category.name])),
                    }}
                />
                <Select
                    aria-label="Sort"
                    className="w-52"
                    value={`${filters.sort}:${filters.direction}`}
                    onValueChange={(value) => {
                        const [sort, direction] = String(value).split(':') as [Filters['sort'], Filters['direction']];
                        applyFilter({ sort, direction });
                    }}
                    items={{
                        'updated_at:desc': 'Recently updated',
                        'updated_at:asc': 'Least recently updated',
                        'published_at:desc': 'Newest published',
                        'published_at:asc': 'Oldest published',
                    }}
                />
            </div>

            {posts.data.length === 0 ? (
                <Empty
                    icon={<NewspaperIcon size={48} className="text-kumo-inactive" />}
                    title="No posts found"
                    description="Try adjusting the filters or create a new post."
                    contents={newPost}
                />
            ) : (
                <LayerCard className="overflow-x-auto p-0">
                    <Table>
                        <Table.Header>
                            <Table.Row>
                                <Table.Head>Title</Table.Head>
                                <Table.Head>Status</Table.Head>
                                <Table.Head>Category</Table.Head>
                                <Table.Head>Published</Table.Head>
                                <Table.Head>Updated</Table.Head>
                                <Table.Head className="text-right">Actions</Table.Head>
                            </Table.Row>
                        </Table.Header>
                        <Table.Body>
                            {posts.data.map((post) => (
                                <Table.Row key={post.id}>
                                    <Table.Cell>
                                        <div className="flex items-center gap-3">
                                            {post.featured_image ? (
                                                <img
                                                    src={post.featured_image.variants.thumbnail}
                                                    alt=""
                                                    className="size-10 shrink-0 rounded-md object-cover"
                                                />
                                            ) : null}
                                            <div className="grid min-w-0 gap-0.5">
                                                <Link href={routes.admin.posts.edit(post.id)} variant="plain">
                                                    <Text bold>{post.title}</Text>
                                                </Link>
                                                <Text variant="secondary" size="xs">
                                                    /{post.slug} · {post.author.name}
                                                </Text>
                                            </div>
                                        </div>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <StatusBadge status={post.status} />
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{post.category?.name ?? '—'}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{formatDate(post.published_at)}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{formatDate(post.updated_at)}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="flex justify-end gap-2">
                                            <LinkButton href={routes.admin.posts.edit(post.id)} size="sm">
                                                Edit
                                            </LinkButton>
                                            <ConfirmDeleteButton
                                                action={routes.admin.posts.destroy(post.id)}
                                                title="Delete this post?"
                                                description="This permanently removes the post. Its images stay in the media library."
                                            />
                                        </div>
                                    </Table.Cell>
                                </Table.Row>
                            ))}
                        </Table.Body>
                    </Table>
                </LayerCard>
            )}

            <ListPagination paginator={posts} only={reload} />
        </div>
    );
}

PostsIndex.layout = {
    breadcrumbs: [{ title: 'Posts', href: routes.admin.posts.index() }],
};
