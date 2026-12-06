import { Text } from '@cloudflare/kumo';
import type { ReactNode } from 'react';

import AppBrand from '@/components/app-brand';

type Props = {
    title?: string;
    description?: string;
    children: ReactNode;
};

export default function AuthLayout({ title, description, children }: Props) {
    return (
        <div className="flex min-h-svh flex-col items-center justify-center bg-kumo-canvas px-6 py-10">
            <div className="grid w-full max-w-sm gap-8">
                <div className="grid justify-items-center gap-4">
                    <AppBrand />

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
