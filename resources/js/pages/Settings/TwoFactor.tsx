import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Badge, Field, Input, SecondaryButton, SubmitButton } from '../../components/Form';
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
            <div className="max-w-2xl space-y-6">
                <div className="flex flex-wrap items-center gap-2">
                    <Badge tone={enabled ? 'ok' : pending_secret ? 'warn' : 'neutral'}>
                        {enabled ? 'Enabled' : pending_secret ? 'Setup in progress' : 'Off'}
                    </Badge>
                    <span className="text-sm text-muted">
                        A 6-digit code from your authenticator app is asked for at every sign-in.
                    </span>
                </div>

                {enabled && recovery_codes.length > 0 && (
                    <section className="rounded-lg border border-warn/40 bg-warn-soft p-4 text-sm">
                        <p className="mb-2 font-medium text-warn">
                            Save these recovery codes now — they are shown only once.
                        </p>
                        <ul className="grid grid-cols-2 gap-1 font-mono text-xs text-ink sm:grid-cols-4">
                            {recovery_codes.map((code) => (
                                <li key={code} className="rounded bg-panel/60 px-2 py-1 text-center">
                                    {code}
                                </li>
                            ))}
                        </ul>
                    </section>
                )}

                {enabled ? (
                    <section className="rounded-lg border border-line bg-panel p-4 sm:p-5">
                        <p className="mb-4 text-sm text-ok">
                            Two-factor authentication is enabled. Signing in asks for a code from your authenticator
                            app.
                        </p>
                        <form onSubmit={turnOff} className="space-y-4">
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
                    </section>
                ) : pending_secret ? (
                    <section className="space-y-4 rounded-lg border border-line bg-panel p-4 sm:p-5">
                        <p className="text-sm text-muted">
                            Add this secret to your authenticator app (or open the otpauth link), then confirm a 6-digit
                            code.
                        </p>
                        <div className="rounded-md border border-line bg-sunken p-3">
                            <p className="mb-1 text-xs font-medium text-faint uppercase">Secret</p>
                            <p className="font-mono text-sm break-all text-ink">{pending_secret}</p>
                        </div>
                        {otpauth_url && <p className="font-mono text-xs break-all text-muted">{otpauth_url}</p>}
                        <form onSubmit={confirm} className="space-y-4">
                            <Field label="Code" error={confirmCode.errors.code}>
                                <Input
                                    value={confirmCode.data.code}
                                    onChange={(event) => confirmCode.setData('code', event.target.value)}
                                    inputMode="numeric"
                                    autoComplete="one-time-code"
                                    className="max-w-48 font-mono tracking-[0.25em]"
                                    required
                                />
                            </Field>
                            <SubmitButton type="submit" disabled={confirmCode.processing}>
                                Confirm and enable
                            </SubmitButton>
                        </form>
                    </section>
                ) : (
                    <section className="rounded-lg border border-line bg-panel p-4 sm:p-5">
                        <p className="mb-4 text-sm text-muted">
                            Start setup to generate a secret for your authenticator app.
                        </p>
                        <form onSubmit={begin}>
                            <SubmitButton type="submit" disabled={start.processing}>
                                Set up two-factor authentication
                            </SubmitButton>
                        </form>
                    </section>
                )}
            </div>
        </SettingsLayout>
    );
}
