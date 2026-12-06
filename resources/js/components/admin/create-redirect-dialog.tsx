import { Button, Dialog } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import RedirectFields from '@/components/admin/redirect-fields';
import { routes } from '@/routes';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

export default function CreateRedirectDialog({ open, onOpenChange }: Props) {
    return (
        <Dialog.Root open={open} onOpenChange={onOpenChange}>
            <Dialog size="lg">
                <div className="grid gap-6 px-6 py-5">
                    <div className="grid gap-1.5">
                        <Dialog.Title className="text-base font-semibold">Create redirect</Dialog.Title>
                        <Dialog.Description className="text-kumo-subtle">
                            Send visitors of an old path to its new location.
                        </Dialog.Description>
                    </div>
                    <Form
                        action={routes.admin.redirects.store()}
                        method="post"
                        options={{ preserveScroll: true }}
                        onSuccess={() => onOpenChange(false)}
                        resetOnSuccess
                        className="grid gap-4"
                    >
                        {({ processing, errors }) => (
                            <>
                                <RedirectFields errors={errors} />
                                <div className="flex justify-end gap-2 pt-2">
                                    <Dialog.Close render={(props) => <Button {...props}>Cancel</Button>} />
                                    <Button type="submit" variant="primary" loading={processing}>
                                        Create redirect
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
