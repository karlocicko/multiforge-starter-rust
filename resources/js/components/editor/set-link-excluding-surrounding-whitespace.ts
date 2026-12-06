import type { Editor } from '@tiptap/core';
import { focusedEditorChain } from '@/components/editor/sync-editor-content';
import { trimmedRange } from '@/components/editor/toggle-mark-excluding-surrounding-whitespace';

export function markRangeExcludingWhitespace(editor: Editor): {
    from: number;
    to: number;
} {
    const { from, to, empty } = editor.state.selection;

    if (empty) {
        return { from, to };
    }

    return trimmedRange(editor.state.doc, from, to) ?? { from, to };
}

export function setLinkExcludingSurroundingWhitespace(editor: Editor, href: string): boolean {
    if (href === '') {
        return focusedEditorChain(editor).extendMarkRange('link').unsetLink().run();
    }

    if (editor.isActive('link')) {
        return focusedEditorChain(editor).extendMarkRange('link').setLink({ href }).run();
    }

    const { from, to } = editor.state.selection;
    const range = markRangeExcludingWhitespace(editor);

    return focusedEditorChain(editor).setTextSelection(range).setLink({ href }).setTextSelection({ from, to }).run();
}
