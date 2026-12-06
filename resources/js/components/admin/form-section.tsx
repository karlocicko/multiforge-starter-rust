import { LayerCard, Text } from '@cloudflare/kumo';
import type { ReactNode } from 'react';

type Props = {
    title: string;
    description?: string;
    children: ReactNode;
};

/** A titled card that groups related fields in an admin form. */
export default function FormSection({ title, description, children }: Props) {
    return (
        <LayerCard>
            <LayerCard.Secondary className="grid gap-0.5">
                <Text bold>{title}</Text>
                {description ? <Text variant="secondary">{description}</Text> : null}
            </LayerCard.Secondary>
            <LayerCard.Primary className="grid gap-4 px-5 py-4">{children}</LayerCard.Primary>
        </LayerCard>
    );
}
