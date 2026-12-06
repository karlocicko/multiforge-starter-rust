import { Link } from '@inertiajs/react';
import { Fragment } from 'react';
import type { JSONContent, Content } from '@tiptap/react';
import type { CSSProperties, ReactNode } from 'react';

type TipTapRendererProps = {
    content: Content | null | undefined;
    className?: string;
};

/** Whether `href` is a page of this site, not a file such as `/storage/…` or `/sitemap.xml`. */
function isInternalPage(href: string): boolean {
    if (typeof window === 'undefined') {
        return false;
    }

    let url: URL;

    try {
        url = new URL(href, window.location.origin);
    } catch {
        return false;
    }

    return (
        url.origin === window.location.origin &&
        !url.pathname.startsWith('/storage/') &&
        !/\.[a-z0-9]+$/iu.test(url.pathname)
    );
}

/** An ordered list's first number, or `undefined` for the default 1. */
function listStart(value: unknown): number | undefined {
    if (typeof value !== 'number' && (typeof value !== 'string' || value.trim() === '')) {
        return undefined;
    }

    const start = Number(value);

    return Number.isInteger(start) && start !== 1 ? start : undefined;
}

const SAFE_ABSOLUTE_URL_PATTERN = /^(?:https?:|mailto:|tel:)/i;

function sanitizeUrl(value: unknown, fallback = ''): string {
    if (typeof value !== 'string') {
        return fallback;
    }

    const trimmed = value.trim();

    if (trimmed === '') {
        return fallback;
    }

    if (trimmed.startsWith('//') || trimmed.startsWith('\\')) {
        return fallback;
    }

    if (SAFE_ABSOLUTE_URL_PATTERN.test(trimmed) || trimmed.startsWith('#') || trimmed.startsWith('/')) {
        return trimmed;
    }

    if (/^[a-z][a-z0-9+.-]*:/i.test(trimmed)) {
        return fallback;
    }

    return trimmed;
}

function spanValue(value: unknown): number | undefined {
    if (typeof value === 'number' && Number.isFinite(value) && Number.isInteger(value) && value >= 1) {
        return value;
    }

    if (typeof value === 'string' && value.trim() !== '') {
        const parsed = Number(value);

        if (Number.isFinite(parsed) && Number.isInteger(parsed) && parsed >= 1) {
            return parsed;
        }
    }

    return undefined;
}

type HeadingLevel = 2 | 3 | 4 | 5 | 6;

function headingLevel(value: unknown): HeadingLevel {
    if (value === 2 || value === 3 || value === 4 || value === 5 || value === 6) {
        return value;
    }

    if (typeof value === 'string') {
        const parsed = Number(value);

        if (parsed === 2 || parsed === 3 || parsed === 4 || parsed === 5 || parsed === 6) {
            return parsed;
        }
    }

    return 2;
}

function getTextAlignStyle(attrs?: Record<string, unknown> | null): CSSProperties | undefined {
    const textAlign = attrs?.textAlign;

    if (textAlign === 'left' || textAlign === 'center' || textAlign === 'right' || textAlign === 'justify') {
        return { textAlign };
    }

    return undefined;
}

function splitEdgeWhitespace(text: string): {
    leading: string;
    core: string;
    trailing: string;
} {
    const leading = /^\s*/u.exec(text)?.[0] ?? '';
    const trailing = /\s*$/u.exec(text.slice(leading.length))?.[0] ?? '';
    const core = text.slice(leading.length, text.length - trailing.length);

    return { leading, core, trailing };
}

function applyMarks(text: string, marks?: JSONContent['marks']): ReactNode {
    if (!marks || marks.length === 0) {
        return text;
    }

    return marks.reduce<ReactNode>((acc, mark) => {
        switch (mark.type) {
            case 'bold':
                return <strong>{acc}</strong>;
            case 'italic':
                return <em>{acc}</em>;
            case 'underline':
                return <u>{acc}</u>;
            case 'strike':
                return <s>{acc}</s>;
            case 'code':
                return <code>{acc}</code>;
            case 'link': {
                const href = sanitizeUrl(mark.attrs?.href, '#');
                const target = typeof mark.attrs?.target === 'string' ? mark.attrs.target : undefined;

                // Same-tab links to pages of this site navigate client-side.
                if (target === undefined && isInternalPage(href)) {
                    return <Link href={href}>{acc}</Link>;
                }

                return (
                    <a href={href} target={target} rel={target === '_blank' ? 'noopener noreferrer' : undefined}>
                        {acc}
                    </a>
                );
            }
            default:
                return acc;
        }
    }, text);
}

