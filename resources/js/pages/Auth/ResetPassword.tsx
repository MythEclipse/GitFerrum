import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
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

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/reset-password');
    }

    return (
        <AppLayout>
            <Head title="Reset password" />
            <div className="mx-auto max-w-sm">
                <h1 className="mb-2 text-2xl font-semibold">Choose a new password</h1>
                {errors.email && <p className="mb-3 text-sm text-red-600">{errors.email}</p>}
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
                    <Field label="Confirm new password">
                        <Input
                            type="password"
                            value={data.password_confirmation}
                            onChange={(event) => setData('password_confirmation', event.target.value)}
                            autoComplete="new-password"
                            required
                        />
                    </Field>
                    <SubmitButton type="submit" disabled={processing}>
                        Reset password
                    </SubmitButton>
                </form>
            </div>
        </AppLayout>
    );
}
