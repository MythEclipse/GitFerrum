import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton } from '../../components/Form';
import AuthLayout from '../../layouts/AuthLayout';

export default function ForgotPassword() {
    const { data, setData, post, processing, errors } = useForm({
        email: '',
    });
    const errorMessages = Object.values(errors).filter((message): message is string => Boolean(message));

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/forgot-password');
    }

    return (
        <AuthLayout
            title="Forgot password"
            heading="Forgot password"
            lead="Enter your account email and we will send a reset link that is valid for 60 minutes."
            footer={
                <Link
                    href="/login"
                    className="inline-flex min-h-10 items-center font-medium text-accent hover:underline"
                >
                    Back to log in
                </Link>
            }
        >
            {errorMessages.length > 0 && (
                <div className="mb-4">
                    <Alert>
                        {errorMessages.length === 1 ? (
                            errorMessages[0]
                        ) : (
                            <ul className="space-y-1">
                                {errorMessages.map((message) => (
                                    <li key={message}>{message}</li>
                                ))}
                            </ul>
                        )}
                    </Alert>
                </div>
            )}
            <form onSubmit={submit} className="space-y-4">
                <Field label="Email" error={errors.email}>
                    <Input
                        type="email"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        autoComplete="email"
                        placeholder="you@example.com"
                        required
                    />
                </Field>
                <SubmitButton type="submit" disabled={processing} aria-busy={processing} className="w-full">
                    {processing ? 'Sending…' : 'Send reset link'}
                </SubmitButton>
            </form>
        </AuthLayout>
    );
}
