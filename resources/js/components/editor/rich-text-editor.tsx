import { cn } from '@cloudflare/kumo';
import CharacterCount from '@tiptap/extension-character-count';
import Link from '@tiptap/extension-link';
import Placeholder from '@tiptap/extension-placeholder';
import { TableKit } from '@tiptap/extension-table';
import TextAlign from '@tiptap/extension-text-align';
import Underline from '@tiptap/extension-underline';
import { EditorContent, ReactNodeViewRenderer, useEditor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { useEffect, useRef } from 'react';
import type { Content } from '@tiptap/react';

import EditorToolbar from '@/components/editor/editor-toolbar';
import ExcludeSurroundingWhitespaceFromMarks from '@/components/editor/extensions/exclude-surrounding-whitespace-from-marks';
import ImageWithMedia from '@/components/editor/extensions/image-with-media';
import ListItemWithHeading from '@/components/editor/extensions/list-item-with-heading';
import ImageWithMediaNodeView from '@/components/editor/image-with-media-node-view';
import { serializeEditorContent, syncEditorFromParentValue } from '@/components/editor/sync-editor-content';

const emptyDoc: Content = {
    type: 'doc',
    content: [{ type: 'paragraph' }],
};

const EditableImageWithMedia = ImageWithMedia.extend({
    addNodeView() {
        return ReactNodeViewRenderer(ImageWithMediaNodeView);
    },
});

type RichTextEditorProps = {
    value: Content | null;
    onChange: (value: Content) => void;
    name?: string;
    placeholder?: string;
    className?: string;
};

/** The TipTap editor for post content. Stores TipTap JSON and mirrors it into a hidden input named `name`. */
export default function RichTextEditor({
    value,
    onChange,
    name = 'content',
    placeholder = 'Start writing…',
    className,
}: RichTextEditorProps) {
    const lastSyncedValue = useRef(serializeEditorContent(value ?? emptyDoc));

    const editor = useEditor({
        immediatelyRender: false,
        extensions: [
            StarterKit.configure({
                heading: {
                    levels: [2, 3, 4, 5, 6],
                },
                // Replaced by ListItemWithHeading so list items can keep heading nodes.
                listItem: false,
                // Registered below with their own configuration; StarterKit's copies would add a second click handler.
                link: false,
                underline: false,
            }),
            ListItemWithHeading,
            ExcludeSurroundingWhitespaceFromMarks,
            Underline,
            TextAlign.configure({
                types: ['heading', 'paragraph'],
            }),
            Link.configure({
                openOnClick: false,
                autolink: true,
                linkOnPaste: true,
            }),
            EditableImageWithMedia.configure({
                allowBase64: false,
            }),
            Placeholder.configure({
                placeholder,
            }),
            CharacterCount,
            TableKit.configure({
                table: {
                    resizable: true,
                },
            }),
        ],
        content: value ?? emptyDoc,
        shouldRerenderOnTransaction: false,
        editorProps: {
            attributes: {
                class: 'prose prose-neutral in-data-[mode=dark]:prose-invert max-w-none min-h-[420px] px-4 py-3 text-kumo-default focus:outline-none',
            },
        },
        onUpdate: ({ editor: current }) => {
            const json = current.getJSON();
            lastSyncedValue.current = serializeEditorContent(json);
            onChange(json);
        },
    });

    useEffect(() => {
        if (!editor) {
            return;
        }

        syncEditorFromParentValue(editor, lastSyncedValue, value ?? emptyDoc);
    }, [editor, value]);

    return (
        <div className={cn('rounded-lg bg-kumo-base ring ring-kumo-line', className)}>
            {editor ? <EditorToolbar editor={editor} /> : null}
            <div className="overflow-x-auto">
                <EditorContent editor={editor} />
            </div>
            <input type="hidden" name={name} value={JSON.stringify(value ?? emptyDoc)} />
            {editor ? (
                <div className="border-t border-kumo-line px-3 py-1.5 text-xs text-kumo-subtle">
                    {editor.storage.characterCount.characters()} characters
                </div>
            ) : null}
        </div>
    );
}
