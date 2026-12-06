import { useSyncExternalStore } from 'react';

export type Appearance = 'light' | 'dark' | 'system';

const listeners = new Set<() => void>();

function storedAppearance(): Appearance {
    if (typeof window === 'undefined') {
        return 'system';
    }

    const value = localStorage.getItem('appearance');

    return value === 'light' || value === 'dark' ? value : 'system';
}

function prefersDark(): boolean {
    return window.matchMedia('(prefers-color-scheme: dark)').matches;
}

function apply(appearance: Appearance): void {
    const isDark = appearance === 'dark' || (appearance === 'system' && prefersDark());

    document.documentElement.dataset.mode = isDark ? 'dark' : 'light';
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

export function initializeAppearance(): void {
    if (typeof window === 'undefined') {
        return;
    }

    apply(storedAppearance());

    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => apply(storedAppearance()));
}

export function useAppearance(): { appearance: Appearance; updateAppearance: (appearance: Appearance) => void } {
    const appearance = useSyncExternalStore(subscribe, storedAppearance, () => 'system' as const);

    function updateAppearance(next: Appearance): void {
        localStorage.setItem('appearance', next);
        apply(next);
        listeners.forEach((listener) => listener());
    }

    return { appearance, updateAppearance };
}
