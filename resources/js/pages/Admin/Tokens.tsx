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
                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">No personal access tokens issued.</p>
            ) : (
                <div className="overflow-hidden rounded-md border border-[#e3e3e0] dark:border-[#3E3E3A]">
                    <table className="w-full text-sm">
                        <thead className="bg-[#FAFAF9] text-left text-xs text-[#706f6c] dark:bg-[#1f1f1e] dark:text-[#A1A09A]">
                            <tr>
                                <th className="px-3 py-2">User</th>
                                <th className="px-3 py-2">Token</th>
                                <th className="px-3 py-2">Prefix</th>
                                <th className="px-3 py-2">Last used</th>
                                <th className="px-3 py-2">Expires</th>
                                <th className="px-3 py-2">Created</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3E3A]">
                            {tokens.map((token) => (
                                <tr key={token.id}>
                                    <td className="px-3 py-2 font-medium">{token.user}</td>
                                    <td className="px-3 py-2">{token.name}</td>
                                    <td className="px-3 py-2 font-mono text-xs">{token.token_prefix}…</td>
                                    <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {token.last_used_at ? formatDateTime(token.last_used_at) : 'never'}
                                    </td>
                                    <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {token.expires_at ? formatDateTime(token.expires_at) : 'never'}
                                    </td>
                                    <td className="px-3 py-2 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                        {formatDateTime(token.created_at)}
                                    </td>
                                    <td className="px-3 py-2 text-right">
                                        <button
                                            type="button"
                                            onClick={() => revoke(token)}
                                            className="text-xs text-red-600 hover:underline"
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
