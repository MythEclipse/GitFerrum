import { Head, router } from '@inertiajs/react';

import AdminNav from '../../components/AdminNav';
import AppLayout from '../../layouts/AppLayout';
import { AdminTokenRow, SharedProps, formatDateTime } from '../../types';

interface Props extends SharedProps {
    tokens: AdminTokenRow[];
}

export default function AdminTokens({ tokens }: Props) {
    function revoke(token: AdminTokenRow) {
        if (confirm(`Revoke token ${token.name} of ${token.user}?`)) {
            router.delete(`/admin/tokens/${token.id}`);
        }
    }

    return (
        <AppLayout wide>
            <Head title="Admin tokens" />
            <h1 className="mb-4 text-2xl font-semibold">Administration</h1>
            <AdminNav active="tokens" />

            {tokens.length === 0 ? (
                <p className="rounded-lg border border-dashed border-line px-4 py-8 text-center text-sm text-muted">
                    No personal access tokens issued.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-line bg-panel">
                    <table className="w-full text-sm whitespace-nowrap">
                        <thead className="bg-sunken text-left text-xs text-muted">
                            <tr>
                                <th className="px-4 py-2.5">User</th>
                                <th className="px-4 py-2.5">Token</th>
                                <th className="px-4 py-2.5">Prefix</th>
                                <th className="px-4 py-2.5">Last used</th>
                                <th className="px-4 py-2.5">Expires</th>
                                <th className="px-4 py-2.5">Created</th>
                                <th className="px-4 py-2.5" />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {tokens.map((token) => (
                                <tr key={token.id}>
                                    <td className="px-4 py-2.5 font-medium">{token.user}</td>
                                    <td className="px-4 py-2.5">{token.name}</td>
                                    <td className="px-4 py-2.5 font-mono text-xs">{token.token_prefix}…</td>
                                    <td className="px-4 py-2.5 text-xs text-muted">
                                        {token.last_used_at ? formatDateTime(token.last_used_at) : 'never'}
                                    </td>
                                    <td className="px-4 py-2.5 text-xs text-muted">
                                        {token.expires_at ? formatDateTime(token.expires_at) : 'never'}
                                    </td>
                                    <td className="px-4 py-2.5 text-xs text-muted">
                                        {formatDateTime(token.created_at)}
                                    </td>
                                    <td className="px-4 py-2.5 text-right">
                                        <button
                                            type="button"
                                            onClick={() => revoke(token)}
                                            className="text-xs text-danger hover:underline"
                                        >
                                            Revoke
                                        </button>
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
