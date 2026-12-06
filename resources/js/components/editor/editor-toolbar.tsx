import { Button, cn } from '@cloudflare/kumo';
import {
    ArrowUUpLeftIcon,
    ArrowUUpRightIcon,
    ImageIcon,
    LinkSimpleIcon,
    ListBulletsIcon,
    ListNumbersIcon,
    MinusIcon,
    QuotesIcon,
    TableIcon,
    TextAlignCenterIcon,
    TextAlignLeftIcon,
    TextAlignRightIcon,
    TextBIcon,
    TextHFiveIcon,
    TextHFourIcon,
    TextHSixIcon,
    TextHThreeIcon,
    TextHTwoIcon,
    TextItalicIcon,
    TextStrikethroughIcon,
    TextUnderlineIcon,
} from '@phosphor-icons/react';
import { useEditorState } from '@tiptap/react';
import { useRef, useState } from 'react';
import type { Editor } from '@tiptap/react';
import type { ChangeEvent, ReactNode } from 'react';

import { setLinkExcludingSurroundingWhitespace } from '@/components/editor/set-link-excluding-surrounding-whitespace';
import { focusedEditorChain } from '@/components/editor/sync-editor-content';
import { toggleMarkExcludingSurroundingWhitespace } from '@/components/editor/toggle-mark-excluding-surrounding-whitespace';
import { uploadMedia } from '@/lib/upload-media';

const HEADING_LEVELS = [
    { level: 2 as const, label: 'Heading 2', Icon: TextHTwoIcon },
    { level: 3 as const, label: 'Heading 3', Icon: TextHThreeIcon },
    { level: 4 as const, label: 'Heading 4', Icon: TextHFourIcon },
    { level: 5 as const, label: 'Heading 5', Icon: TextHFiveIcon },
    { level: 6 as const, label: 'Heading 6', Icon: TextHSixIcon },
];

function ToolbarButton({
    onClick,
    active,
    disabled = false,
    label,
    children,
}: {
    onClick: () => void;
    active?: boolean;
    disabled?: boolean;
    label: string;
    children: ReactNode;
}) {
    return (
        <Button
            type="button"
            variant="ghost"
            shape="square"
            size="sm"
            aria-label={label}
            title={label}
            aria-pressed={active}
            disabled={disabled}
            onMouseDown={(event) => event.preventDefault()}
            onClick={onClick}
            className={cn(active && 'bg-kumo-tint text-kumo-strong')}
            icon={children}
        />
    );
}

function ToolbarSeparator() {
    return <span className="mx-1 h-5 w-px bg-kumo-line" />;
}

