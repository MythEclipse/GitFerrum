import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton } from '../../components/Form';
import AuthLayout from '../../layouts/AuthLayout';

export default function TwoFactorChallenge() {
    const { data, setData, post, processing, errors } = useForm({ code: '' });
    const errorMessages = Object.values(errors).filter((message): message is string => Boolean(message));

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/two-factor-challenge');
    }

    return (
        <AuthLayout
            title="Two-factor authentication"
            heading="Two-factor authentication"
            lead="Enter the 6-digit code from your authenticator app, or an unused recovery code."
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
                <Field label="Code" error={errors.code}>
                    <Input
                        value={data.code}
                        onChange={(event) => setData('code', event.target.value)}
                        inputMode="numeric"
                        autoComplete="one-time-code"
                        autoFocus
                        placeholder="123456"
                        className="text-center font-mono text-lg tracking-[0.3em]"
                        required
                    />
                </Field>
                <SubmitButton type="submit" disabled={processing} aria-busy={processing} className="w-full">
                    {processing ? 'Verifying…' : 'Verify'}
                </SubmitButton>
            </form>
        </AuthLayout>
    );
}
