import { Button, Dialog } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import { CategoryDetailsFields, CategorySeoFields } from '@/components/admin/category-fields';
import { routes } from '@/routes';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

export default function CreateCategoryDialog({ open, onOpenChange }: Props) {
    return (
        <Dialog.Root open={open} onOpenChange={onOpenChange}>
            <Dialog size="xl">
                <div className="grid gap-6 px-6 py-5">
                    <div className="grid gap-1.5">
                        <Dialog.Title className="text-base font-semibold">Create category</Dialog.Title>
                        <Dialog.Description className="text-kumo-subtle">
                            Name, slug, and SEO metadata for this category.
                        </Dialog.Description>
                    </div>
                    <Form
                        action={routes.admin.categories.store()}
                        method="post"
                        options={{ preserveScroll: true }}
                        onSuccess={() => onOpenChange(false)}
                        resetOnSuccess
                        className="grid gap-4"
                    >
                        {({ processing, errors }) => (
                            <>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid content-start gap-4">
                                        <CategoryDetailsFields errors={errors} />
                                    </div>
                                    <div className="grid content-start gap-4">
                                        <CategorySeoFields errors={errors} />
                                    </div>
                                </div>
                                <div className="flex justify-end gap-2 pt-2">
                                    <Dialog.Close render={(props) => <Button {...props}>Cancel</Button>} />
                                    <Button type="submit" variant="primary" loading={processing}>
                                        Create category
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </div>
            </Dialog>
        </Dialog.Root>
    );
}
