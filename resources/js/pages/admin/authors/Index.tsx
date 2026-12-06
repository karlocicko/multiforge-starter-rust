import { Button, Empty, LayerCard, Table, Text } from '@cloudflare/kumo';
import { PlusIcon, UsersIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import AuthorDialog, { type AuthorRow } from '@/components/admin/author-dialog';
import ConfirmDeleteButton from '@/components/admin/confirm-delete-button';
import ListPagination from '@/components/admin/list-pagination';
import PageHeader from '@/components/admin/page-header';
import SearchFilter from '@/components/admin/search-filter';
import { routes } from '@/routes';
import type { Paginator } from '@/types';

type Props = {
    authors: Paginator<AuthorRow>;
    filters: { search: string };
};

const reload = ['authors', 'filters'];

export default function AuthorsIndex({ authors, filters }: Props) {
    const [dialogOpen, setDialogOpen] = useState(false);
    const [editing, setEditing] = useState<AuthorRow | null>(null);

    const openDialog = (author: AuthorRow | null) => {
        setEditing(author);
        setDialogOpen(true);
    };

    return (
        <div className="grid gap-6">
            <PageHeader
                title="Authors"
                description="People who write posts. Each author gets a public profile for SEO."
                actions={
                    <Button variant="primary" icon={<PlusIcon />} onClick={() => openDialog(null)}>
                        New author
                    </Button>
                }
            />

            <SearchFilter
                url={routes.admin.authors.index()}
                value={filters.search}
                placeholder="Search authors…"
                only={reload}
            />

            {authors.data.length === 0 ? (
                <Empty
                    icon={<UsersIcon size={48} className="text-kumo-inactive" />}
                    title="No matching authors"
                    description="Try another name, email, or slug."
                />
            ) : (
                <LayerCard className="p-0">
                    <Table>
                        <Table.Header>
                            <Table.Row>
                                <Table.Head>Name</Table.Head>
                                <Table.Head>Slug</Table.Head>
                                <Table.Head>Email</Table.Head>
                                <Table.Head>Posts</Table.Head>
                                <Table.Head className="text-right">Actions</Table.Head>
                            </Table.Row>
                        </Table.Header>
                        <Table.Body>
                            {authors.data.map((author) => (
                                <Table.Row key={author.id}>
                                    <Table.Cell>
                                        <Text bold>{author.name}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{author.slug}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{author.email}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Text variant="secondary">{author.posts_count}</Text>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="flex justify-end gap-2">
                                            <Button size="sm" onClick={() => openDialog(author)}>
                                                Edit
                                            </Button>
                                            {author.can_delete && (
                                                <ConfirmDeleteButton
                                                    action={routes.admin.authors.destroy(author.id)}
                                                    title="Delete this author?"
                                                    description="Their account and public profile are removed."
                                                />
                                            )}
                                        </div>
                                    </Table.Cell>
                                </Table.Row>
                            ))}
                        </Table.Body>
                    </Table>
                </LayerCard>
            )}

            <ListPagination paginator={authors} only={reload} />

            <AuthorDialog author={editing} open={dialogOpen} onOpenChange={setDialogOpen} />
        </div>
    );
}

AuthorsIndex.layout = {
    breadcrumbs: [{ title: 'Authors', href: routes.admin.authors.index() }],
};
