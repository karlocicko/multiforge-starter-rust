import { Tabs, Text } from '@cloudflare/kumo';
import { router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { routes } from '@/routes';

const tabs = [
    { value: routes.settings.profile(), label: 'Profile' },
    { value: routes.settings.security(), label: 'Security' },
    { value: routes.settings.appearance(), label: 'Appearance' },
];

export default function SettingsLayout({ children }: { children: ReactNode }) {
    const path = usePage().url.split('?')[0];

    return (
        <div className="mx-auto grid w-full max-w-3xl gap-6">
            <div className="grid gap-1.5">
                <Text variant="heading" size="lg" as="h1">
                    Settings
                </Text>
                <Text variant="secondary">Manage your profile and account settings</Text>
            </div>

            <Tabs
                variant="underline"
                tabs={tabs}
                value={path}
                onValueChange={(value) => router.visit(String(value), { preserveScroll: true })}
            />

            <div className="grid gap-6">{children}</div>
        </div>
    );
}
