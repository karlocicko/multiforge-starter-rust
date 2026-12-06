import { InputGroup } from '@cloudflare/kumo';
import { router } from '@inertiajs/react';
import { MagnifyingGlassIcon } from '@phosphor-icons/react';
import { useEffect, useRef, useState } from 'react';

type Props = {
    url: string;
    value: string;
    placeholder: string;
    /** Props to reload, so the rest of the page keeps its state. */
    only: string[];
    /** Other active filters, kept in the query when the search changes. */
    query?: Record<string, string | number>;
};

/** A search box that reloads the list as the user types. */
export default function SearchFilter({ url, value, placeholder, only, query = {} }: Props) {
    const [search, setSearch] = useState(value);
    const firstRender = useRef(true);
    // The timer reads the filters when it fires, so a select changed during the debounce isn't undone.
    const latestQuery = useRef(query);
    latestQuery.current = query;

    useEffect(() => {
        if (firstRender.current) {
            firstRender.current = false;
            return;
        }

        const timeout = setTimeout(() => {
            router.get(url, search ? { ...latestQuery.current, search } : latestQuery.current, {
                only,
                preserveState: true,
                replace: true,
            });
        }, 300);

        return () => clearTimeout(timeout);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [search]);

    return (
        <InputGroup className="w-full max-w-sm">
            <InputGroup.Addon>
                <MagnifyingGlassIcon />
            </InputGroup.Addon>
            <InputGroup.Input
                type="search"
                aria-label={placeholder}
                placeholder={placeholder}
                value={search}
                onChange={(event) => setSearch(event.target.value)}
            />
        </InputGroup>
    );
}
