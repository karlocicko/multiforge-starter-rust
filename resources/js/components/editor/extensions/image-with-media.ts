import Image from '@tiptap/extension-image';

const ImageWithMedia = Image.extend({
    addAttributes() {
        return {
            ...this.parent?.(),
            mediaId: {
                default: null,
                // JSON-only — omit from rendered HTML attributes
                renderHTML: () => ({}),
            },
        };
    },
});

export default ImageWithMedia;