/** The formatting toolbar above the rich-text editor. */
export default function EditorToolbar({ editor }: { editor: Editor }) {
    const fileInputRef = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);

    const toolbarState = useEditorState({
        editor,
        selector: ({ editor: current }) => ({
            canUndo: current.can().chain().focus().undo().run(),
            canRedo: current.can().chain().focus().redo().run(),
            heading2: current.isActive('heading', { level: 2 }),
            heading3: current.isActive('heading', { level: 3 }),
            heading4: current.isActive('heading', { level: 4 }),
            heading5: current.isActive('heading', { level: 5 }),
            heading6: current.isActive('heading', { level: 6 }),
            bold: current.isActive('bold'),
            italic: current.isActive('italic'),
            underline: current.isActive('underline'),
            strike: current.isActive('strike'),
            bulletList: current.isActive('bulletList'),
            orderedList: current.isActive('orderedList'),
            blockquote: current.isActive('blockquote'),
            alignLeft: current.isActive({ textAlign: 'left' }),
            alignCenter: current.isActive({ textAlign: 'center' }),
            alignRight: current.isActive({ textAlign: 'right' }),
            link: current.isActive('link'),
        }),
    });

    const headingActive: Record<(typeof HEADING_LEVELS)[number]['level'], boolean> = {
        2: toolbarState.heading2,
        3: toolbarState.heading3,
        4: toolbarState.heading4,
        5: toolbarState.heading5,
        6: toolbarState.heading6,
    };

    const setLink = (): void => {
        const previous = editor.getAttributes('link').href as string | undefined;
        const url = window.prompt('Link URL', previous ?? 'https://');

        if (url === null) {
            return;
        }

        setLinkExcludingSurroundingWhitespace(editor, url);
    };

    const handleImageUpload = async (event: ChangeEvent<HTMLInputElement>): Promise<void> => {
        const file = event.target.files?.[0];
        event.target.value = '';

        if (!file) {
            return;
        }

        setUploading(true);

        try {
            const media = await uploadMedia(file);
            focusedEditorChain(editor)
                .insertContent({
                    type: 'image',
                    attrs: {
                        src: media.variants.article || media.url,
                        alt: media.alt_text ?? '',
                        mediaId: media.id,
                    },
                })
                .run();

            let imagePos: number | null = null;

            editor.state.doc.descendants((node, pos) => {
                if (node.type.name === 'image' && node.attrs.mediaId === media.id) {
                    imagePos = pos;

                    return false;
                }

                return true;
            });

            if (imagePos !== null) {
                editor.commands.setNodeSelection(imagePos);
            }
        } catch (error) {
            window.alert(error instanceof Error ? error.message : 'Image upload failed.');
        } finally {
            setUploading(false);
        }
    };

    return (
        <div className="sticky top-0 z-10 flex flex-wrap items-center gap-0.5 rounded-t-lg border-b border-kumo-line bg-kumo-base p-2">
            <ToolbarButton
                label="Undo"
                onClick={() => focusedEditorChain(editor).undo().run()}
                disabled={!toolbarState.canUndo}
            >
                <ArrowUUpLeftIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Redo"
                onClick={() => focusedEditorChain(editor).redo().run()}
                disabled={!toolbarState.canRedo}
            >
                <ArrowUUpRightIcon />
            </ToolbarButton>

            <ToolbarSeparator />

            {HEADING_LEVELS.map(({ level, label, Icon }) => (
                <ToolbarButton
                    key={level}
                    label={label}
                    active={headingActive[level]}
                    onClick={() => focusedEditorChain(editor).toggleHeading({ level }).run()}
                >
                    <Icon />
                </ToolbarButton>
            ))}

            <ToolbarSeparator />

            <ToolbarButton
                label="Bold"
                active={toolbarState.bold}
                onClick={() => toggleMarkExcludingSurroundingWhitespace(editor, 'bold')}
            >
                <TextBIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Italic"
                active={toolbarState.italic}
                onClick={() => toggleMarkExcludingSurroundingWhitespace(editor, 'italic')}
            >
                <TextItalicIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Underline"
                active={toolbarState.underline}
                onClick={() => toggleMarkExcludingSurroundingWhitespace(editor, 'underline')}
            >
                <TextUnderlineIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Strikethrough"
                active={toolbarState.strike}
                onClick={() => toggleMarkExcludingSurroundingWhitespace(editor, 'strike')}
            >
                <TextStrikethroughIcon />
            </ToolbarButton>

            <ToolbarSeparator />

            <ToolbarButton
                label="Bullet list"
                active={toolbarState.bulletList}
                onClick={() => focusedEditorChain(editor).toggleBulletList().run()}
            >
                <ListBulletsIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Ordered list"
                active={toolbarState.orderedList}
                onClick={() => focusedEditorChain(editor).toggleOrderedList().run()}
            >
                <ListNumbersIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Blockquote"
                active={toolbarState.blockquote}
                onClick={() => focusedEditorChain(editor).toggleBlockquote().run()}
            >
                <QuotesIcon />
            </ToolbarButton>
            <ToolbarButton label="Horizontal rule" onClick={() => focusedEditorChain(editor).setHorizontalRule().run()}>
                <MinusIcon />
            </ToolbarButton>

            <ToolbarSeparator />

            <ToolbarButton
                label="Align left"
                active={toolbarState.alignLeft}
                onClick={() => focusedEditorChain(editor).setTextAlign('left').run()}
            >
                <TextAlignLeftIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Align center"
                active={toolbarState.alignCenter}
                onClick={() => focusedEditorChain(editor).setTextAlign('center').run()}
            >
                <TextAlignCenterIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Align right"
                active={toolbarState.alignRight}
                onClick={() => focusedEditorChain(editor).setTextAlign('right').run()}
            >
                <TextAlignRightIcon />
            </ToolbarButton>

            <ToolbarSeparator />

            <ToolbarButton label="Link" active={toolbarState.link} onClick={setLink}>
                <LinkSimpleIcon />
            </ToolbarButton>
            <ToolbarButton
                label={uploading ? 'Uploading…' : 'Insert image'}
                disabled={uploading}
                onClick={() => fileInputRef.current?.click()}
            >
                <ImageIcon />
            </ToolbarButton>
            <ToolbarButton
                label="Insert table"
                onClick={() =>
                    focusedEditorChain(editor)
                        .insertTable({
                            rows: 3,
                            cols: 3,
                            withHeaderRow: true,
                        })
                        .run()
                }
            >
                <TableIcon />
            </ToolbarButton>

            <input ref={fileInputRef} type="file" accept="image/*" className="hidden" onChange={handleImageUpload} />
        </div>
    );
}
