import { Link, Text } from '@cloudflare/kumo';
import { usePage } from '@inertiajs/react';

import AppLogo from '@/components/app-logo';
import { routes } from '@/routes';

/** The logo and uppercase wordmark linking home. */
export default function AppBrand() {
    const { name } = usePage().props;

    return (
        <Link href={routes.home()} variant="plain">
            <span className="flex items-center gap-3">
                <AppLogo />
                <Text variant="heading" as="span">
                    <span className="uppercase">{name}</span>
                </Text>
            </span>
        </Link>
    );
}
