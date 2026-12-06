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
