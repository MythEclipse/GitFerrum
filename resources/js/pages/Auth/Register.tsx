import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';

export default function Register() {
    const { data, setData, post, processing, errors } = useForm({
        name: '',
        username: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/register');
    }

    return (
        <AppLayout>
            <Head title="Register" />
            <div className="mx-auto max-w-sm">
                <h1 className="mb-6 text-2xl font-semibold">Create your account</h1>
                <form onSubmit={submit} className="space-y-4">
                    <Field label="Name" error={errors.name}>
                        <Input value={data.name} onChange={(event) => setData('name', event.target.value)} required />
                    </Field>
                    <Field
                        label="Username"
                        error={errors.username}
                        hint="Lowercase letters, numbers, dashes and underscores."
                    >
                        <Input
                            value={data.username}
                            onChange={(event) => setData('username', event.target.value)}
                            autoComplete="username"
                            required
                        />
                    </Field>
                    <Field label="Email" error={errors.email}>
                        <Input
                            type="email"
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
                            autoComplete="email"
                            required
                        />
                    </Field>
                    <Field label="Password" error={errors.password}>
                        <Input
                            type="password"
                            value={data.password}
                            onChange={(event) => setData('password', event.target.value)}
                            autoComplete="new-password"
                            required
                        />
                    </Field>
                    <Field label="Confirm password" error={errors.password_confirmation}>
                        <Input
                            type="password"
                            value={data.password_confirmation}
                            onChange={(event) => setData('password_confirmation', event.target.value)}
                            autoComplete="new-password"
                            required
                        />
                    </Field>
                    <SubmitButton type="submit" disabled={processing}>
                        Register
                    </SubmitButton>
                </form>
                <p className="mt-6 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Already have an account?{' '}
                    <Link href="/login" className="underline">
                        Log in
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
