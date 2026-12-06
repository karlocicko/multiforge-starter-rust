/**
 * Every URL the frontend links or submits to. Keep these in sync with `src/routes/web.rs`.
 */
export const routes = {
    home: () => '/',
    login: () => '/login',
    logout: () => '/logout',
    register: () => '/register',
    password: {
        request: () => '/forgot-password',
        email: () => '/forgot-password',
        update: () => '/reset-password',
        confirm: () => '/user/confirm-password',
    },
    verification: {
        notice: () => '/email/verify',
        send: () => '/email/verification-notification',
    },
    settings: {
        profile: () => '/settings/profile',
        security: () => '/settings/security',
        password: () => '/settings/password',
        appearance: () => '/settings/appearance',
    },
    blog: {
        index: () => '/blog',
        show: (slug: string) => `/blog/${slug}`,
        category: (slug: string) => `/blog/category/${slug}`,
        author: (slug: string) => `/blog/authors/${slug}`,
    },
    admin: {
        dashboard: () => '/admin',
        posts: {
            index: () => '/admin/posts',
            create: () => '/admin/posts/create',
            store: () => '/admin/posts',
            edit: (id: number) => `/admin/posts/${id}/edit`,
            update: (id: number) => `/admin/posts/${id}`,
            destroy: (id: number) => `/admin/posts/${id}`,
            preview: (id: number) => `/admin/posts/${id}/preview`,
        },
        authors: {
            index: () => '/admin/authors',
            store: () => '/admin/authors',
            update: (id: number) => `/admin/authors/${id}`,
            destroy: (id: number) => `/admin/authors/${id}`,
        },
        categories: {
            index: () => '/admin/categories',
            store: () => '/admin/categories',
            edit: (id: number) => `/admin/categories/${id}/edit`,
            update: (id: number) => `/admin/categories/${id}`,
            destroy: (id: number) => `/admin/categories/${id}`,
        },
        media: {
            index: () => '/admin/media',
            store: () => '/admin/media',
            update: (id: number) => `/admin/media/${id}`,
            destroy: (id: number) => `/admin/media/${id}`,
        },
        redirects: {
            index: () => '/admin/redirects',
            store: () => '/admin/redirects',
            edit: (id: number) => `/admin/redirects/${id}/edit`,
            update: (id: number) => `/admin/redirects/${id}`,
            destroy: (id: number) => `/admin/redirects/${id}`,
        },
        settings: {
            edit: () => '/admin/settings',
            update: () => '/admin/settings',
        },
    },
};
