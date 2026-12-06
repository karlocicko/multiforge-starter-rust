import { Badge } from '@cloudflare/kumo';

import type { PostStatus } from '@/types';

const badges: Record<PostStatus, { label: string; variant: 'success' | 'info' | 'secondary' | 'neutral' }> = {
    published: { label: 'Published', variant: 'success' },
    scheduled: { label: 'Scheduled', variant: 'info' },
    draft: { label: 'Draft', variant: 'secondary' },
    archived: { label: 'Archived', variant: 'neutral' },
};

/** A post's status as a colored badge. */
export default function StatusBadge({ status }: { status: PostStatus }) {
    const badge = badges[status];

    return <Badge variant={badge.variant}>{badge.label}</Badge>;
}
