import { Link, Text } from '@cloudflare/kumo';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLogo from '@/components/app-logo';
import { routes } from '@/routes';

const navigation = [
    { title: 'Home', href: routes.home() },
    { title: 'Blog', href: routes.blog.index() },
];

export default function SiteLayout({ children }: { children: ReactNode }) {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-screen flex-col bg-kumo-canvas text-kumo-default">
            <header className="sticky top-0 z-10 border-b border-kumo-line bg-kumo-canvas">
                <div className="mx-auto flex w-full max-w-5xl items-center justify-between gap-6 px-6 py-3">
                    <Link href={routes.home()} variant="plain" className="flex items-center gap-2.5">
                        <AppLogo />
                        <Text variant="heading" as="span">
                            {name}
                        </Text>
                    </Link>

                    <nav className="flex items-center gap-1">
                        {navigation.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                variant="plain"
                                className="rounded-md px-3 py-1.5 text-kumo-subtle hover:bg-kumo-tint hover:text-kumo-default"
                            >
                                {item.title}
                            </Link>
                        ))}
                    </nav>
                </div>
            </header>

            <main className="mx-auto w-full max-w-5xl flex-1 px-6 py-12 md:py-16">{children}</main>

            <footer className="border-t border-kumo-line">
                <div className="mx-auto flex w-full max-w-5xl flex-col gap-3 px-6 py-6 sm:flex-row sm:items-center sm:justify-between">
                    <Text variant="secondary">
                        &copy; {new Date().getFullYear()} {name}
                    </Text>
                    <div className="flex items-center gap-4">
                        {navigation.map((item) => (
                            <Link key={item.href} href={item.href} variant="current" className="text-kumo-subtle">
                                {item.title}
                            </Link>
                        ))}
                    </div>
                </div>
            </footer>
        </div>
    );
}
