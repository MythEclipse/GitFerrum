import { actions } from '../../support/actions';
import { Head, Link } from '@inertiajs/react';

import { ActionButton, Avatar, Card, PageHeader, buttonClass } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, WikiPageView, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    page: WikiPageView;
    can_write: boolean;
    can_admin: boolean;
}

export default function WikiShow({ repository, owner, page, can_write }: Props) {
    const { auth } = useShared();
    const base = `/${owner.username}/${repository.name}`;

    function remove() {
        if (confirm(`Delete the wiki page "${page.title}"?`)) {
            return actions.delete(`${base}/wiki/${page.slug}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout wide>
            <Head title={`${page.title} · Wiki · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="wiki" canAdmin={auth.user?.is_admin} />

            <PageHeader
                eyebrow="Wiki"
                title={page.title}
                description={
                    <span className="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <Avatar
                            name={page.author.name || page.author.username}
                            src={page.author.avatar_url}
                            size="sm"
                        />
                        <span>
                            Last edited by <span className="font-medium text-ink">{page.author.username}</span> on{' '}
                            <span className="gf-tabular">{page.updated_at.slice(0, 10)}</span>
                        </span>
                    </span>
                }
                actions={
                    <>
                        <Link href={`${base}/wiki`} className={buttonClass('secondary')}>
                            All pages
                        </Link>
                        {can_write && (
                            <>
                                <Link href={`${base}/wiki/${page.slug}/edit`} className={buttonClass('secondary')}>
                                    Edit
                                </Link>
                                <ActionButton type="button" onClick={remove} className={buttonClass('danger', 'sm')}>
                                    Delete
                                </ActionButton>
                            </>
                        )}
                    </>
                }
            />

            <Card className="p-4 sm:p-6">
                <div className="md max-w-none" dangerouslySetInnerHTML={{ __html: page.body_html }} />
            </Card>
        </AppLayout>
    );
}
