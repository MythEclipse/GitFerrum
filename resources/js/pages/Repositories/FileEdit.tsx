import { Head, Link, router, useForm } from '@inertiajs/react';
import { useMemo, useRef, useState } from 'react';
import type { FormEvent } from 'react';

import { Alert, Field, Input, SecondaryButton, SubmitButton } from '../../components/Form';
import RepoHeader from '../../components/RepoHeader';
import AppLayout from '../../layouts/AppLayout';
import { Profile, Repository, SharedProps, useShared } from '../../types';

interface Props extends SharedProps {
    repository: Repository;
    owner: Profile;
    path: string;
    name: string;
    branch: string;
    branches: string[];
    content: string;
    oid: string | null;
    exists: boolean;
    creating: boolean;
    can_write: boolean;
    can_admin: boolean;
}

const toolButton =
    'inline-flex min-h-9 items-center gap-1.5 rounded-md border border-line bg-panel px-2.5 text-xs font-medium text-ink transition-colors hover:border-line-strong hover:bg-sunken disabled:pointer-events-none disabled:opacity-50';

export default function FileEdit({
    repository,
    owner,
    path,
    name,
    branch,
    branches,
    content,
    oid,
    exists,
    creating,
    can_admin,
}: Props) {
    useShared<Props>();
    const base = `/${owner.username}/${repository.name}`;
    const [editing, setEditing] = useState(creating || !exists ? true : false);
    const [mode, setMode] = useState<'write' | 'preview'>('write');
    const [moveOpen, setMoveOpen] = useState(false);
    const [deleteOpen, setDeleteOpen] = useState(false);
    const textarea = useRef<HTMLTextAreaElement | null>(null);

    const save = useForm({
        content,
        message: '',
        branch,
        base: oid ?? '',
    });
    const create = useForm({
        name: creating ? (path ? `${path}/` : '') : '',
        content,
        message: '',
        branch,
    });
    const move = useForm({ from: path, to: path, branch, message: '' });
    const remove = useForm({ branch, message: '' });

    const lines = useMemo(() => save.data.content.split('\n').length, [save.data.content]);
    const isNew = creating || !exists;

    function submitCreate(event: FormEvent) {
        event.preventDefault();
        create.post(`${base}/files`);
    }

    function submitSave(event: FormEvent) {
        event.preventDefault();
        save.put(`${base}/files/${path}`);
    }

    function submitMove(event: FormEvent) {
        event.preventDefault();
        move.post(`${base}/files/move`, { preserveScroll: true });
    }

    function submitDelete(event: FormEvent) {
        event.preventDefault();
        remove.delete(`${base}/files/${path}`, { preserveScroll: true });
    }

    function insertTab(event: React.KeyboardEvent<HTMLTextAreaElement>) {
        if (event.key !== 'Tab' || event.shiftKey) return;
        event.preventDefault();
        const target = event.currentTarget;
        const start = target.selectionStart;
        const end = target.selectionEnd;
        const next = `${save.data.content.slice(0, start)}    ${save.data.content.slice(end)}`;
        save.setData('content', next);
        requestAnimationFrame(() => {
            target.selectionStart = target.selectionEnd = start + 4;
        });
    }

    function discard() {
        if (isNew) {
            router.visit(`${base}/tree/${branch}`);
            return;
        }
        save.setData('content', content);
        setEditing(false);
        setMode('write');
    }

    return (
        <AppLayout wide>
            <Head title={`${isNew ? 'New file' : `Edit ${name}`} · ${owner.username}/${repository.name}`} />
            <RepoHeader owner={owner.username} repository={repository} active="code" canAdmin={can_admin} />

            <nav
                aria-label="Breadcrumb"
                className="gf-scroll mb-3 flex items-center gap-1 font-mono text-xs text-muted sm:text-sm"
            >
                <Link href={`${base}/tree/${branch}`} className="shrink-0 hover:text-ink hover:underline">
                    {repository.name}
                </Link>
                {path
                    .split('/')
                    .filter(Boolean)
                    .map((segment, index, segments) => {
                        const partial = segments.slice(0, index + 1).join('/');
                        const last = !creating && index === segments.length - 1;
                        return (
                            <span key={partial} className="flex shrink-0 items-center gap-1">
                                <span className="text-faint">/</span>
                                {last ? (
                                    <span className="text-ink">{segment}</span>
                                ) : (
                                    <Link
                                        href={`${base}/tree/${branch}/${partial}`}
                                        className="hover:text-ink hover:underline"
                                    >
                                        {segment}
                                    </Link>
                                )}
                            </span>
                        );
                    })}
            </nav>

            <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap items-center gap-2 text-sm">
                    <select
                        aria-label="Branch"
                        value={branch}
                        onChange={(event) =>
                            router.visit(
                                path
                                    ? `${base}/${isNew ? 'new' : 'edit'}/${encodeURIComponent(event.target.value)}/${path}`
                                    : `${base}/${isNew ? 'new' : 'edit'}/${encodeURIComponent(event.target.value)}`,
                            )
                        }
                        className="min-h-9 max-w-48 rounded-md border border-line bg-panel px-2 font-mono text-xs text-ink outline-none focus:border-accent"
                    >
                        {!branches.includes(branch) && <option value={branch}>{branch}</option>}
                        {branches.map((name) => (
                            <option key={name} value={name}>
                                {name}
                            </option>
                        ))}
                    </select>
                    {!isNew && (
                        <span className="text-xs text-muted">
                            {lines} {lines === 1 ? 'line' : 'lines'} · {save.data.content.length.toLocaleString()} bytes
                        </span>
                    )}
                </div>
                <div className="flex flex-wrap items-center gap-2">
                    {!isNew && (
                        <>
                            <Link href={`${base}/blame/${branch}/${path}`} className={toolButton}>
                                Blame
                            </Link>
                            <Link href={`${base}/commits/${branch}/${path}`} className={toolButton}>
                                History
                            </Link>
                            <a href={`${base}/raw/${branch}/${path}`} className={toolButton}>
                                Raw
                            </a>
                        </>
                    )}
                    {!isNew && !editing && (
                        <button type="button" onClick={() => setEditing(true)} className={toolButton}>
                            Edit file
                        </button>
                    )}
                </div>
            </div>

            {isNew && create.errors.name && (
                <div className="mb-4">
                    <Alert>{create.errors.name}</Alert>
                </div>
            )}
            {!isNew && (save.errors.content || save.errors.base) && (
                <div className="mb-4">
                    <Alert>{save.errors.content ?? save.errors.base}</Alert>
                </div>
            )}

            {isNew ? (
                <form onSubmit={submitCreate} className="overflow-hidden rounded-lg border border-line bg-panel">
                    <div className="flex flex-wrap items-end gap-3 border-b border-line bg-sunken/50 px-4 py-3">
                        <div className="min-w-48 flex-1">
                            <Field label="File name" error={create.errors.name}>
                                <Input
                                    value={create.data.name}
                                    onChange={(event) => create.setData('name', event.target.value)}
                                    placeholder="file.md or docs/guide.md"
                                    className="font-mono text-sm"
                                    autoFocus
                                    required
                                />
                            </Field>
                        </div>
                        <div className="min-w-40 flex-1 sm:max-w-72">
                            <Field label="Commit message" error={create.errors.message}>
                                <Input
                                    value={create.data.message}
                                    onChange={(event) => create.setData('message', event.target.value)}
                                    placeholder={`Add ${create.data.name || 'file'}`}
                                />
                            </Field>
                        </div>
                    </div>
                    <textarea
                        aria-label="File content"
                        value={create.data.content}
                        onChange={(event) => create.setData('content', event.target.value)}
                        onKeyDown={(event) => {
                            if (event.key !== 'Tab' || event.shiftKey) return;
                            event.preventDefault();
                            const target = event.currentTarget;
                            const start = target.selectionStart;
                            const end = target.selectionEnd;
                            const next = `${create.data.content.slice(0, start)}    ${create.data.content.slice(end)}`;
                            create.setData('content', next);
                            requestAnimationFrame(() => {
                                target.selectionStart = target.selectionEnd = start + 4;
                            });
                        }}
                        rows={22}
                        spellCheck={false}
                        placeholder="File content…"
                        className="block w-full resize-y border-0 bg-panel px-4 py-3 font-mono text-xs leading-5 text-ink outline-none"
                    />
                    <div className="flex flex-wrap items-center justify-end gap-2 border-t border-line bg-sunken/50 px-4 py-3">
                        <Link href={`${base}/tree/${branch}`} className="px-3 text-sm text-muted hover:text-ink">
                            Cancel
                        </Link>
                        <SubmitButton type="submit" disabled={create.processing}>
                            {create.processing ? 'Committing…' : 'Create file'}
                        </SubmitButton>
                    </div>
                </form>
            ) : editing ? (
                <form onSubmit={submitSave} className="overflow-hidden rounded-lg border border-line bg-panel">
                    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-sunken/50 px-4 py-2">
                        <div className="flex items-center gap-1 rounded-md border border-line bg-panel p-0.5 text-xs">
                            <button
                                type="button"
                                onClick={() => setMode('write')}
                                aria-pressed={mode === 'write'}
                                className={`min-h-7 rounded px-2.5 font-medium transition-colors ${
                                    mode === 'write' ? 'bg-sunken text-ink' : 'text-muted hover:text-ink'
                                }`}
                            >
                                Write
                            </button>
                            <button
                                type="button"
                                onClick={() => setMode('preview')}
                                aria-pressed={mode === 'preview'}
                                className={`min-h-7 rounded px-2.5 font-medium transition-colors ${
                                    mode === 'preview' ? 'bg-sunken text-ink' : 'text-muted hover:text-ink'
                                }`}
                            >
                                Preview
                            </button>
                        </div>
                        <span className="font-mono text-xs text-faint">{path}</span>
                    </div>
                    {mode === 'write' ? (
                        <textarea
                            ref={textarea}
                            aria-label="File content"
                            value={save.data.content}
                            onChange={(event) => save.setData('content', event.target.value)}
                            onKeyDown={insertTab}
                            rows={22}
                            spellCheck={false}
                            className="block w-full resize-y border-0 bg-panel px-4 py-3 font-mono text-xs leading-5 text-ink outline-none"
                        />
                    ) : (
                        <pre className="max-h-[32rem] overflow-auto px-4 py-3 font-mono text-xs leading-5 whitespace-pre-wrap">
                            {save.data.content}
                        </pre>
                    )}
                    <div className="flex flex-wrap items-end gap-3 border-t border-line bg-sunken/50 px-4 py-3">
                        <div className="min-w-48 flex-1">
                            <Field label="Commit message" error={save.errors.message}>
                                <Input
                                    value={save.data.message}
                                    onChange={(event) => save.setData('message', event.target.value)}
                                    placeholder={`Update ${name}`}
                                />
                            </Field>
                        </div>
                        <div className="flex flex-wrap gap-2">
                            <SecondaryButton type="button" onClick={discard} disabled={save.processing}>
                                Cancel
                            </SecondaryButton>
                            <SubmitButton type="submit" disabled={save.processing || save.data.content === content}>
                                {save.processing ? 'Committing…' : 'Commit changes'}
                            </SubmitButton>
                        </div>
                    </div>
                </form>
            ) : (
                <div className="overflow-hidden rounded-lg border border-line bg-panel">
                    <pre className="overflow-x-auto px-4 py-3 font-mono text-xs leading-5">
                        <code>
                            {content.split('\n').map((line, index) => (
                                <div key={index} className="flex">
                                    <span className="w-11 shrink-0 border-r border-line pr-2 text-right text-faint select-none tabular-nums">
                                        {index + 1}
                                    </span>
                                    <span className="px-3 whitespace-pre">{line}</span>
                                </div>
                            ))}
                        </code>
                    </pre>
                </div>
            )}

            {!isNew && (
                <div className="mt-6 flex flex-wrap items-start gap-2">
                    <button
                        type="button"
                        onClick={() => setMoveOpen((open) => !open)}
                        aria-expanded={moveOpen}
                        className={toolButton}
                    >
                        Rename or move
                    </button>
                    <button
                        type="button"
                        onClick={() => setDeleteOpen((open) => !open)}
                        aria-expanded={deleteOpen}
                        className="inline-flex min-h-9 items-center rounded-md border border-danger/40 bg-panel px-2.5 text-xs font-medium text-danger transition-colors hover:bg-danger-soft"
                    >
                        Delete file
                    </button>
                </div>
            )}

            {moveOpen && !isNew && (
                <form
                    onSubmit={submitMove}
                    className="mt-3 max-w-2xl space-y-3 rounded-lg border border-line bg-panel p-4"
                >
                    <h2 className="text-sm font-semibold">Rename or move file</h2>
                    <Field label="New path" error={move.errors.to ?? move.errors.message}>
                        <Input
                            value={move.data.to}
                            onChange={(event) => move.setData('to', event.target.value)}
                            className="font-mono text-sm"
                            required
                        />
                    </Field>
                    <Field label="Commit message" error={move.errors.message}>
                        <Input
                            value={move.data.message}
                            onChange={(event) => move.setData('message', event.target.value)}
                            placeholder={`Rename ${path}`}
                        />
                    </Field>
                    <div className="flex flex-wrap gap-2">
                        <SubmitButton type="submit" disabled={move.processing}>
                            {move.processing ? 'Moving…' : 'Move file'}
                        </SubmitButton>
                        <SecondaryButton type="button" onClick={() => setMoveOpen(false)}>
                            Cancel
                        </SecondaryButton>
                    </div>
                </form>
            )}

            {deleteOpen && !isNew && (
                <form
                    onSubmit={submitDelete}
                    className="mt-3 max-w-2xl space-y-3 rounded-lg border border-danger/40 bg-danger-soft/40 p-4"
                >
                    <h2 className="text-sm font-semibold text-danger">Delete {name}</h2>
                    <p className="text-sm text-muted">
                        The file is removed in a new commit on <span className="font-mono">{branch}</span>.
                    </p>
                    <Field label="Commit message" error={remove.errors.message}>
                        <Input
                            value={remove.data.message}
                            onChange={(event) => remove.setData('message', event.target.value)}
                            placeholder={`Delete ${path}`}
                        />
                    </Field>
                    <div className="flex flex-wrap gap-2">
                        <button
                            type="submit"
                            disabled={remove.processing}
                            className="inline-flex min-h-10 items-center rounded-md border border-danger/50 bg-panel px-4 text-sm font-medium text-danger transition-colors hover:bg-danger-soft disabled:pointer-events-none disabled:opacity-50"
                        >
                            {remove.processing ? 'Deleting…' : 'Delete file'}
                        </button>
                        <SecondaryButton type="button" onClick={() => setDeleteOpen(false)}>
                            Cancel
                        </SecondaryButton>
                    </div>
                </form>
            )}
        </AppLayout>
    );
}
