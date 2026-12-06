export type User = {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
};

export type BreadcrumbItem = {
    title: string;
    href: string;
};

export type FlashToast = {
    type: 'success' | 'info' | 'warning' | 'error';
    message: string;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
};

export type MediaItem = {
    id: number;
    url: string;
    alt_text: string | null;
    caption: string | null;
    width: number | null;
    height: number | null;
    mime_type: string;
    original_filename: string;
    size: number;
    variants: {
        thumbnail: string;
        card: string;
        article: string;
        og: string;
    };
};

export type PostStatus = 'draft' | 'scheduled' | 'published' | 'archived';

export type AuthorSummary = {
    id: number;
    name: string;
    slug: string | null;
};

export type CategorySummary = {
    id: number;
    name: string;
    slug: string;
};

export type PostCard = {
    id: number;
    title: string;
    slug: string;
    excerpt: string | null;
    published_at: string | null;
    category: CategorySummary | null;
    featured_image: MediaItem | null;
    author: AuthorSummary;
};

export type PostDetail = Omit<PostCard, 'published_at'> & {
    content: Record<string, unknown>;
    published_at: string | null;
    updated_at: string;
    is_preview: boolean;
};

export type StatusOption = {
    value: PostStatus;
    label: string;
};
