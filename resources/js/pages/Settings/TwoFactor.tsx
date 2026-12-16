import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SecondaryButton, SubmitButton } from '../../components/Form';
import SettingsLayout from '../../layouts/SettingsLayout';
import { SharedProps } from '../../types';

interface Props extends SharedProps {
    enabled: boolean;
    pending_secret: string | null;
    otpauth_url: string | null;
    recovery_codes: string[];
}

export default function SettingsTwoFactor({ enabled, pending_secret, otpauth_url, recovery_codes }: Props) {
    const start = useForm({});
    const confirmCode = useForm({ code: '' });
    const disable = useForm({ current_password: '' });

    function begin(event: FormEvent) {
        event.preventDefault();
        start.post('/settings/two-factor', { preserveScroll: true });
    }

    function confirm(event: FormEvent) {
        event.preventDefault();
        confirmCode.post('/settings/two-factor/confirm', { preserveScroll: true });
    }

    function turnOff(event: FormEvent) {
        event.preventDefault();
        disable.delete('/settings/two-factor', { preserveScroll: true });
    }

    return (
        <SettingsLayout title="Two-factor authentication">
            <Head title="Two-factor authentication" />
            <div className="max-w-lg space-y-4">
                <h1 className="text-lg font-medium">Two-factor authentication</h1>
                {enabled && recovery_codes.length > 0 && (
                    <div className="rounded-md border border-amber-300 bg-amber-50 p-3 text-sm dark:border-amber-700 dark:bg-amber-950">
                        <p className="mb-2 font-medium">Save these recovery codes now — they are shown only once:</p>
                        <ul className="grid grid-cols-2 gap-1 font-mono text-xs">
                            {recovery_codes.map((code) => (
                                <li key={code}>{code}</li>
                            ))}
                        </ul>
                    </div>
                )}
                {enabled ? (
                    <>
                        <p className="text-sm text-emerald-700 dark:text-emerald-400">
                            Two-factor authentication is enabled. Signing in asks for a code from your authenticator
                            app.
                        </p>
                        <form onSubmit={turnOff} className="space-y-3">
                            <Field label="Confirm your password to disable it" error={disable.errors.current_password}>
                                <Input
                                    type="password"
                                    value={disable.data.current_password}
                                    onChange={(event) => disable.setData('current_password', event.target.value)}
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <SecondaryButton type="submit" disabled={disable.processing}>
                                Disable two-factor authentication
                            </SecondaryButton>
                        </form>
                    </>
                ) : pending_secret ? (
                    <>
                        <p className="text-sm">
                            Add this secret to your authenticator app (or open the otpauth link), then confirm a 6-digit
                            code.
                        </p>
                        <p className="font-mono text-sm break-all">{pending_secret}</p>
                        {otpauth_url && (
                            <p className="font-mono text-xs break-all text-[#706f6c] dark:text-[#A1A09A]">
                                {otpauth_url}
                            </p>
                        )}
                        <form onSubmit={confirm} className="space-y-3">
                            <Field label="Code" error={confirmCode.errors.code}>
                                <Input
                                    value={confirmCode.data.code}
                                    onChange={(event) => confirmCode.setData('code', event.target.value)}
                                    inputMode="numeric"
                                    autoComplete="one-time-code"
                                    required
                                />
                            </Field>
                            <SubmitButton type="submit" disabled={confirmCode.processing}>
                                Confirm and enable
                            </SubmitButton>
                        </form>
                    </>
                ) : (
                    <form onSubmit={begin}>
                        <SubmitButton type="submit" disabled={start.processing}>
                            Set up two-factor authentication
                        </SubmitButton>
                    </form>
                )}
            </div>
        </SettingsLayout>
    );
}
