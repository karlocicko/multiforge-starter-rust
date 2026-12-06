import { Button, Dialog } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';
import { TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';

type Props = {
    action: string;
    title: string;
    description: string;
    label?: string;
};

/** A delete button that asks for confirmation in a Kumo dialog before submitting. */
export default function ConfirmDeleteButton({ action, title, description, label = 'Delete' }: Props) {
    const [open, setOpen] = useState(false);

    return (
        <Dialog.Root open={open} onOpenChange={setOpen}>
            <Dialog.Trigger
                render={(props) => (
                    <Button {...props} size="sm" variant="secondary-destructive" icon={<TrashIcon />}>
                        {label}
                    </Button>
                )}
            />
            <Dialog size="sm">
                <div className="grid gap-6 px-6 py-5">
                    <div className="grid gap-1.5">
                        <Dialog.Title className="text-base font-semibold">{title}</Dialog.Title>
                        <Dialog.Description className="text-kumo-subtle">{description}</Dialog.Description>
                    </div>
                    <Form
                        action={action}
                        method="delete"
                        options={{ preserveScroll: true }}
                        onSuccess={() => setOpen(false)}
                        className="flex justify-end gap-2"
                    >
                        {({ processing }) => (
                            <>
                                <Dialog.Close render={(props) => <Button {...props}>Cancel</Button>} />
                                <Button type="submit" variant="destructive" loading={processing}>
                                    {label}
                                </Button>
                            </>
                        )}
                    </Form>
                </div>
            </Dialog>
        </Dialog.Root>
    );
}
