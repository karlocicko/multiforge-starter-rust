import { LinkButton, Text } from '@cloudflare/kumo';
import { usePage } from '@inertiajs/react';

import { routes } from '@/routes';

type Props = {
    description: string | null;
};

export default function Welcome({ description }: Props) {
    const { name } = usePage().props;

    return (
        <section className="flex min-h-[60vh] flex-col justify-center gap-8 py-8">
            <div className="grid max-w-2xl gap-3">
                <Text variant="secondary">Welcome</Text>
                <h1 className="text-4xl font-semibold text-balance text-kumo-default md:text-5xl">{name}</h1>
                <Text size="lg">{description || 'A clean site template with pages and a built-in blog.'}</Text>
            </div>

            <div>
                <LinkButton href={routes.blog.index()} variant="primary">
                    Read the blog
                </LinkButton>
            </div>
        </section>
    );
}
