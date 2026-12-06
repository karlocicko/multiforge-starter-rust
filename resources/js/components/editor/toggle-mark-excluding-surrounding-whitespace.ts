import type { Command, Editor } from '@tiptap/core';
import { focusedEditorChain } from '@/components/editor/sync-editor-content';

export function surroundingWhitespaceLengths(text: string): {
    leading: number;
    trailing: number;
} {
    const leading = /^\s*/u.exec(text)?.[0].length ?? 0;
    const trailing = /\s*$/u.exec(text)?.[0].length ?? 0;

    if (leading + trailing >= text.length) {
        return { leading: 0, trailing: 0 };
    }

    return { leading, trailing };
}

export function createToggleMarkExcludingSurroundingWhitespaceCommand(mark: string): Command {
    return ({ commands, state }) => {
        const { from, to, empty } = state.selection;

        if (empty) {
            return commands.toggleMark(mark);
        }

        const selected = state.doc.textBetween(from, to);
        const { leading, trailing } = surroundingWhitespaceLengths(selected);

        const nextFrom = from + leading;
        const nextTo = to - trailing;
        const markType = state.schema.marks[mark];

        if (nextFrom >= nextTo || markType === undefined) {
            return commands.toggleMark(mark);
        }

        const innerHasMark = state.doc.rangeHasMark(nextFrom, nextTo, markType);

        return (
            commands.setTextSelection({
                from: nextFrom,
                to: nextTo,
            }) &&
            (innerHasMark ? commands.unsetMark(mark) : commands.setMark(mark)) &&
            commands.setTextSelection({ from, to })
        );
    };
}

export function toggleMarkExcludingSurroundingWhitespace(editor: Editor, mark: string): boolean {
    return focusedEditorChain(editor).command(createToggleMarkExcludingSurroundingWhitespaceCommand(mark)).run();
}
