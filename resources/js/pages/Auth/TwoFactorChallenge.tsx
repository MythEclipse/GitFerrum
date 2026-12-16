import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';

export default function TwoFactorChallenge() {
    const { data, setData, post, processing, errors } = useForm({ code: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/two-factor-challenge');
    }

    return (
        <AppLayout>
            <Head title="Two-factor authentication" />
            <div className="mx-auto max-w-sm">
                <h1 className="mb-2 text-2xl font-semibold">Two-factor authentication</h1>
                <p className="mb-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Enter the 6-digit code from your authenticator app, or an unused recovery code.
                </p>
                <form onSubmit={submit} className="space-y-4">
                    <Field label="Code" error={errors.code}>
                        <Input
                            value={data.code}
                            onChange={(event) => setData('code', event.target.value)}
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            required
                        />
                    </Field>
                    <SubmitButton type="submit" disabled={processing}>
                        Verify
                    </SubmitButton>
                </form>
            </div>
        </AppLayout>
    );
}
