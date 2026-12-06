import { Pagination } from '@cloudflare/kumo';
import { router } from '@inertiajs/react';

import type { Paginator } from '@/types';

type Props = {
    paginator: Paginator<unknown>;
    only: string[];
};

/** Kumo pagination that moves between server-side pages and keeps the query string. */
export default function ListPagination({ paginator, only }: Props) {
    if (paginator.last_page <= 1) {
        return null;
    }

    const goTo = (page: number) => {
        const query = Object.fromEntries(new URLSearchParams(window.location.search));

        router.get(window.location.pathname, { ...query, page }, { only, preserveState: true, preserveScroll: true });
    };

    return (
        <Pagination
            page={paginator.current_page}
            perPage={paginator.per_page}
            totalCount={paginator.total}
            setPage={goTo}
        />
    );
}
