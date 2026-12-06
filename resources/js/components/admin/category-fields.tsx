import { Input, InputArea } from '@cloudflare/kumo';

export type CategoryForm = {
    id: number;
    name: string;
    slug: string;
    description: string | null;
    seo_title: string | null;
    seo_description: string | null;
};

type Props = {
    category?: CategoryForm;
    errors: Partial<Record<string, string>>;
};

/** The category inputs shared by the create dialog and the edit page. */
export function CategoryDetailsFields({ category, errors }: Props) {
    return (
        <>
            <Input label="Name" name="name" required defaultValue={category?.name} error={errors.name} />
            <Input
                label="Slug"
                name="slug"
                defaultValue={category?.slug}
                placeholder="optional"
                description="Leave blank to generate from the name."
                error={errors.slug}
            />
            <InputArea
                label="Description"
                name="description"
                defaultValue={category?.description ?? ''}
                error={errors.description}
            />
        </>
    );
}

export function CategorySeoFields({ category, errors }: Props) {
    return (
        <>
            <Input
                label="SEO title"
                name="seo_title"
                defaultValue={category?.seo_title ?? ''}
                error={errors.seo_title}
            />
            <InputArea
                label="SEO description"
                name="seo_description"
                defaultValue={category?.seo_description ?? ''}
                error={errors.seo_description}
            />
        </>
    );
}
