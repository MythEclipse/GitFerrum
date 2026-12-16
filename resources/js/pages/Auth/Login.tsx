import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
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
        <AppLayout>
            <Head title="Log in" />
            <div className="mx-auto max-w-sm">
                <h1 className="mb-6 text-2xl font-semibold">Log in</h1>
                {errors.email && !errors.password && <Alert>{errors.email}</Alert>}
                <form onSubmit={submit} className="mt-4 space-y-4">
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
                            autoComplete="current-password"
                            required
                        />
                    </Field>
                    <label className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={data.remember}
                            onChange={(event) => setData('remember', event.target.checked)}
                        />
                        Remember me
                    </label>
                    <SubmitButton type="submit" disabled={processing}>
                        Log in
                    </SubmitButton>
                </form>
                <p className="mt-4 text-sm">
                    <Link href="/forgot-password" className="text-[#706f6c] hover:underline dark:text-[#A1A09A]">
                        Forgot your password?
                    </Link>
                </p>
                {social_providers.length > 0 && (
                    <div className="mt-6 space-y-2 border-t border-[#e3e3e0] pt-4 dark:border-[#3E3E3A]">
                        {social_providers.map((provider) => (
                            <a
                                key={provider}
                                href={`/auth/${provider}/redirect`}
                                className="block rounded-md border border-[#e3e3e0] px-3 py-2 text-center text-sm hover:bg-[#f5f5f3] dark:border-[#3E3E3A] dark:hover:bg-[#1f1f1e]"
                            >
                                Continue with {provider.charAt(0).toUpperCase() + provider.slice(1)}
                            </a>
                        ))}
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
