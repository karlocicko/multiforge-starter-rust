import { Text } from '@cloudflare/kumo';

type Props = {
    title: string;
    description?: string;
};

export default function SectionHeading({ title, description }: Props) {
    return (
        <div className="grid gap-1">
            <Text variant="heading" as="h2">
                {title}
            </Text>
            {description && <Text variant="secondary">{description}</Text>}
        </div>
    );
}
