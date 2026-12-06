import { Banner, Button } from '@cloudflare/kumo';
import { Form, router, usePage } from '@inertiajs/react';

import { routes } from '@/routes';

export default function VerifyEmail() {
    const { status } = usePage().props;

    return (
        <div className="grid gap-6">
            {status === 'verification-link-sent' ? (
                <Banner text="A new verification link has been sent to the email address you provided during registration." />
            ) : (
                status && <Banner text={status} />
            )}

            <div className="grid gap-3">
                <Form action={routes.verification.send()} method="post">
                    {({ processing }) => (
                        <Button
                            type="submit"
                            variant="secondary"
                            loading={processing}
                            className="w-full justify-center"
                        >
                            Resend verification email
                        </Button>
                    )}
                </Form>
                <Button
                    type="button"
                    variant="ghost"
                    className="w-full justify-center"
                    onClick={() => router.post(routes.logout())}
                >
                    Log out
                </Button>
            </div>
        </div>
    );
}

VerifyEmail.layout = {
    title: 'Verify email',
    description: 'Please verify your email address by clicking on the link we just emailed to you.',
};
