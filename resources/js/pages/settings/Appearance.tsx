import { LayerCard, Tabs } from '@cloudflare/kumo';

import SectionHeading from '@/components/section-heading';
import { type Appearance as AppearanceMode, useAppearance } from '@/hooks/use-appearance';
import { routes } from '@/routes';

const modes = [
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
    { value: 'system', label: 'System' },
];

export default function Appearance() {
    const { appearance, updateAppearance } = useAppearance();

    return (
        <LayerCard>
            <LayerCard.Primary className="grid gap-6 px-5 py-4">
                <SectionHeading title="Appearance settings" description="Update your account's appearance settings" />

                <div>
                    <Tabs
                        variant="segmented"
                        tabs={modes}
                        value={appearance}
                        onValueChange={(value) => updateAppearance(value as AppearanceMode)}
                    />
                </div>
            </LayerCard.Primary>
        </LayerCard>
    );
}

Appearance.layout = {
    breadcrumbs: [{ title: 'Appearance settings', href: routes.settings.appearance() }],
};
