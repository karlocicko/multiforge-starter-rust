import '../css/app.css';
import { LinkProvider, Toasty, TooltipProvider, createKumoToastManager } from '@cloudflare/kumo';
import { createInertiaApp, router } from '@inertiajs/react';

import InertiaLink from '@/components/inertia-link';
import { initializeAppearance } from '@/hooks/use-appearance';
import AppLayout from '@/layouts/app-layout';
import AuthLayout from '@/layouts/auth-layout';
import SettingsLayout from '@/layouts/settings-layout';
import SiteLayout from '@/layouts/site-layout';

const toasts = createKumoToastManager();

void createInertiaApp({
    layout: (name) => {
        switch (true) {
            case name === 'Error':
                return null;
            case name.startsWith('auth/'):
                return AuthLayout;
            case name.startsWith('settings/'):
                return [AppLayout, SettingsLayout];
            case name === 'Welcome':
            case name.startsWith('blog/'):
                return SiteLayout;
            default:
                return AppLayout;
        }
    },
    strictMode: true,
    serverHead: true,
    withApp(app) {
        return (
            <LinkProvider component={InertiaLink}>
                <TooltipProvider>
                    <Toasty toastManager={toasts}>{app}</Toasty>
                </TooltipProvider>
            </LinkProvider>
        );
    },
    progress: {
        color: '#4B5563',
    },
});

router.on('flash', (event) => {
    const toast = event.detail.flash.toast;

    if (toast) {
        toasts.add({ title: toast.message, variant: toast.type });
    }
});

initializeAppearance();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
