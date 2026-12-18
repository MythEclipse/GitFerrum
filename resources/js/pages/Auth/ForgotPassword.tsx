import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AuthLayout from '../../layouts/AuthLayout';

export default function ForgotPassword() {
    const { data, setData, post, processing, errors } = useForm({
        email: '',
    });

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
                <Link href="/login" className="font-medium text-accent hover:underline">
                    Back to log in
                </Link>
            }
        >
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
                <SubmitButton type="submit" disabled={processing} className="w-full">
                    {processing ? 'Sending…' : 'Send reset link'}
                </SubmitButton>
            </form>
        </AuthLayout>
    );
}
