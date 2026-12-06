import { Link, Text } from '@cloudflare/kumo';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLogo from '@/components/app-logo';
import { routes } from '@/routes';

type Props = {
    title?: string;
    description?: string;
    children: ReactNode;
};

export default function AuthLayout({ title, description, children }: Props) {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-svh flex-col items-center justify-center bg-kumo-canvas px-6 py-10">
            <div className="grid w-full max-w-sm gap-8">
                <div className="grid justify-items-center gap-4">
                    <Link href={routes.home()} variant="plain" className="grid justify-items-center gap-2">
                        <AppLogo className="size-10" />
                        <Text variant="heading" size="lg" as="span">
                            {name}
                        </Text>
                    </Link>

                    <div className="grid gap-1.5 text-center">
                        <Text variant="heading" as="h1">
                            {title}
                        </Text>
                        <Text variant="secondary">{description}</Text>
                    </div>
                </div>

                {children}
            </div>
        </div>
    );
}
