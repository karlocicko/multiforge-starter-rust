import { Text } from '@cloudflare/kumo';

import { routes } from '@/routes';

export default function Dashboard() {
    return (
        <div className="grid gap-1.5">
            <Text variant="heading" size="lg" as="h1">
                Dashboard
            </Text>
            <Text variant="secondary">Overview of your site.</Text>
        </div>
    );
}

Dashboard.layout = {
    breadcrumbs: [{ title: 'Dashboard', href: routes.admin.dashboard() }],
};
