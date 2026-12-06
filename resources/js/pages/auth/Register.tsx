import { Button, Input, Link, SensitiveInput, Text } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import { routes } from '@/routes';

export default function Register() {
    return (
        <div className="grid gap-6">
            <Form
                action={routes.register()}
                method="post"
                resetOnSuccess={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ processing, errors }) => (
                    <>
                        <Input
                            label="Name"
                            name="name"
                            required
                            autoFocus
                            autoComplete="name"
                            placeholder="Full name"
                            error={errors.name}
                        />
                        <Input
                            label="Email address"
                            name="email"
                            type="email"
                            required
                            autoComplete="email"
                            placeholder="email@example.com"
                            error={errors.email}
                        />
                        <SensitiveInput
                            label="Password"
                            name="password"
                            required
                            autoComplete="new-password"
                            placeholder="Password"
                            error={errors.password}
                        />
                        <SensitiveInput
                            label="Confirm password"
                            name="password_confirmation"
                            required
                            autoComplete="new-password"
                            placeholder="Confirm password"
                            error={errors.password_confirmation}
                        />

                        <Button
                            type="submit"
                            variant="primary"
                            loading={processing}
                            className="mt-2 w-full justify-center"
                        >
                            Create admin account
                        </Button>
                    </>
                )}
            </Form>

            <Text variant="secondary" as="p">
                <span className="block text-center">
                    Already have an account? <Link href={routes.login()}>Log in</Link>
                </span>
            </Text>
        </div>
    );
}

Register.layout = {
    title: 'Create the admin account',
    description: 'The first account manages the site. Registration closes afterward.',
};
