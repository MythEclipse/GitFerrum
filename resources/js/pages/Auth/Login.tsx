import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton } from '../../components/Form';
import AuthLayout from '../../layouts/AuthLayout';
import { SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    social_providers: string[];
}

export default function Login() {
    const { social_providers } = useShared<Props>();
    const { data, setData, post, processing, errors } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/login');
    }

    return (
        <AuthLayout
            title="Log in"
            heading="Log in"
            lead="Use your account email and password to continue."
            footer={
                <>
                    New to GitFerrum?{' '}
                    <Link href="/register" className="font-medium text-accent hover:underline">
                        Create an account
                    </Link>
                </>
            }
        >
            {errors.email && !errors.password && (
                <div className="mb-4">
                    <Alert>{errors.email}</Alert>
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
                <Field label="Password" error={errors.password}>
                    <Input
                        type="password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        autoComplete="current-password"
                        required
                    />
                </Field>
                <div className="flex items-center justify-between gap-3">
                    <label className="flex items-center gap-2 text-sm text-muted">
                        <input
                            type="checkbox"
                            className="size-4 accent-accent"
                            checked={data.remember}
                            onChange={(event) => setData('remember', event.target.checked)}
                        />
                        Remember me
                    </label>
                    <Link href="/forgot-password" className="text-sm text-muted hover:text-ink hover:underline">
                        Forgot password?
                    </Link>
                </div>
                <SubmitButton type="submit" disabled={processing} className="w-full">
                    {processing ? 'Logging in…' : 'Log in'}
                </SubmitButton>
            </form>
            {social_providers.length > 0 && (
                <div className="mt-6 space-y-2 border-t border-line pt-5">
                    <p className="text-center text-xs text-faint">or continue with</p>
                    {social_providers.map((provider) => (
                        <a
                            key={provider}
                            href={`/auth/${provider}/redirect`}
                            className="flex min-h-10 items-center justify-center rounded-md border border-line bg-panel px-3 py-2 text-center text-sm font-medium transition-colors hover:border-line-strong hover:bg-sunken"
                        >
                            Continue with {provider.charAt(0).toUpperCase() + provider.slice(1)}
                        </a>
                    ))}
                </div>
            )}
        </AuthLayout>
    );
}
