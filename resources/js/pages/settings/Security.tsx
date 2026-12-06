import { Button, LayerCard, SensitiveInput } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import SectionHeading from '@/components/section-heading';
import { routes } from '@/routes';

export default function Security() {
    return (
        <LayerCard>
            <LayerCard.Primary className="grid gap-6 px-5 py-4">
                <SectionHeading
                    title="Update password"
                    description="Ensure your account is using a long, random password to stay secure"
                />

                <Form
                    action={routes.settings.password()}
                    method="put"
                    options={{ preserveScroll: true }}
                    resetOnError={['password', 'password_confirmation', 'current_password']}
                    resetOnSuccess
                    className="grid gap-4"
                >
                    {({ processing, errors }) => (
                        <>
                            <SensitiveInput
                                label="Current password"
                                name="current_password"
                                autoComplete="current-password"
                                error={errors.current_password}
                            />
                            <SensitiveInput
                                label="New password"
                                name="password"
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            <SensitiveInput
                                label="Confirm password"
                                name="password_confirmation"
                                autoComplete="new-password"
                                error={errors.password_confirmation}
                            />

                            <div>
                                <Button type="submit" variant="primary" loading={processing}>
                                    Save password
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </LayerCard.Primary>
        </LayerCard>
    );
}

Security.layout = {
    breadcrumbs: [{ title: 'Security settings', href: routes.settings.security() }],
};
