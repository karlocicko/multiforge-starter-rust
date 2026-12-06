import { cn } from '@cloudflare/kumo';

export default function AppLogo({ className }: { className?: string }) {
    return (
        <img
            src="/multiforge.svg"
            alt=""
            width={32}
            height={32}
            className={cn('size-8 rounded-md', className)}
            decoding="async"
        />
    );
}
