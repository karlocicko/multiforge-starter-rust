import type { Command, Editor } from '@tiptap/core';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import { focusedEditorChain } from '@/components/editor/sync-editor-content';

/**
 * The selection without leading and trailing whitespace, in document positions. Walks the text
 * nodes, because `textBetween` offsets skip block boundaries and can't be added to positions.
 * Returns `null` when the selection holds no visible text.
 */
export function trimmedRange(doc: ProseMirrorNode, from: number, to: number): { from: number; to: number } | null {
    let start: number | null = null;
    let end: number | null = null;

    doc.nodesBetween(from, to, (node, position) => {
        if (!node.isText || node.text === undefined) {
            return;
        }

        const textFrom = Math.max(from, position);
        const textTo = Math.min(to, position + node.text.length);

        for (let index = textFrom; index < textTo; index++) {
            if (/\S/u.test(node.text[index - position])) {
                start ??= index;
                end = index + 1;
            }
        }
    });

    return start !== null && end !== null ? { from: start, to: end } : null;
}

export function createToggleMarkExcludingSurroundingWhitespaceCommand(mark: string): Command {
    return ({ commands, state }) => {
        const { from, to, empty } = state.selection;

        if (empty) {
            return commands.toggleMark(mark);
        }

        const range = trimmedRange(state.doc, from, to);
        const markType = state.schema.marks[mark];

        if (range === null || markType === undefined) {
            return commands.toggleMark(mark);
        }

        const innerHasMark = state.doc.rangeHasMark(range.from, range.to, markType);

        return (
            commands.setTextSelection(range) &&
            (innerHasMark ? commands.unsetMark(mark) : commands.setMark(mark)) &&
            commands.setTextSelection({ from, to })
        );
    };
}

export function toggleMarkExcludingSurroundingWhitespace(editor: Editor, mark: string): boolean {
    return focusedEditorChain(editor).command(createToggleMarkExcludingSurroundingWhitespaceCommand(mark)).run();
}
