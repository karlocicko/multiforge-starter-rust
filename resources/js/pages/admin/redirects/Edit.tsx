import { Button, LayerCard, LinkButton } from '@cloudflare/kumo';
import { Form, setLayoutProps } from '@inertiajs/react';

import PageHeader from '@/components/admin/page-header';
import RedirectFields, { type RedirectRow } from '@/components/admin/redirect-fields';
import { routes } from '@/routes';

type Props = {
    redirect: RedirectRow;
};

export default function RedirectEdit({ redirect }: Props) {
    setLayoutProps({
        breadcrumbs: [
            { title: 'Redirects', href: routes.admin.redirects.index() },
            { title: redirect.from_path, href: routes.admin.redirects.edit(redirect.id) },
        ],
    });

    return (
        <div className="mx-auto grid w-full max-w-3xl gap-6">
            <PageHeader title="Edit redirect" description="Map an old path to a new destination." />

            <Form
                action={routes.admin.redirects.update(redirect.id)}
                method="put"
                options={{ preserveScroll: true }}
                className="grid gap-6"
            >
                {({ processing, errors }) => (
                    <>
                        <LayerCard>
                            <LayerCard.Primary className="grid gap-4 px-5 py-4">
                                <RedirectFields redirect={redirect} errors={errors} />
                            </LayerCard.Primary>
                        </LayerCard>

                        <div className="flex gap-2">
                            <Button type="submit" variant="primary" loading={processing}>
                                Update redirect
                            </Button>
                            <LinkButton href={routes.admin.redirects.index()}>Cancel</LinkButton>
                        </div>
                    </>
                )}
            </Form>
        </div>
    );
}
