import { usePage } from '@inertiajs/react';

export interface AuthUser {
    id: number;
    username: string;
    name: string;
    is_admin?: boolean;
}

export interface User {
    id: number;
    name: string;
    username: string;
    email: string;
    bio: string | null;
    avatar_url?: string | null;
    is_admin: boolean;
    email_verified_at?: string | null;
    created_at: string;
    updated_at: string;
}

export interface Profile {
    username: string;
    name: string;
    bio: string | null;
    avatar_url?: string | null;
    created_at: string;
}

export interface Repository {
    id: number;
    owner_id: number;
    name: string;
    description: string | null;
    visibility: 'public' | 'private';
    default_branch: string;
    archived_at: string | null;
    pushed_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Signature {
    name: string;
    email: string;
    time: number;
}

export interface Commit {
    id: string;
    short_id: string;
    title: string;
    message: string;
    author: Signature;
    committer: Signature;
    parents: string[];
    tree: string;
}

export interface BranchRef {
    name: string;
    target: string;
}

export interface BranchRow extends BranchRef {
    title: string;
    time: number;
    is_default: boolean;
}

export interface TagRow {
    name: string;
    target: string;
    commit: Commit | null;
}

export interface Snapshot {
    default_branch: string;
    branches: BranchRef[];
    tags: TagRow[];
    head: Commit | null;
    commits: Commit[];
    readme: string | null;
    tree: Directory | null;
}

export interface Node {
    name: string;
    path: string;
    kind: 'directory' | 'file' | 'symlink' | 'submodule';
    oid: string;
    mode: string;
}

export interface Directory {
    path: string;
    entries: Node[];
}

export interface FileContent {
    path: string;
    name: string;
    oid: string;
    size: number;
    binary: boolean;
    truncated: boolean;
    content: string;
    mode: string;
}

export type TreeContent = { type: 'directory'; directory: Directory } | { type: 'file'; file: FileContent };

export interface DiffLine {
    kind: 'context' | 'add' | 'delete';
    old_line: number | null;
    new_line: number | null;
    content: string;
}

export interface Hunk {
    header: string;
    lines: DiffLine[];
}

export interface FileChange {
    path: string;
    change: string;
    binary: boolean;
    old_oid: string | null;
    new_oid: string | null;
    additions: number;
    deletions: number;
    hunks: Hunk[];
}

export interface BlameLine {
    line: number;
    commit: string;
    short_id: string;
    author: string;
    time: number;
    content: string;
}

export interface CollaboratorRow {
    id: number;
    username: string;
    name: string;
    role: 'read' | 'write' | 'admin';
}

export interface Token {
    id: number;
    name: string;
    token_prefix: string;
    last_used_at: string | null;
    expires_at: string | null;
    created_at: string;
}

export interface SshKey {
    id: number;
    title: string;
    public_key: string;
    fingerprint: string;
    last_used_at: string | null;
    created_at: string;
}

export interface UserChip {
    id: number;
    username: string;
    name: string;
}

export interface LabelChip {
    id: number;
    name: string;
    color: string;
}

export interface LabelRow extends LabelChip {
    description: string | null;
}

export interface MilestoneChip {
    id: number;
    title: string;
    closed: boolean;
}

export interface MilestoneRow extends MilestoneChip {
    description: string | null;
    due_on: string | null;
    issue_count: number;
}

export interface IssueRow {
    number: number;
    title: string;
    state: 'open' | 'closed';
    author: Profile;
    labels: LabelChip[];
    comment_count: number;
    updated_at: string;
}

export interface OrganizationRow {
    slug: string;
    name: string;
    description: string | null;
    avatar_url: string | null;
}

export interface InvitationRow {
    id: number;
    username: string;
    role: 'owner' | 'member';
    role_label: string;
    invited_by: string;
}

export interface MyInvitationRow {
    id: number;
    organization_slug: string;
    organization_name: string;
    role_label: string;
    invited_by: string;
}

export interface TeamRow {
    slug: string;
    name: string;
    description: string | null;
    member_count: number;
}

export interface TeamMemberRow {
    id: number;
    username: string;
    role: 'maintainer' | 'member';
    role_label: string;
}

export interface TeamRepositoryRow {
    id: number;
    name: string;
    role: 'read' | 'write' | 'admin';
    role_label: string;
    url: string;
}

export interface OrganizationRepositoryRow {
    name: string;
    description: string | null;
    visibility: 'public' | 'private';
    url: string;
}

export interface OrganizationMemberRow {
    id: number;
    username: string;
    role: 'owner' | 'member';
    role_label: string;
}

export interface InlineCommentView {
    id: number;
    path: string;
    line: number;
    author: Profile;
    body_html: string;
    created_at: string;
    can_delete: boolean;
    resolved: boolean;
    can_resolve: boolean;
}

export interface ReactionChip {
    reaction: string;
    count: number;
    reacted: boolean;
}

export interface IssueView {
    id: number;
    number: number;
    title: string;
    state: 'open' | 'closed';
    body_html: string | null;
    author: Profile;
    labels: LabelChip[];
    assignees: Profile[];
    milestone: MilestoneChip | null;
    created_at: string;
    closed_at: string | null;
    reactions: ReactionChip[];
}

export interface CommentView {
    id: number;
    author: Profile;
    body_html: string;
    created_at: string;
    can_delete: boolean;
    reactions: ReactionChip[];
}

export interface IssueFilters {
    state: 'open' | 'closed' | null;
    label: number | null;
    assignee: number | null;
    page: number;
}

export interface IssueFields {
    number: number;
    title: string;
    body: string | null;
    label_ids: number[];
    assignee_ids: number[];
    milestone_id: number | null;
}

export interface PullRequestRow {
    number: number;
    title: string;
    state: 'open' | 'closed' | 'merged';
    author: Profile;
    source_branch: string;
    target_branch: string;
    comment_count: number;
    updated_at: string;
}

export interface PullRequestView {
    id: number;
    number: number;
    title: string;
    state: 'open' | 'closed' | 'merged';
    body_html: string | null;
    author: Profile;
    source_branch: string;
    target_branch: string;
    merge_commit: string | null;
    merged_at: string | null;
    merged_by: Profile | null;
    created_at: string;
    reactions: ReactionChip[];
}

export type WorkflowStatus = 'queued' | 'in_progress' | 'success' | 'failure' | 'cancelled';

export interface StorageUsageRow {
    area: string;
    bytes: number;
    files: number;
}

export interface AdminJobRunRow {
    id: number;
    repository: string;
    workflow_name: string;
    event: string;
    reference: string;
    status: 'queued' | 'in_progress' | 'success' | 'failure' | 'cancelled';
    status_label: string;
    jobs_total: number;
    jobs_done: number;
    created_at: string;
}

export interface AdminTokenRow {
    id: number;
    user: string;
    name: string;
    token_prefix: string;
    created_at: string;
    last_used_at: string | null;
    expires_at: string | null;
}

export interface AdminOrganizationRow {
    id: number;
    slug: string;
    name: string;
    members: number;
    repositories: number;
    created_at: string;
}

export interface WorkflowJobRow {
    id: number;
    name: string;
    status: WorkflowStatus;
    status_label: string;
    runner: string | null;
    started_at: string | null;
    completed_at: string | null;
}

export interface WorkflowRunRow {
    id: number;
    workflow_name: string;
    workflow_path: string;
    event: string;
    reference: string;
    sha: string;
    status: WorkflowStatus;
    status_label: string;
    actor: string | null;
    created_at: string;
    jobs: WorkflowJobRow[];
}

export interface WorkflowArtifactRow {
    name: string;
    filename: string;
    size_bytes: number;
    sha256: string;
}

export interface WorkflowDefinitionRow {
    path: string;
    name: string;
    jobs: string[];
    events: string[];
    schedule: string | null;
}

export interface RunnerRow {
    id: number;
    name: string;
    token_prefix: string;
    last_seen_at: string | null;
}

export interface PackageVersionRow {
    version: string;
    filename: string;
    size_bytes: number;
    sha256: string;
    uploaded_at: string;
}

export interface PackagePayload {
    name: string;
    versions: PackageVersionRow[];
}

export interface CommitStatusRow {
    context: string;
    state: 'pending' | 'success' | 'failure' | 'error';
    state_label: string;
    description: string | null;
    target_url: string | null;
}

export interface CombinedStatus {
    state: 'pending' | 'success' | 'failure' | 'error';
    state_label: string;
    statuses: CommitStatusRow[];
}

export interface BranchProtectionRow {
    id: number;
    pattern: string;
    required_approvals: number;
    restrict_pushes: boolean;
    allow_deletions: boolean;
    required_checks: string[];
}

export interface ReviewView {
    id: number;
    reviewer: Profile;
    state: 'approved' | 'changes_requested';
    body_html: string | null;
    submitted_at: string;
    dismissed: boolean;
    dismissed_by: Profile | null;
    dismissed_at: string | null;
    can_dismiss: boolean;
}

export interface Mergeability {
    label: string;
    conflicts: string[];
    mergeable: boolean;
}

export interface PullRequestFields {
    number: number;
    title: string;
    body: string | null;
}

export interface IssueTemplate {
    id: string;
    name: string;
    title: string | null;
    body: string;
}

export interface ActivityItem {
    kind: string;
    at: string;
    actor: string;
    action: string;
    title: string;
    url: string;
    repository: string;
}

export interface DiscussionRow {
    number: number;
    title: string;
    author: Profile;
    reply_count: number;
    updated_at: string;
}

export interface DiscussionView {
    number: number;
    title: string;
    body_html: string | null;
    author: Profile;
    created_at: string;
    updated_at: string;
}

export interface DiscussionReplyView {
    id: number;
    author: Profile;
    body_html: string;
    created_at: string;
    can_delete: boolean;
}

export interface DiscussionEditView {
    number: number;
    title: string;
    body: string | null;
}

export interface WikiPageRow {
    slug: string;
    title: string;
    author: Profile;
    updated_at: string;
}

export interface WikiPageView {
    slug: string;
    title: string;
    body: string;
    body_html: string;
    author: Profile;
    updated_at: string;
}

export interface ReviewerRow {
    user: Profile;
    requested_by: Profile;
    requested_at: string;
}

export interface TimelineEntry {
    kind: string;
    at: string;
    actor: Profile | null;
    summary: string;
    body_html: string | null;
    reference: string | null;
}

export interface AuditRow {
    id: number;
    actor: Profile | null;
    action: string;
    summary: string;
    created_at: string;
}

export interface AdminUserRow {
    id: number;
    username: string;
    name: string;
    email: string;
    is_admin: boolean;
    suspended: boolean;
    created_at: string;
}

export interface AdminRepositoryRow {
    id: number;
    owner: string;
    name: string;
    visibility: 'public' | 'private';
    archived: boolean;
    created_at: string;
}

export interface WebhookDeliveryRow {
    id: number;
    event: string;
    response_status: number | null;
    response_body: string | null;
    error: string | null;
    delivered_at: string | null;
    created_at: string;
}

export interface WebhookRow {
    id: number;
    url: string;
    has_secret: boolean;
    events: string[];
    active: boolean;
    deliveries: WebhookDeliveryRow[];
}

export interface ReleaseRow {
    id: number;
    tag_name: string;
    name: string;
    prerelease: boolean;
    draft: boolean;
    author: Profile;
    published_at: string | null;
    created_at: string;
}

export interface ReleaseView {
    id: number;
    tag_name: string;
    name: string;
    body_html: string | null;
    prerelease: boolean;
    draft: boolean;
    author: Profile;
    published_at: string | null;
    created_at: string;
}

export interface ReleaseFields {
    id: number;
    tag_name: string;
    name: string;
    body: string | null;
    prerelease: boolean;
    draft: boolean;
}

export interface NotificationRow {
    id: number;
    kind:
        | 'issue_opened'
        | 'issue_commented'
        | 'issue_closed'
        | 'pull_request_opened'
        | 'pull_request_commented'
        | 'pull_request_reviewed'
        | 'pull_request_merged'
        | 'pull_request_closed'
        | 'mention'
        | 'review_requested'
        | 'release_published';
    actor: Profile;
    subject: string;
    url: string;
    read_at: string | null;
    created_at: string;
    unread: boolean;
}

export interface SharedProps {
    name: string;
    status?: string | null;
    notifications_unread?: number;
    registration_enabled?: boolean;
    auth: { user: AuthUser | null };
    [key: string]: unknown;
}

export function useShared<T = Record<string, unknown>>(): SharedProps & T {
    return usePage<SharedProps & T>().props as SharedProps & T;
}

export function formatDate(value: string | number | null | undefined): string {
    if (value === null || value === undefined) {
        return '';
    }
    const date = typeof value === 'number' ? new Date(value * 1000) : new Date(value);

    return Number.isNaN(date.getTime())
        ? ''
        : date.toLocaleDateString(undefined, {
              year: 'numeric',
              month: 'short',
              day: 'numeric',
          });
}

export function formatDateTime(value: string | number | null | undefined): string {
    if (value === null || value === undefined) {
        return '';
    }
    const date = typeof value === 'number' ? new Date(value * 1000) : new Date(value);

    return Number.isNaN(date.getTime()) ? '' : date.toLocaleString();
}

export function repoUrl(owner: string, repository: string, rest = ''): string {
    return `/${owner}/${repository}${rest}`;
}
