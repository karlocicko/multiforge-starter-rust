import { ListItem } from '@tiptap/extension-list';

/**
 * Allow headings as the primary block inside list items so toggling a
 * heading into a bullet/ordered list (or the reverse) keeps both styles.
 */
const ListItemWithHeading = ListItem.extend({
    content: '(paragraph | heading) block*',
});

export default ListItemWithHeading;
