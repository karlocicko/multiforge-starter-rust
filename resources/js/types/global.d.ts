import type { FlashToast, User } from '@/types';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            auth: { user: User | null };
            status: string | null;
        };
        flashDataType: {
            toast?: FlashToast;
        };
    }
}
