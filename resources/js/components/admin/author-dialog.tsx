import { Button, Dialog, Input, InputArea, SensitiveInput } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import { routes } from '@/routes';

export type AuthorRow = {
    id: number;
    name: string;
    slug: string | null;
    email: string;
    bio: string | null;
    website_url: string | null;
    linkedin_url: string | null;
    x_url: string | null;
    posts_count: number;
    can_delete: boolean;
};

type Props = {
    /** The author to edit, or `null` to create a new one. */
    author: AuthorRow | null;
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

/** Creates or edits an author: account access plus the public byline used for SEO. */
export default function AuthorDialog({ author, open, onOpenChange }: Props) {
    const editing = author !== null;

    return (
        <Dialog.Root open={open} onOpenChange={onOpenChange}>
            <Dialog size="xl">
                <div className="grid max-h-[85dvh] gap-6 overflow-y-auto px-6 py-5">
                    <div className="grid gap-1.5">
                        <Dialog.Title className="text-base font-semibold">
                            {editing ? 'Edit author' : 'Create author'}
                        </Dialog.Title>
                        <Dialog.Description className="text-kumo-subtle">
                            Account access plus the public byline profile used for SEO.
                        </Dialog.Description>
                    </div>
                    <Form
                        key={author?.id ?? 'new'}
                        action={editing ? routes.admin.authors.update(author.id) : routes.admin.authors.store()}
                        method={editing ? 'put' : 'post'}
                        options={{ preserveScroll: true }}
                        onSuccess={() => onOpenChange(false)}
                        resetOnSuccess={!editing}
                        className="grid gap-6"
                    >
                        {({ processing, errors }) => (
                            <>
                                <div className="grid gap-4 md:grid-cols-2">
                                    <div className="grid content-start gap-4">
                                        <Input
                                            label="Name"
                                            name="name"
                                            required
                                            defaultValue={author?.name}
                                            error={errors.name}
                                        />
                                        <Input
                                            label="Slug"
                                            name="slug"
                                            defaultValue={author?.slug ?? ''}
                                            placeholder="optional"
                                            description="Used in /blog/authors/{slug}."
                                            error={errors.slug}
                                        />
                                        <Input
                                            label="Email address"
                                            name="email"
                                            type="email"
                                            required
                                            defaultValue={author?.email}
                                            error={errors.email}
                                        />
                                        <SensitiveInput
                                            label="Password"
                                            name="password"
                                            autoComplete="new-password"
                                            required={!editing}
                                            description={
                                                editing ? 'Leave blank to keep the current password.' : undefined
                                            }
                                            error={errors.password}
                                        />
                                    </div>
                                    <div className="grid content-start gap-4">
                                        <InputArea
                                            label="Bio"
                                            name="bio"
                                            defaultValue={author?.bio ?? ''}
                                            error={errors.bio}
                                        />
                                        <Input
                                            label="Website"
                                            name="website_url"
                                            type="url"
                                            defaultValue={author?.website_url ?? ''}
                                            placeholder="https://"
                                            error={errors.website_url}
                                        />
                                        <Input
                                            label="LinkedIn"
                                            name="linkedin_url"
                                            type="url"
                                            defaultValue={author?.linkedin_url ?? ''}
                                            placeholder="https://linkedin.com/in/…"
                                            error={errors.linkedin_url}
                                        />
                                        <Input
                                            label="X"
                                            name="x_url"
                                            type="url"
                                            defaultValue={author?.x_url ?? ''}
                                            placeholder="https://x.com/…"
                                            error={errors.x_url}
                                        />
                                    </div>
                                </div>
                                <div className="flex justify-end gap-2">
                                    <Dialog.Close render={(props) => <Button {...props}>Cancel</Button>} />
                                    <Button type="submit" variant="primary" loading={processing}>
                                        {editing ? 'Update author' : 'Create author'}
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
