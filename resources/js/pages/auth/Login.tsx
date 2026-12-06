import { Banner, Button, Checkbox, Input, Link, SensitiveInput, Text } from '@cloudflare/kumo';
import { Form, usePage } from '@inertiajs/react';

import { routes } from '@/routes';

type Props = {
    canResetPassword: boolean;
    canRegister: boolean;
};

export default function Login({ canResetPassword, canRegister }: Props) {
    const { status } = usePage().props;

    return (
        <div className="grid gap-6">
            {status && <Banner variant="default" text={status} />}

            <Form action={routes.login()} method="post" resetOnSuccess={['password']} className="grid gap-4">
                {({ processing, errors }) => (
                    <>
                        <Input
                            label="Email address"
                            name="email"
                            type="email"
                            required
                            autoFocus
                            autoComplete="email"
                            placeholder="email@example.com"
                            error={errors.email}
                        />

                        <div className="grid gap-1.5">
                            <SensitiveInput
                                label="Password"
                                name="password"
                                required
                                autoComplete="current-password"
                                placeholder="Password"
                                error={errors.password}
                            />
                            {canResetPassword && (
                                <Link href={routes.password.request()} className="justify-self-end text-sm">
                                    Forgot your password?
                                </Link>
                            )}
                        </div>

                        <Checkbox name="remember" label="Remember me" />

                        <Button
                            type="submit"
                            variant="primary"
                            loading={processing}
                            className="mt-2 w-full justify-center"
                        >
                            Log in
                        </Button>
                    </>
                )}
            </Form>

            {canRegister && (
                <Text variant="secondary" as="p">
                    <span className="block text-center">
                        Need to set up the site? <Link href={routes.register()}>Create admin account</Link>
                    </span>
                </Text>
            )}
        </div>
    );
}

Login.layout = {
    title: 'Log in to your account',
    description: 'Enter your email and password below to log in',
};
