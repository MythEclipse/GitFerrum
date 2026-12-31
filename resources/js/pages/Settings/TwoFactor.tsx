import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Alert, Badge, Card, Field, Input, SecondaryButton, SubmitButton } from '../../components/Form';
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
                    <Card className="border-warn/40 bg-warn-soft p-4 text-sm">
                        <p className="mb-2 font-medium text-warn">
                            Save these recovery codes now — they are shown only once.
                        </p>
                        <ul className="grid grid-cols-2 gap-1 font-mono text-xs text-ink sm:grid-cols-4">
                            {recovery_codes.map((code) => (
                                <li
                                    key={code}
                                    className="rounded-sm border border-line bg-panel px-2 py-1 text-center gf-tabular"
                                >
                                    {code}
                                </li>
                            ))}
                        </ul>
                    </Card>
                )}

                {enabled ? (
                    <Card className="p-4 sm:p-5">
                        <Alert tone="success">
                            Two-factor authentication is enabled. Signing in asks for a code from your authenticator
                            app.
                        </Alert>
                        <form onSubmit={turnOff} className="mt-4 space-y-4" aria-busy={disable.processing}>
                            <Field label="Confirm your password to disable it" error={disable.errors.current_password}>
                                <Input
                                    type="password"
                                    value={disable.data.current_password}
                                    onChange={(event) => disable.setData('current_password', event.target.value)}
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <SecondaryButton type="submit" disabled={disable.processing} aria-busy={disable.processing}>
                                Disable two-factor authentication
                            </SecondaryButton>
                        </form>
                    </Card>
                ) : pending_secret ? (
                    <Card className="space-y-4 p-4 sm:p-5">
                        <h2 className="gf-section-title">Set up your authenticator</h2>
                        <ol className="list-decimal space-y-1.5 pl-5 text-sm text-muted">
                            <li>Add the secret below to your authenticator app, or open the otpauth link.</li>
                            <li>
                                Enter the 6-digit code from the app to confirm and enable two-factor authentication.
                            </li>
                        </ol>
                        <div className="rounded-md border border-line bg-code-bg p-3">
                            <p className="gf-eyebrow mb-1">Secret</p>
                            <p className="font-mono text-sm break-all text-ink">{pending_secret}</p>
                        </div>
                        {otpauth_url && (
                            <div className="rounded-md border border-line bg-code-bg p-3">
                                <p className="gf-eyebrow mb-1">otpauth link</p>
                                <p className="font-mono text-xs break-all text-muted">{otpauth_url}</p>
                            </div>
                        )}
                        <form onSubmit={confirm} className="space-y-4" aria-busy={confirmCode.processing}>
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
                            <SubmitButton
                                type="submit"
                                disabled={confirmCode.processing}
                                aria-busy={confirmCode.processing}
                            >
                                Confirm and enable
                            </SubmitButton>
                        </form>
                    </Card>
                ) : (
                    <Card className="p-4 sm:p-5">
                        <h2 className="gf-section-title">Authenticator app</h2>
                        <p className="mt-1 mb-4 text-sm text-muted">
                            Start setup to generate a secret for your authenticator app.
                        </p>
                        <form onSubmit={begin} aria-busy={start.processing}>
                            <SubmitButton type="submit" disabled={start.processing} aria-busy={start.processing}>
                                Set up two-factor authentication
                            </SubmitButton>
                        </form>
                    </Card>
                )}
            </div>
        </SettingsLayout>
    );
}
