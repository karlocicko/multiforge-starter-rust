import { Extension } from '@tiptap/core';
import { createToggleMarkExcludingSurroundingWhitespaceCommand } from '@/components/editor/toggle-mark-excluding-surrounding-whitespace';

const ExcludeSurroundingWhitespaceFromMarks = Extension.create({
    name: 'excludeSurroundingWhitespaceFromMarks',
    // Lower than the default (100) so these commands replace StarterKit marks.
    priority: 1,
    addCommands() {
        return {
            toggleBold: () => createToggleMarkExcludingSurroundingWhitespaceCommand('bold'),
            toggleItalic: () => createToggleMarkExcludingSurroundingWhitespaceCommand('italic'),
            toggleUnderline: () => createToggleMarkExcludingSurroundingWhitespaceCommand('underline'),
            toggleStrike: () => createToggleMarkExcludingSurroundingWhitespaceCommand('strike'),
        };
    },
});

export default ExcludeSurroundingWhitespaceFromMarks;
