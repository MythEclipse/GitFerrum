import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Input, SubmitButton } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { OrganizationRow, SharedProps, TeamRow } from '../../types';

interface Props extends SharedProps {
    organization: OrganizationRow;
    teams: TeamRow[];
    can_manage: boolean;
}

export default function OrganizationTeams({ organization, teams, can_manage }: Props) {
    const form = useForm({ name: '', description: '' });

    function createTeam(event: FormEvent) {
        event.preventDefault();
        form.post(`/organizations/${organization.slug}/teams`);
    }

    return (
        <AppLayout>
            <Head title={`Teams · ${organization.name}`} />
            <nav aria-label="Breadcrumb" className="mb-3 flex flex-wrap items-center gap-1.5 text-sm text-muted">
                <Link href={`/organizations/${organization.slug}`} className="hover:text-ink hover:underline">
                    {organization.name}
                </Link>
                <span className="text-faint">/</span>
                <span className="text-ink">Teams</span>
            </nav>
            <h1 className="mb-6 text-2xl font-semibold">Teams</h1>

            {teams.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No teams yet.
                </p>
            ) : (
                <ul className="divide-y divide-line overflow-hidden rounded-lg border border-line bg-panel text-sm">
                    {teams.map((team) => (
                        <li key={team.slug} className="px-4 py-3 transition-colors hover:bg-sunken/60">
                            <div className="flex flex-wrap items-center gap-2">
                                <Link
                                    href={`/organizations/${organization.slug}/teams/${team.slug}`}
                                    className="font-medium text-ink hover:text-accent hover:underline"
                                >
                                    {team.name}
                                </Link>
                                <span className="text-xs text-muted">
                                    {team.member_count} {team.member_count === 1 ? 'member' : 'members'}
                                </span>
                            </div>
                            {team.description && <p className="mt-0.5 text-xs text-muted">{team.description}</p>}
                        </li>
                    ))}
                </ul>
            )}

            {can_manage && (
                <form
                    onSubmit={createTeam}
                    className="mt-6 max-w-xl space-y-4 rounded-lg border border-line bg-panel p-4 sm:p-5"
                >
                    <h2 className="text-base font-semibold">New team</h2>
                    <Field label="Name" error={form.errors.name}>
                        <Input
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            placeholder="Core Team"
                        />
                    </Field>
                    <Field label="Description" error={form.errors.description}>
                        <Input
                            value={form.data.description}
                            onChange={(event) => form.setData('description', event.target.value)}
                        />
                    </Field>
                    <SubmitButton disabled={form.processing}>Create team</SubmitButton>
                </form>
            )}
        </AppLayout>
    );
}
