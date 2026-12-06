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
};

/** A search box that reloads the list as the user types. */
export default function SearchFilter({ url, value, placeholder, only }: Props) {
    const [search, setSearch] = useState(value);
    const firstRender = useRef(true);

    useEffect(() => {
        if (firstRender.current) {
            firstRender.current = false;
            return;
        }

        const timeout = setTimeout(() => {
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
