import { Banner, Button, Input, Link, Text } from '@cloudflare/kumo';
import { Form, usePage } from '@inertiajs/react';

import { routes } from '@/routes';

export default function ForgotPassword() {
    const { status } = usePage().props;

    return (
        <div className="grid gap-6">
            {status && <Banner variant="default" text={status} />}

            <Form action={routes.password.email()} method="post" className="grid gap-4">
                {({ processing, errors }) => (
                    <>
                        <Input
                            label="Email address"
                            name="email"
                            type="email"
                            required
                            autoFocus
                            autoComplete="off"
                            placeholder="email@example.com"
                            error={errors.email}
                        />

                        <Button type="submit" variant="primary" loading={processing} className="w-full justify-center">
                            Email password reset link
                        </Button>
                    </>
                )}
            </Form>

            <Text variant="secondary" as="p">
                <span className="block text-center">
                    Or, return to <Link href={routes.login()}>log in</Link>
                </span>
            </Text>
        </div>
    );
}

ForgotPassword.layout = {
    title: 'Forgot password',
    description: 'Enter your email to receive a password reset link',
};
