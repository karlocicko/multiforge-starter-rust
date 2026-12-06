import { Button, Input, SensitiveInput } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import { routes } from '@/routes';

type Props = {
    token: string;
    email: string;
};

export default function ResetPassword({ token, email }: Props) {
    return (
        <Form
            action={routes.password.update()}
            method="post"
            transform={(data) => ({ ...data, token, email })}
            resetOnSuccess={['password', 'password_confirmation']}
            className="grid gap-4"
        >
            {({ processing, errors }) => (
                <>
                    <Input
                        label="Email"
                        name="email"
                        type="email"
                        autoComplete="username"
                        defaultValue={email}
                        readOnly
                        error={errors.email}
                    />
                    <SensitiveInput
                        label="Password"
                        name="password"
                        required
                        autoFocus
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

                    <Button type="submit" variant="primary" loading={processing} className="mt-2 w-full justify-center">
                        Reset password
                    </Button>
                </>
            )}
        </Form>
    );
}

ResetPassword.layout = {
    title: 'Reset password',
    description: 'Please enter your new password below',
};
