import { Text } from '@cloudflare/kumo';
import type { ReactNode } from 'react';

type Props = {
    title: string;
    description?: string;
    actions?: ReactNode;
};

/** The heading row at the top of every admin page. */
export default function PageHeader({ title, description, actions }: Props) {
    return (
        <div className="flex flex-wrap items-end justify-between gap-4">
            <div className="grid gap-1.5">
                <Text variant="heading" size="lg" as="h1">
                    {title}
                </Text>
                {description && <Text variant="secondary">{description}</Text>}
            </div>
            {actions && <div className="flex items-center gap-2">{actions}</div>}
        </div>
    );
}
