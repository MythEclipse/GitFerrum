import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { SecondaryButton, Field, Input, SubmitButton, Textarea } from '../../components/Form';
import SettingsLayout from '../../layouts/SettingsLayout';
import { SharedProps, User, useShared } from '../../types';

interface Props extends SharedProps {
    user: User;
    two_factor_enabled: boolean;
    two_factor_pending: boolean;
}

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
            <div className="space-y-10">
                <section>
                    <h2 className="mb-3 text-lg font-medium">Profile</h2>
                    <form onSubmit={saveProfile} className="max-w-lg space-y-4">
                        <Field label="Username">
                            <Input value={user.username} disabled />
                        </Field>
                        <Field label="Email">
                            <Input value={user.email} disabled />
                        </Field>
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

                <section>
                    <h2 className="mb-3 text-lg font-medium">Change password</h2>
                    <form onSubmit={savePassword} className="max-w-lg space-y-4">
                        <Field label="Current password" error={password.errors.current_password}>
                            <Input
                                type="password"
                                value={password.data.current_password}
                                onChange={(event) => password.setData('current_password', event.target.value)}
                                autoComplete="current-password"
                                required
                            />
                        </Field>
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
                        <SubmitButton type="submit" disabled={password.processing}>
                            Update password
                        </SubmitButton>
                    </form>
                </section>

                <section>
                    <h2 className="mb-3 text-lg font-medium">Two-factor authentication</h2>
                    <p className="mb-2 text-sm">
                        {two_factor_enabled
                            ? 'Enabled: signing in asks for a code from your authenticator app.'
                            : two_factor_pending
                              ? 'Setup started: confirm a code to enable it.'
                              : 'Not enabled.'}{' '}
                        <Link href="/settings/two-factor" className="underline">
                            Manage
                        </Link>
                    </p>
                </section>

                <section>
                    <h2 className="mb-3 text-lg font-medium">Email</h2>
                    <p className="mb-3 text-sm">
                        {user.email}{' '}
                        {user.email_verified_at ? (
                            <span className="text-emerald-700 dark:text-emerald-400">verified</span>
                        ) : (
                            <span className="text-amber-700 dark:text-amber-400">not verified yet</span>
                        )}
                    </p>
                    {!user.email_verified_at && (
                        <form onSubmit={sendVerification}>
                            <SecondaryButton type="submit" disabled={verification.processing}>
                                Send verification email
                            </SecondaryButton>
                        </form>
                    )}
                </section>
                <section className="rounded-md border border-red-300 p-4 dark:border-red-900">
                    <h2 className="mb-2 text-lg font-medium text-red-700 dark:text-red-300">Delete account</h2>
                    <p className="mb-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        The account is anonymized and signed out immediately. Issues, pull requests and comments you
                        wrote stay visible as &ldquo;Deleted user&rdquo;. Tokens, SSH keys, stars, watches, follows and
                        memberships are removed. Transfer or delete your repositories and organizations first.
                    </p>
                    <form onSubmit={deleteAccount} className="max-w-xl space-y-4">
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
                        <SecondaryButton type="submit" disabled={deletion.processing}>
                            Delete account
                        </SecondaryButton>
                    </form>
                </section>
            </div>
        </SettingsLayout>
    );
}
