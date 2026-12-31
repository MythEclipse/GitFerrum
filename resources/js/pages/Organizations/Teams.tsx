import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Avatar, Card, EmptyState, Field, Input, PageHeader, SubmitButton } from '../../components/Form';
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
            <PageHeader eyebrow={organization.name} title="Teams" />

            {teams.length === 0 ? (
                <EmptyState
                    title="No teams yet"
                    description="Group organization members and grant repository access as a team."
                />
            ) : (
                <ul className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {teams.map((team) => (
                        <li key={team.slug}>
                            <Card hover className="h-full p-4">
                                <div className="flex items-start gap-3">
                                    <Avatar name={team.name} size="md" />
                                    <div className="min-w-0">
                                        <Link
                                            href={`/organizations/${organization.slug}/teams/${team.slug}`}
                                            className="font-medium text-ink hover:text-accent hover:underline"
                                        >
                                            {team.name}
                                        </Link>
                                        <p className="text-xs text-muted gf-tabular">
                                            {team.member_count} {team.member_count === 1 ? 'member' : 'members'}
                                        </p>
                                        {team.description && (
                                            <p className="mt-1 text-xs text-muted">{team.description}</p>
                                        )}
                                    </div>
                                </div>
                            </Card>
                        </li>
                    ))}
                </ul>
            )}

            {can_manage && (
                <Card className="mt-6 max-w-xl p-4 sm:p-5">
                    <h2 className="gf-section-title mb-4">New team</h2>
                    <form onSubmit={createTeam} className="space-y-4" aria-busy={form.processing}>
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
                        <SubmitButton type="submit" disabled={form.processing} aria-busy={form.processing}>
                            Create team
                        </SubmitButton>
                    </form>
                </Card>
            )}
        </AppLayout>
    );
}
