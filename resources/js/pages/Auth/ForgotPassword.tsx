import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';

export default function ForgotPassword() {
    const { data, setData, post, processing, errors } = useForm({
        email: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/forgot-password');
    }

    return (
        <AppLayout>
            <Head title="Forgot password" />
            <div className="mx-auto max-w-sm">
                <h1 className="mb-2 text-2xl font-semibold">Forgot password</h1>
                <p className="mb-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Enter your account email and we will send a reset link that is valid for 60 minutes.
                </p>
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
                    <SubmitButton type="submit" disabled={processing}>
                        Send reset link
                    </SubmitButton>
                </form>
            </div>
        </AppLayout>
    );
}
