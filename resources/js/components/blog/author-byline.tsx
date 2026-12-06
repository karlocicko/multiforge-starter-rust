import { Link } from '@cloudflare/kumo';

import { routes } from '@/routes';
import type { AuthorSummary } from '@/types';

type Props = {
    author: AuthorSummary | null | undefined;
    prefix?: string;
};

/** The author's name, linked to their archive when they have a public slug. */
export default function AuthorByline({ author, prefix = '' }: Props) {
    if (!author) {
        return null;
    }

    const label = `${prefix}${author.name}`;

    if (author.slug) {
        return (
            <Link
                href={routes.blog.author(author.slug)}
                variant="plain"
                className="text-kumo-subtle hover:text-kumo-default"
            >
                {label}
            </Link>
        );
    }

    return <span>{label}</span>;
}
