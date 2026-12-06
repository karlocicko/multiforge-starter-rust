import { Banner, Button, Input, LayerCard } from '@cloudflare/kumo';
import { Form, Link, usePage } from '@inertiajs/react';

import SectionHeading from '@/components/section-heading';
import { routes } from '@/routes';

type Props = {
    mustVerifyEmail: boolean;
};

export default function Profile({ mustVerifyEmail }: Props) {
    const { auth, status } = usePage().props;

    return (
        <LayerCard>
            <LayerCard.Primary className="grid gap-6 px-5 py-4">
                <SectionHeading title="Profile information" description="Update your name and email address" />

                <Form
                    action={routes.settings.profile()}
                    method="patch"
                    options={{ preserveScroll: true }}
                    className="grid gap-4"
                >
                    {({ processing, errors }) => (
                        <>
                            <Input
                                label="Name"
                                name="name"
                                defaultValue={auth.user?.name}
                                required
                                autoComplete="name"
                                error={errors.name}
                            />
                            <Input
                                label="Email address"
                                name="email"
                                type="email"
                                defaultValue={auth.user?.email}
                                required
                                autoComplete="username"
                                error={errors.email}
                            />

                            {mustVerifyEmail && (
                                <Banner
                                    variant="alert"
                                    text={
                                        status === 'verification-link-sent'
                                            ? 'A new verification link has been sent to your email address.'
                                            : 'Your email address is unverified.'
                                    }
                                    action={
                                        <Link
                                            href={routes.verification.send()}
                                            method="post"
                                            as="button"
                                            className="text-sm font-medium underline"
                                        >
                                            Resend verification email
                                        </Link>
                                    }
                                />
                            )}

                            <div>
                                <Button type="submit" variant="primary" loading={processing}>
                                    Save
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </LayerCard.Primary>
        </LayerCard>
    );
}

Profile.layout = {
    breadcrumbs: [{ title: 'Profile settings', href: routes.settings.profile() }],
};
