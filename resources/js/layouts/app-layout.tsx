import { Breadcrumbs, Sidebar } from '@cloudflare/kumo';
import {
    FolderSimpleIcon,
    GearSixIcon,
    ImageIcon,
    NewspaperIcon,
    ShuffleIcon,
    SquaresFourIcon,
    UsersIcon,
} from '@phosphor-icons/react';
import { usePage } from '@inertiajs/react';
import { Fragment, type ReactNode } from 'react';

import AppLogo from '@/components/app-logo';
import UserMenu from '@/components/user-menu';
import { routes } from '@/routes';
import type { BreadcrumbItem } from '@/types';

type Props = {
    breadcrumbs?: BreadcrumbItem[];
    children: ReactNode;
};

const navigation = [
    { title: 'Dashboard', href: routes.admin.dashboard(), icon: SquaresFourIcon, exact: true },
    { title: 'Posts', href: routes.admin.posts.index(), icon: NewspaperIcon },
    { title: 'Authors', href: routes.admin.authors.index(), icon: UsersIcon },
    { title: 'Categories', href: routes.admin.categories.index(), icon: FolderSimpleIcon },
    { title: 'Media', href: routes.admin.media.index(), icon: ImageIcon },
    { title: 'Redirects', href: routes.admin.redirects.index(), icon: ShuffleIcon },
    { title: 'Settings', href: routes.admin.settings.edit(), icon: GearSixIcon },
];

export default function AppLayout({ breadcrumbs = [], children }: Props) {
    const page = usePage();
    const path = page.url.split('?')[0];
    const { name } = page.props;

    return (
        <Sidebar.Provider defaultOpen className="h-svh">
            <Sidebar>
                <Sidebar.Header>
                    <Sidebar.Menu>
                        <Sidebar.MenuButton href={routes.home()} icon={<AppLogo className="size-5" />}>
                            <span className="uppercase">{name}</span>
                        </Sidebar.MenuButton>
                    </Sidebar.Menu>
                </Sidebar.Header>

                <Sidebar.Content>
                    <Sidebar.Group>
                        <Sidebar.GroupLabel>Platform</Sidebar.GroupLabel>
                        <Sidebar.Menu>
                            {navigation.map((item) => (
                                <Sidebar.MenuButton
                                    key={item.href}
                                    href={item.href}
                                    icon={item.icon}
                                    tooltip={item.title}
                                    active={item.exact ? path === item.href : path.startsWith(item.href)}
                                >
                                    {item.title}
                                </Sidebar.MenuButton>
                            ))}
                        </Sidebar.Menu>
                    </Sidebar.Group>
                </Sidebar.Content>

                <Sidebar.Footer>
                    <UserMenu />
                </Sidebar.Footer>
            </Sidebar>

            <div className="flex min-w-0 flex-1 flex-col overflow-y-auto bg-kumo-canvas">
                <header className="sticky top-0 z-10 flex h-[58px] shrink-0 items-center gap-3 border-b border-kumo-line bg-kumo-canvas px-4">
                    <Sidebar.Trigger />
                    {breadcrumbs.length > 0 && (
                        <Breadcrumbs size="sm">
                            {breadcrumbs.map((item, index) => (
                                <Fragment key={item.href}>
                                    {index > 0 && <Breadcrumbs.Separator />}
                                    {index === breadcrumbs.length - 1 ? (
                                        <Breadcrumbs.Current>{item.title}</Breadcrumbs.Current>
                                    ) : (
                                        <Breadcrumbs.Link href={item.href}>{item.title}</Breadcrumbs.Link>
                                    )}
                                </Fragment>
                            ))}
                        </Breadcrumbs>
                    )}
                </header>

                <main className="flex-1 px-4 py-6 md:px-8">{children}</main>
            </div>
        </Sidebar.Provider>
    );
}
