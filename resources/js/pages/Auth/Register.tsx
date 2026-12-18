import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AuthLayout from '../../layouts/AuthLayout';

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
        <AuthLayout
            title="Register"
            heading="Create your account"
            lead="Pick a username — it becomes the namespace for your repositories."
            footer={
                <>
                    Already have an account?{' '}
                    <Link href="/login" className="font-medium text-accent hover:underline">
                        Log in
                    </Link>
                </>
            }
        >
            <form onSubmit={submit} className="space-y-4">
                <div className="grid gap-4 sm:grid-cols-2">
                    <Field label="Name" error={errors.name}>
                        <Input
                            value={data.name}
                            onChange={(event) => setData('name', event.target.value)}
                            autoComplete="name"
                            required
                        />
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
                </div>
                <Field label="Email" error={errors.email}>
                    <Input
                        type="email"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        autoComplete="email"
                        required
                    />
                </Field>
                <div className="grid gap-4 sm:grid-cols-2">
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
                </div>
                <SubmitButton type="submit" disabled={processing} className="w-full">
                    {processing ? 'Creating account…' : 'Create account'}
                </SubmitButton>
            </form>
        </AuthLayout>
    );
}
