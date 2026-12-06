import { Button, Empty, LayerCard, Link, LinkButton, Table, Text } from '@cloudflare/kumo';
import { FolderOpenIcon, PlusIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import ConfirmDeleteButton from '@/components/admin/confirm-delete-button';
import CreateCategoryDialog from '@/components/admin/create-category-dialog';
import ListPagination from '@/components/admin/list-pagination';
import PageHeader from '@/components/admin/page-header';
import SearchFilter from '@/components/admin/search-filter';
import { routes } from '@/routes';
import type { Paginator } from '@/types';

type CategoryRow = {
    id: number;
    name: string;
    slug: string;
    posts_count: number;
};

type Props = {
    categories: Paginator<CategoryRow>;
    filters: { search: string };
};

const reload = ['categories', 'filters'];

export default function CategoriesIndex({ categories, filters }: Props) {
    const [createOpen, setCreateOpen] = useState(false);

    return (
        <div className="grid gap-6">
            <PageHeader
                title="Categories"
                description="Organize posts into categories."
                actions={
                    <Button variant="primary" icon={<PlusIcon />} onClick={() => setCreateOpen(true)}>
                        New category
                    </Button>
                }
            />

            <SearchFilter
                url={routes.admin.categories.index()}
                value={filters.search}
                placeholder="Search categories…"
                only={reload}
            />

            {categories.data.length === 0 ? (
                <Empty
                    icon={<FolderOpenIcon size={48} className="text-kumo-inactive" />}
                    title={filters.search ? 'No matching categories' : 'No categories yet'}
                    description="Create a category to organize your posts."
                    contents={
                        <Button variant="primary" icon={<PlusIcon />} onClick={() => setCreateOpen(true)}>
                            Create category
                        </Button>
                    }
                />
            ) : (
                <LayerCard className="p-0">
                    <Table>
                        <Table.Header>
                            <Table.Row>
                                <Table.Head>Name</Table.Head>
                                <Table.Head>Slug</Table.Head>
                                <Table.Head>Posts</Table.Head>
                                <Table.Head className="text-right">Actions</Table.Head>
                            </Table.Row>
                        </Table.Header>
                        <Table.Body>
                            {categories.data.map((category) => (
                                <Table.Row key={category.id}>
                                    <Table.Cell>
                                        <Link href={routes.admin.categories.edit(category.id)} variant="plain">
                                            <Text bold>{category.name}</Text>
                                        </Link>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{category.slug}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{category.posts_count}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="flex justify-end gap-2">
                                            <LinkButton href={routes.admin.categories.edit(category.id)} size="sm">
                                                Edit
                                            </LinkButton>
                                            <ConfirmDeleteButton
                                                action={routes.admin.categories.destroy(category.id)}
                                                title="Delete this category?"
                                                description="Posts in this category keep their content but lose the category link."
                                            />
                                        </div>
                                    </Table.Cell>
                                </Table.Row>
                            ))}
                        </Table.Body>
                    </Table>
                </LayerCard>
            )}

            <ListPagination paginator={categories} only={reload} />

            <CreateCategoryDialog open={createOpen} onOpenChange={setCreateOpen} />
        </div>
    );
}

CategoriesIndex.layout = {
    breadcrumbs: [{ title: 'Categories', href: routes.admin.categories.index() }],
};
