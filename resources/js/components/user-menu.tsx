import { DropdownMenu, Sidebar } from '@cloudflare/kumo';
import { CaretUpDownIcon, GearSixIcon, SignOutIcon, UserCircleIcon } from '@phosphor-icons/react';
import { router, usePage } from '@inertiajs/react';

import { routes } from '@/routes';

export default function UserMenu() {
    const { user } = usePage().props.auth;

    if (!user) {
        return null;
    }

    function logout(): void {
        router.flushAll();
        router.post(routes.logout());
    }

    return (
        <Sidebar.Menu>
            <DropdownMenu>
                <DropdownMenu.Trigger
                    render={
                        <Sidebar.MenuButton icon={UserCircleIcon} tooltip={user.name}>
                            <span className="grid min-w-0 flex-1 text-left">
                                <span className="truncate font-medium">{user.name}</span>
                                <span className="truncate text-xs text-kumo-subtle">{user.email}</span>
                            </span>
                            <CaretUpDownIcon className="ml-auto size-4" />
                        </Sidebar.MenuButton>
                    }
                />
                <DropdownMenu.Content>
                    <DropdownMenu.LinkItem href={routes.settings.profile()} icon={GearSixIcon}>
                        Settings
                    </DropdownMenu.LinkItem>
                    <DropdownMenu.Separator />
                    <DropdownMenu.Item icon={SignOutIcon} onClick={logout}>
                        Log out
                    </DropdownMenu.Item>
                </DropdownMenu.Content>
            </DropdownMenu>
        </Sidebar.Menu>
    );
}
