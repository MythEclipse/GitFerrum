import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton } from '../../components/Form';
import AuthLayout from '../../layouts/AuthLayout';
import { SharedProps } from '../../types';

interface Props extends SharedProps {
    token: string;
}

export default function ResetPassword({ token }: Props) {
    const { data, setData, post, processing, errors } = useForm({
        token,
        email: '',
        password: '',
        password_confirmation: '',
    });
    const errorMessages = Object.values(errors).filter((message): message is string => Boolean(message));

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/reset-password');
    }

    return (
        <AuthLayout
            title="Reset password"
            heading="Choose a new password"
            lead="Your reset link is single-use."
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
                        required
                    />
                </Field>
                <Field label="New password" error={errors.password}>
                    <Input
                        type="password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        autoComplete="new-password"
                        required
                    />
                </Field>
                <Field label="Confirm new password" error={errors.password_confirmation}>
                    <Input
                        type="password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                        autoComplete="new-password"
                        required
                    />
                </Field>
                <SubmitButton type="submit" disabled={processing} aria-busy={processing} className="w-full">
                    {processing ? 'Saving…' : 'Reset password'}
                </SubmitButton>
            </form>
        </AuthLayout>
    );
}
