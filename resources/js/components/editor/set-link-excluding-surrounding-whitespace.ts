import type { Editor } from '@tiptap/core';
import { focusedEditorChain } from '@/components/editor/sync-editor-content';
import { surroundingWhitespaceLengths } from '@/components/editor/toggle-mark-excluding-surrounding-whitespace';

export function markRangeExcludingWhitespace(editor: Editor): {
    from: number;
    to: number;
} {
    const { from, to, empty } = editor.state.selection;

    if (empty) {
        return { from, to };
    }

    const selected = editor.state.doc.textBetween(from, to);
    const { leading, trailing } = surroundingWhitespaceLengths(selected);
    const nextFrom = from + leading;
    const nextTo = to - trailing;

    if (nextFrom >= nextTo) {
        return { from, to };
    }

    return { from: nextFrom, to: nextTo };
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
