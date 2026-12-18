import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Badge, SecondaryButton, Field, Input, SubmitButton, Textarea } from '../../components/Form';
import SettingsLayout from '../../layouts/SettingsLayout';
import { SharedProps, User, useShared } from '../../types';

interface Props extends SharedProps {
    user: User;
    two_factor_enabled: boolean;
    two_factor_pending: boolean;
}

const sectionClass = 'rounded-lg border border-line bg-panel p-4 sm:p-6';

export default function SettingsProfile({ user, two_factor_enabled, two_factor_pending }: Props) {
    useShared<Props>();
    const profile = useForm({ name: user.name, bio: user.bio ?? '', avatar_url: user.avatar_url ?? '' });
    const password = useForm({ current_password: '', password: '', password_confirmation: '' });
    const verification = useForm({});
    const deletion = useForm({ password: '', confirmation: '' });

    function sendVerification(event: FormEvent) {
        event.preventDefault();
        verification.post('/email/verification-notification', { preserveScroll: true });
    }

    function deleteAccount(event: FormEvent) {
        event.preventDefault();
        if (!window.confirm('Delete your account permanently? Issued tokens and SSH keys stop working immediately.')) {
            return;
        }
        deletion.delete('/settings/account', { preserveScroll: true });
    }

    function saveProfile(event: FormEvent) {
        event.preventDefault();
        profile.patch('/settings/profile');
    }

    function savePassword(event: FormEvent) {
        event.preventDefault();
        password.put('/settings/password', {
            preserveScroll: true,
            onSuccess: () => password.reset(),
        });
    }

    return (
        <SettingsLayout title="Settings">
            <Head title="Settings" />
            <div className="max-w-2xl space-y-6">
                <section className={sectionClass}>
                    <h2 className="text-base font-semibold">Profile</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">How other people see you across GitFerrum.</p>
                    <form onSubmit={saveProfile} className="space-y-4">
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label="Username">
                                <Input value={user.username} disabled />
                            </Field>
                            <Field label="Email">
                                <Input value={user.email} disabled />
                            </Field>
                        </div>
                        <Field label="Name" error={profile.errors.name}>
                            <Input
                                value={profile.data.name}
                                onChange={(event) => profile.setData('name', event.target.value)}
                                required
                            />
                        </Field>
                        <Field label="Avatar URL" error={profile.errors.avatar_url}>
                            <Input
                                type="url"
                                value={profile.data.avatar_url}
                                onChange={(event) => profile.setData('avatar_url', event.target.value)}
                                placeholder="https://example.com/avatar.png"
                            />
                        </Field>
                        <Field label="Bio" error={profile.errors.bio}>
                            <Textarea
                                rows={3}
                                value={profile.data.bio}
                                onChange={(event) => profile.setData('bio', event.target.value)}
                            />
                        </Field>
                        <SubmitButton type="submit" disabled={profile.processing}>
                            Save profile
                        </SubmitButton>
                    </form>
                </section>

                <section className={sectionClass}>
                    <h2 className="text-base font-semibold">Change password</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">
                        Use at least a few words you have not reused elsewhere.
                    </p>
                    <form onSubmit={savePassword} className="space-y-4">
                        <Field label="Current password" error={password.errors.current_password}>
                            <Input
                                type="password"
                                value={password.data.current_password}
                                onChange={(event) => password.setData('current_password', event.target.value)}
                                autoComplete="current-password"
                                required
                            />
                        </Field>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label="New password" error={password.errors.password}>
                                <Input
                                    type="password"
                                    value={password.data.password}
                                    onChange={(event) => password.setData('password', event.target.value)}
                                    autoComplete="new-password"
                                    required
                                />
                            </Field>
                            <Field label="Confirm new password" error={password.errors.password_confirmation}>
                                <Input
                                    type="password"
                                    value={password.data.password_confirmation}
                                    onChange={(event) => password.setData('password_confirmation', event.target.value)}
                                    autoComplete="new-password"
                                    required
                                />
                            </Field>
                        </div>
                        <SubmitButton type="submit" disabled={password.processing}>
                            Update password
                        </SubmitButton>
                    </form>
                </section>

                <section className={sectionClass}>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h2 className="text-base font-semibold">Two-factor authentication</h2>
                        <Badge tone={two_factor_enabled ? 'ok' : two_factor_pending ? 'warn' : 'neutral'}>
                            {two_factor_enabled ? 'Enabled' : two_factor_pending ? 'Pending' : 'Off'}
                        </Badge>
                    </div>
                    <p className="mt-2 text-sm text-muted">
                        {two_factor_enabled
                            ? 'Signing in asks for a code from your authenticator app.'
                            : two_factor_pending
                              ? 'Setup started — confirm a code to enable it.'
                              : 'Add a second step to your sign-in with an authenticator app.'}
                    </p>
                    <Link
                        href="/settings/two-factor"
                        className="mt-3 inline-flex min-h-9 items-center text-sm font-medium text-accent hover:underline"
                    >
                        Manage two-factor authentication →
                    </Link>
                </section>

                <section className={sectionClass}>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h2 className="text-base font-semibold">Email</h2>
                        <Badge tone={user.email_verified_at ? 'ok' : 'warn'}>
                            {user.email_verified_at ? 'Verified' : 'Not verified'}
                        </Badge>
                    </div>
                    <p className="mt-2 text-sm text-muted">{user.email}</p>
                    {!user.email_verified_at && (
                        <form onSubmit={sendVerification} className="mt-3">
                            <SecondaryButton type="submit" disabled={verification.processing}>
                                Send verification email
                            </SecondaryButton>
                        </form>
                    )}
                </section>

                <section className="rounded-lg border border-danger/40 bg-danger-soft/40 p-4 sm:p-6">
                    <h2 className="text-base font-semibold text-danger">Delete account</h2>
                    <p className="mt-1 mb-4 text-sm text-muted">
                        The account is anonymized and signed out immediately. Issues, pull requests and comments you
                        wrote stay visible as &ldquo;Deleted user&rdquo;. Tokens, SSH keys, stars, watches, follows and
                        memberships are removed. Transfer or delete your repositories and organizations first.
                    </p>
                    <form onSubmit={deleteAccount} className="space-y-4">
                        <Field
                            label="Password"
                            error={deletion.errors.password}
                            hint="Leave blank if you sign in with an OAuth provider and have no password."
                        >
                            <Input
                                type="password"
                                value={deletion.data.password}
                                onChange={(event) => deletion.setData('password', event.target.value)}
                                autoComplete="current-password"
                            />
                        </Field>
                        <Field label="Type your username to confirm" error={deletion.errors.confirmation}>
                            <Input
                                value={deletion.data.confirmation}
                                onChange={(event) => deletion.setData('confirmation', event.target.value)}
                                placeholder={user.username}
                            />
                        </Field>
                        <button
                            type="submit"
                            disabled={deletion.processing}
                            className="inline-flex min-h-10 items-center rounded-md border border-danger/50 bg-panel px-4 text-sm font-medium text-danger transition-colors hover:bg-danger-soft disabled:pointer-events-none disabled:opacity-50"
                        >
                            Delete account
                        </button>
                    </form>
                </section>
            </div>
        </SettingsLayout>
    );
}
