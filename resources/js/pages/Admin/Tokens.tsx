import { actions } from '../../support/actions';
import { Head } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import { ActionButton, EmptyState, PageHeader, buttonClass } from '../../components/Form';
import AppLayout from '../../layouts/AppLayout';
import { AdminTokenRow, SharedProps, formatDateTime } from '../../types';

interface Props extends SharedProps {
    tokens: AdminTokenRow[];
}

export default function AdminTokens({ tokens }: Props) {
    function revoke(token: AdminTokenRow) {
        if (confirm(`Revoke token ${token.name} of ${token.user}?`)) {
            return actions.delete(`/admin/tokens/${token.id}`);
        }
    }

    return (
        <AppLayout wide>
            <Head title="Admin tokens" />
            <PageHeader eyebrow="Site administration" title="Administration" />
            <AdminNav active="tokens" />

            {tokens.length === 0 ? (
                <EmptyState
                    title="No personal access tokens issued"
                    description="Tokens created by users will appear here."
                />
            ) : (
                <div className="gf-card overflow-x-auto">
                    <table className="gf-table whitespace-nowrap">
                        <thead>
                            <tr>
                                <th scope="col">User</th>
                                <th scope="col">Token</th>
                                <th scope="col">Prefix</th>
                                <th scope="col">Last used</th>
                                <th scope="col">Expires</th>
                                <th scope="col">Created</th>
                                <th scope="col">
                                    <span className="sr-only">Actions</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {tokens.map((token) => (
                                <tr key={token.id}>
                                    <td className="font-medium">{token.user}</td>
                                    <td>{token.name}</td>
                                    <td>
                                        <code className="rounded-sm border border-line bg-code-bg px-1.5 py-0.5 font-mono text-xs text-ink">
                                            {token.token_prefix}…
                                        </code>
                                    </td>
                                    <td className="text-xs text-muted gf-tabular">
                                        {token.last_used_at ? formatDateTime(token.last_used_at) : 'never'}
                                    </td>
                                    <td className="text-xs text-muted gf-tabular">
                                        {token.expires_at ? formatDateTime(token.expires_at) : 'never'}
                                    </td>
                                    <td className="text-xs text-muted gf-tabular">
                                        {formatDateTime(token.created_at)}
                                    </td>
                                    <td className="text-right">
                                        <ActionButton
                                            type="button"
                                            onClick={() => revoke(token)}
                                            className={buttonClass(
                                                'ghost',
                                                'sm',
                                                'text-danger hover:bg-danger-soft hover:text-danger',
                                            )}
                                        >
                                            Revoke
                                        </ActionButton>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}
