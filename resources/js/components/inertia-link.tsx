import type { LinkComponentProps } from '@cloudflare/kumo';
import { Link } from '@inertiajs/react';
import { type MouseEvent, forwardRef } from 'react';

/**
 * Lets every Kumo link (`Link`, `LinkButton`, `Sidebar.MenuButton href`, `Breadcrumbs.Link`…) navigate with Inertia.
 * External and new-tab links fall back to a plain anchor. Media events like `onProgress` clash with Inertia's
 * visit callbacks and never fire on anchors, so they are dropped.
 */
const InertiaLink = forwardRef<HTMLAnchorElement, LinkComponentProps>(
    ({ href = '', target, onClick, onProgress: _onProgress, onError: _onError, to: _to, ...props }, ref) => {
        if (target === '_blank' || /^https?:\/\//.test(href)) {
            return <a ref={ref} href={href} target={target} onClick={onClick} {...props} />;
        }

        return (
            <Link
                ref={ref}
                href={href}
                onClick={(event: MouseEvent) => onClick?.(event as MouseEvent<HTMLAnchorElement>)}
                {...props}
            />
        );
    },
);

InertiaLink.displayName = 'InertiaLink';

export default InertiaLink;
