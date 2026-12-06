import { Button, SensitiveInput } from '@cloudflare/kumo';
import { Form } from '@inertiajs/react';

import { routes } from '@/routes';

export default function ConfirmPassword() {
    return (
        <Form action={routes.password.confirm()} method="post" resetOnSuccess={['password']} className="grid gap-4">
            {({ processing, errors }) => (
                <>
                    <SensitiveInput
                        label="Password"
                        name="password"
                        required
                        autoFocus
                        autoComplete="current-password"
                        placeholder="Password"
                        error={errors.password}
                    />

                    <Button type="submit" variant="primary" loading={processing} className="w-full justify-center">
                        Confirm password
                    </Button>
                </>
            )}
        </Form>
    );
}

ConfirmPassword.layout = {
    title: 'Confirm your password',
    description: 'This is a secure area of the application. Please confirm your password before continuing.',
};
