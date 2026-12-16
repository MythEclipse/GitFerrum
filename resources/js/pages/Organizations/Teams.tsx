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
            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                <Link href={`/organizations/${organization.slug}`} className="hover:underline">
                    {organization.name}
                </Link>{' '}
                / Teams
            </p>
            <h1 className="mt-1 mb-4 text-lg font-medium">Teams</h1>

            {teams.length === 0 ? (
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No teams yet.</p>
            ) : (
                <ul className="divide-y divide-[#e3e3e0] rounded-md border border-[#e3e3e0] bg-white text-sm dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]">
                    {teams.map((team) => (
                        <li key={team.slug} className="px-4 py-2">
                            <div className="flex items-center gap-2">
                                <Link
                                    href={`/organizations/${organization.slug}/teams/${team.slug}`}
                                    className="font-medium hover:underline"
                                >
                                    {team.name}
                                </Link>
                                <span className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                    {team.member_count} {team.member_count === 1 ? 'member' : 'members'}
                                </span>
                            </div>
                            {team.description && (
                                <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">{team.description}</p>
                            )}
                        </li>
                    ))}
                </ul>
            )}

            {can_manage && (
                <form onSubmit={createTeam} className="mt-6 max-w-xl space-y-3">
                    <h2 className="text-base font-medium">New team</h2>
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
