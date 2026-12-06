import { Text } from '@cloudflare/kumo';

type Props = {
    error: {
        status: number;
        message: string;
    };
};

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-kumo-canvas px-6">
            <div className="flex items-center gap-4">
                <span className="border-r border-kumo-line pr-4">
                    <Text variant="heading" size="lg" as="span">
                        {error.status}
                    </Text>
                </span>
                <Text variant="secondary">{error.message}</Text>
            </div>
        </div>
    );
}
