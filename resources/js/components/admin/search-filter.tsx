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
    /** Runs the search instead of the default reload, for a page that combines it with other filters. */
    onSearch?: (search: string) => void;
};

/** A search box that reloads the list as the user types. */
export default function SearchFilter({ url, value, placeholder, only, onSearch }: Props) {
    const [search, setSearch] = useState(value);
    // The box takes a search set from elsewhere, such as a page link or a failed reload, without searching
    // again. It keeps text typed since its last search, which the pending debounce still sends.
    const lastSent = useRef(value);
    const skipDebounce = useRef(true);

    if (value !== lastSent.current) {
        const untouched = search === lastSent.current;
        lastSent.current = value;

        if (untouched && value !== search) {
            skipDebounce.current = true;
            setSearch(value);
        }
    }

    // The timer calls the latest handler, so a filter changed during the debounce isn't undone.
    const latestOnSearch = useRef(onSearch);
    latestOnSearch.current = onSearch;

    useEffect(() => {
        if (skipDebounce.current) {
            skipDebounce.current = false;
            return;
        }

        const timeout = setTimeout(() => {
            lastSent.current = search;

            if (latestOnSearch.current) {
                latestOnSearch.current(search);
                return;
            }

            router.get(url, search ? { search } : {}, { only, preserveState: true, replace: true });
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