function wrapMarks(text: string, marks?: JSONContent['marks']): ReactNode {
    if (!marks || marks.length === 0) {
        return text;
    }

    const { leading, core, trailing } = splitEdgeWhitespace(text);

    if (core === '') {
        return applyMarks(text, marks);
    }

    const marked = applyMarks(core, marks);

    if (leading === '' && trailing === '') {
        return marked;
    }

    return (
        <>
            {leading}
            {marked}
            {trailing}
        </>
    );
}

function renderNodes(nodes?: JSONContent[]): ReactNode[] {
    if (!nodes) {
        return [];
    }

    return nodes.map((node, index) => <Fragment key={index}>{renderNode(node)}</Fragment>);
}

function renderNode(node: JSONContent): ReactNode {
    switch (node.type) {
        case 'doc':
            return <>{renderNodes(node.content)}</>;
        case 'paragraph':
            return <p style={getTextAlignStyle(node.attrs)}>{node.content ? renderNodes(node.content) : <br />}</p>;
        case 'heading': {
            const level = headingLevel(node.attrs?.level);
            const style = getTextAlignStyle(node.attrs);
            const children = renderNodes(node.content);
            const Tag = `h${level}` as 'h2' | 'h3' | 'h4' | 'h5' | 'h6';

            return <Tag style={style}>{children}</Tag>;
        }
        case 'text':
            return wrapMarks(node.text ?? '', node.marks);
        case 'hardBreak':
            return <br />;
        case 'bulletList':
            return <ul>{renderNodes(node.content)}</ul>;
        case 'orderedList':
            return <ol start={listStart(node.attrs?.start)}>{renderNodes(node.content)}</ol>;
        case 'listItem':
            return <li>{renderNodes(node.content)}</li>;
        case 'blockquote':
            return <blockquote>{renderNodes(node.content)}</blockquote>;
        case 'codeBlock':
            return (
                <pre>
                    <code>{node.content?.map((child) => child.text).join('')}</code>
                </pre>
            );
        case 'horizontalRule':
            return <hr />;
        case 'image': {
            const src = sanitizeUrl(node.attrs?.src);
            const alt = typeof node.attrs?.alt === 'string' ? node.attrs.alt : '';
            const title = typeof node.attrs?.title === 'string' ? node.attrs.title : undefined;

            if (!src) {
                return null;
            }

            return <img src={src} alt={alt} title={title} />;
        }
        case 'table':
            return (
                <div className="overflow-x-auto">
                    <table>{renderNodes(node.content)}</table>
                </div>
            );
        case 'tableRow':
            return <tr>{renderNodes(node.content)}</tr>;
        case 'tableHeader':
            return (
                <th colSpan={spanValue(node.attrs?.colspan)} rowSpan={spanValue(node.attrs?.rowspan)}>
                    {renderNodes(node.content)}
                </th>
            );
        case 'tableCell':
            return (
                <td colSpan={spanValue(node.attrs?.colspan)} rowSpan={spanValue(node.attrs?.rowspan)}>
                    {renderNodes(node.content)}
                </td>
            );
        default:
            return node.content ? <>{renderNodes(node.content)}</> : null;
    }
}

export default function TipTapRenderer({ content, className }: TipTapRendererProps) {
    if (!content) {
        return null;
    }

    const doc: JSONContent =
        typeof content === 'string'
            ? {
                  type: 'doc',
                  content: [
                      {
                          type: 'paragraph',
                          content: [{ type: 'text', text: content }],
                      },
                  ],
              }
            : Array.isArray(content)
              ? { type: 'doc', content }
              : content;

    return <div className={className}>{renderNode(doc)}</div>;
}
