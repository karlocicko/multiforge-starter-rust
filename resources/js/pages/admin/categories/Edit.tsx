import { Button, LayerCard, LinkButton } from '@cloudflare/kumo';
import { Form, setLayoutProps } from '@inertiajs/react';

import { type CategoryForm, CategoryDetailsFields, CategorySeoFields } from '@/components/admin/category-fields';
import PageHeader from '@/components/admin/page-header';
import SectionHeading from '@/components/section-heading';
import { routes } from '@/routes';

type Props = {
    category: CategoryForm;
};

export default function CategoryEdit({ category }: Props) {
    setLayoutProps({
        breadcrumbs: [
            { title: 'Categories', href: routes.admin.categories.index() },
            { title: category.name, href: routes.admin.categories.edit(category.id) },
        ],
    });

    return (
        <div className="mx-auto grid w-full max-w-3xl gap-6">
            <PageHeader title="Edit category" description="Name, slug, and SEO metadata for this category." />

            <Form
                action={routes.admin.categories.update(category.id)}
                method="put"
                options={{ preserveScroll: true }}
                className="grid gap-6"
            >
                {({ processing, errors }) => (
                    <>
                        <LayerCard>
                            <LayerCard.Primary className="grid gap-4 px-5 py-4">
                                <SectionHeading title="Details" description="How this category appears in the blog." />
                                <CategoryDetailsFields category={category} errors={errors} />
                            </LayerCard.Primary>
                        </LayerCard>

                        <LayerCard>
                            <LayerCard.Primary className="grid gap-4 px-5 py-4">
                                <SectionHeading title="SEO" description="Optional overrides for search results." />
                                <CategorySeoFields category={category} errors={errors} />
                            </LayerCard.Primary>
                        </LayerCard>

                        <div className="flex gap-2">
                            <Button type="submit" variant="primary" loading={processing}>
                                Update category
                            </Button>
                            <LinkButton href={routes.admin.categories.index()}>Cancel</LinkButton>
                        </div>
                    </>
                )}
            </Form>
        </div>
    );
}
