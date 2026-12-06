import type { ChainedCommands, Content, Editor } from '@tiptap/core';

export function serializeEditorContent(value: Content | null): string {
    return JSON.stringify(value);
}

export function applyExternalEditorContent(editor: Editor, next: Content): void {
    editor.commands.setContent(next, { emitUpdate: false });
}

export function syncEditorFromParentValue(editor: Editor, lastSyncedValue: { current: string }, next: Content): void {
    const serialized = serializeEditorContent(next);

    if (serialized === lastSyncedValue.current) {
        return;
    }

    lastSyncedValue.current = serialized;
    applyExternalEditorContent(editor, next);
}

export function focusedEditorChain(editor: Editor): ChainedCommands {
    return editor.chain().focus(null, { scrollIntoView: false });
}
