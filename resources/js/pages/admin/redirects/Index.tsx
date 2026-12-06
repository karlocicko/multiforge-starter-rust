import { Badge, Button, Empty, LayerCard, LinkButton, Table } from '@cloudflare/kumo';
import { PlusIcon, ShuffleIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import ConfirmDeleteButton from '@/components/admin/confirm-delete-button';
import CreateRedirectDialog from '@/components/admin/create-redirect-dialog';
import ListPagination from '@/components/admin/list-pagination';
import PageHeader from '@/components/admin/page-header';
import type { RedirectRow } from '@/components/admin/redirect-fields';
import SearchFilter from '@/components/admin/search-filter';
import { routes } from '@/routes';
import type { Paginator } from '@/types';

type Props = {
    redirects: Paginator<RedirectRow>;
    filters: { search: string };
};

const reload = ['redirects', 'filters'];

export default function RedirectsIndex({ redirects, filters }: Props) {
    const [createOpen, setCreateOpen] = useState(false);

    return (
        <div className="grid gap-6">
            <PageHeader
                title="Redirects"
                description="Manage permanent and temporary path redirects."
                actions={
                    <Button variant="primary" icon={<PlusIcon />} onClick={() => setCreateOpen(true)}>
                        New redirect
                    </Button>
                }
            />

            <SearchFilter
                url={routes.admin.redirects.index()}
                value={filters.search}
                placeholder="Search from or to path…"
                only={reload}
            />

            {redirects.data.length === 0 ? (
                <Empty
                    icon={<ShuffleIcon size={48} className="text-kumo-inactive" />}
                    title={filters.search ? 'No matching redirects' : 'No redirects yet'}
                    description="Add a redirect when a public URL changes."
                    contents={
                        <Button variant="primary" icon={<PlusIcon />} onClick={() => setCreateOpen(true)}>
                            Create redirect
                        </Button>
                    }
                />
            ) : (
                <LayerCard className="p-0">
                    <Table>
                        <Table.Header>
                            <Table.Row>
                                <Table.Head>From</Table.Head>
                                <Table.Head>To</Table.Head>
                                <Table.Head>Status</Table.Head>
                                <Table.Head className="text-right">Actions</Table.Head>
                            </Table.Row>
                        </Table.Header>
                        <Table.Body>
                            {redirects.data.map((redirect) => (
                                <Table.Row key={redirect.id}>
                                    <Table.Cell>
                                        <span className="font-mono text-[0.9em]">{redirect.from_path}</span>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <span className="font-mono text-[0.9em]">{redirect.to_path}</span>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <Badge variant="secondary">{redirect.status_code}</Badge>
                                    </Table.Cell>
                                    <Table.Cell>
                                        <div className="flex justify-end gap-2">
                                            <LinkButton href={routes.admin.redirects.edit(redirect.id)} size="sm">
                                                Edit
                                            </LinkButton>
                                            <ConfirmDeleteButton
                                                action={routes.admin.redirects.destroy(redirect.id)}
                                                title="Delete this redirect?"
                                                description="Traffic to the old path will no longer be redirected."
                                            />
                                        </div>
                                    </Table.Cell>
                                </Table.Row>
                            ))}
                        </Table.Body>
                    </Table>
                </LayerCard>
            )}

            <ListPagination paginator={redirects} only={reload} />

            <CreateRedirectDialog open={createOpen} onOpenChange={setCreateOpen} />
        </div>
    );
}

RedirectsIndex.layout = {
    breadcrumbs: [{ title: 'Redirects', href: routes.admin.redirects.index() }],
};
