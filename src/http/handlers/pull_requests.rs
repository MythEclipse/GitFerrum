use std::path::Path;
use std::time::Duration;

use gix::bstr::ByteSlice;
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::git::browse::{CommitInfo, FileChange};
use crate::git::merge::{MergeStrategy, Mergeability};
use crate::git::{GitError, blocking, browse, engine, merge, storage};
use crate::http::handlers::access::Access;
use crate::http::handlers::comments::CommentView;
use crate::http::handlers::profiles::Profile;
use crate::http::handlers::timeline::{TimelineEntry, sorted};
use crate::models::{
    BranchProtection, NotificationKind, PullRequest, PullRequestComment, PullRequestInlineComment, PullRequestReview,
    PullRequestReviewer, PullRequestState, Repository, ReviewState, User,
};
use crate::notifications;
use crate::reactions::ReactionChip;
use crate::support::references::References;
use crate::webhooks;

const PER_PAGE: usize = 25;

#[laravel::query]
#[derive(Serialize)]
pub struct PullRequestFilters {
    pub state: Option<PullRequestState>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
pub struct PullRequestRow {
    pub number: i64,
    pub title: String,
    pub state: PullRequestState,
    pub author: Profile,
    pub source_branch: String,
    pub target_branch: String,
    pub comment_count: u64,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct PullRequestView {
    pub id: u64,
    pub number: i64,
    pub title: String,
    pub state: PullRequestState,
    pub body_html: Option<String>,
    pub author: Profile,
    pub source_branch: String,
    pub target_branch: String,
    pub merge_commit: Option<String>,
    pub merged_at: Option<Timestamp>,
    pub merged_by: Option<Profile>,
    pub created_at: Timestamp,
    pub reactions: Vec<ReactionChip>,
}

#[derive(Serialize)]
pub struct ReviewView {
    pub id: u64,
    pub reviewer: Profile,
    pub state: ReviewState,
    pub body_html: Option<String>,
    pub submitted_at: Timestamp,
    pub dismissed: bool,
    pub dismissed_by: Option<Profile>,
    pub dismissed_at: Option<Timestamp>,
    pub can_dismiss: bool,
}

#[derive(Serialize)]
pub struct InlineCommentView {
    pub id: u64,
    pub path: String,
    pub line: i64,
    pub author: Profile,
    pub body_html: String,
    pub created_at: Timestamp,
    pub can_delete: bool,
    pub resolved: bool,
    pub can_resolve: bool,
}

#[derive(Serialize)]
pub struct ReviewerView {
    pub user: Profile,
    pub requested_by: Profile,
    pub requested_at: Timestamp,
}

#[derive(Serialize)]
pub struct MergeabilityView {
    pub label: &'static str,
    pub conflicts: Vec<String>,
    pub mergeable: bool,
}

impl From<&Mergeability> for MergeabilityView {
    fn from(mergeability: &Mergeability) -> Self {
        Self {
            label: mergeability.label(),
            conflicts: mergeability.conflict_paths().to_vec(),
            mergeable: matches!(mergeability, Mergeability::FastForward | Mergeability::Clean),
        }
    }
}

pub async fn index(
    auth: Auth<User>,
    Params((username, name)): Params<(String, String)>,
    Query(filters): Query<PullRequestFilters>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let repository = &view.repository;
    let state = filters.state.unwrap_or(PullRequestState::Open);

    let state_condition = match state {
        PullRequestState::Open => PullRequest::state.eq(PullRequestState::Open),
        PullRequestState::Closed => {
            PullRequest::state.eq(PullRequestState::Closed) | PullRequest::state.eq(PullRequestState::Merged)
        }
        PullRequestState::Merged => PullRequest::state.eq(PullRequestState::Merged),
    };
    let offset = (filters.page as u64 - 1) * PER_PAGE as u64;
    let rows = PullRequest::query()
        .filter(PullRequest::repository_id.eq(repository.id) & state_condition)
        .with(PullRequest::author)
        .with_count(PullRequest::comments)
        .order_by(PullRequest::number.desc())
        .limit(PER_PAGE as u64 + 1)
        .offset(offset)
        .get()
        .await?;
    let has_more = rows.len() > PER_PAGE;
    let rows: Vec<PullRequestRow> = rows
        .into_iter()
        .take(PER_PAGE)
        .map(|pull| PullRequestRow {
            number: pull.number,
            title: pull.title,
            state: pull.state,
            author: Profile::from(pull.author.try_loaded().expect("pull requests load their author")),
            source_branch: pull.source_branch,
            target_branch: pull.target_branch,
            comment_count: pull.comments.count(),
            updated_at: pull.updated_at,
        })
        .collect();

    let open_count = PullRequest::query()
        .filter(PullRequest::repository_id.eq(repository.id) & PullRequest::state.eq(PullRequestState::Open))
        .count()
        .await?;
    let closed_count = PullRequest::query()
        .filter(
            PullRequest::repository_id.eq(repository.id)
                & (PullRequest::state.eq(PullRequestState::Closed) | PullRequest::state.eq(PullRequestState::Merged)),
        )
        .count()
        .await?;

    Ok(inertia::render(
        "Repositories/PullRequests",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            filters,
            pulls => rows,
            has_more,
            open_count,
            closed_count,
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn create(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let branches = branch_names(&view).await?;

    Ok(inertia::render(
        "Repositories/PullRequestCreate",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            branches,
            can_admin => view.can_administer(),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewPullRequest {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
    #[validate(required)]
    pub source_branch: String,
    #[validate(required)]
    pub target_branch: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePullRequest {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePullRequestState {
    pub state: PullRequestState,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MergePullRequest {
    pub strategy: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<NewPullRequest>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_open(&view)?;
    let repository = &view.repository;

    if form.source_branch == form.target_branch {
        invalid!(target_branch => "The source and target branches must differ.");
    }
    let source = validated_branch(&form.source_branch, "source_branch")?;
    let target = validated_branch(&form.target_branch, "target_branch")?;
    ensure_branches_exist(&view, &source, &target).await?;
    let duplicate = PullRequest::query()
        .filter(
            PullRequest::repository_id.eq(repository.id)
                & PullRequest::source_branch.eq(&source)
                & PullRequest::target_branch.eq(&target)
                & PullRequest::state.eq(PullRequestState::Open),
        )
        .exists()
        .await?;
    if duplicate {
        invalid!(source_branch => "An open pull request already compares these branches.");
    }

    let number = PullRequest::next_number(repository.id).await?;
    let pull = create!(PullRequest {
        repository: repository,
        number: number,
        title: &form.title,
        body: form.body.clone(),
        state: PullRequestState::Open,
        author: view.signed_in(),
        source_branch: source,
        target_branch: target,
        merge_commit: None,
        merged_at: None,
    })
    .await?;
    notifications::send(
        repository,
        view.signed_in(),
        notifications::owners(&view.owner).await?,
        NotificationKind::PullRequestOpened,
        &pull.title,
        &notifications::path(&view.owner, repository, "pulls", pull.number),
    )
    .await?;
    notifications::send_mentions(
        repository,
        view.signed_in(),
        form.body.as_deref().unwrap_or_default(),
        &pull.title,
        &notifications::path(&view.owner, repository, "pulls", pull.number),
    )
    .await?;
    webhooks::dispatch(
        repository,
        view.signed_in(),
        "pull_request_opened",
        serde_json::json!({
            "pull_request": {
                "number": pull.number,
                "title": pull.title,
                "source_branch": pull.source_branch,
                "target_branch": pull.target_branch,
                "url": notifications::path(&view.owner, repository, "pulls", pull.number),
            },
        }),
    )
    .await?;

    Ok(redirect!(show, view.owner.username(), &repository.name, pull.number))
}

pub async fn show(
    auth: Auth<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let pull = find_pull_request(&view.repository, number).await?;

    let pull = PullRequest::query()
        .filter(PullRequest::id.eq(pull.id))
        .with(PullRequest::author)
        .with(PullRequest::merged_by)
        .first()
        .await?
        .expect("the pull request was just found");

    let comment_rows = PullRequestComment::query()
        .filter(PullRequestComment::pull_request_id.eq(pull.id))
        .with(PullRequestComment::user)
        .order_by(PullRequestComment::created_at)
        .order_by(PullRequestComment::id)
        .get()
        .await?;
    let review_rows = PullRequestReview::query()
        .filter(PullRequestReview::pull_request_id.eq(pull.id))
        .with(PullRequestReview::user)
        .with(PullRequestReview::dismissed_by)
        .order_by(PullRequestReview::created_at)
        .order_by(PullRequestReview::id)
        .get()
        .await?;
    let inline_rows = PullRequestInlineComment::query()
        .filter(PullRequestInlineComment::pull_request_id.eq(pull.id))
        .with(PullRequestInlineComment::user)
        .order_by(PullRequestInlineComment::created_at)
        .order_by(PullRequestInlineComment::id)
        .get()
        .await?;

    let mut sources: Vec<&str> = Vec::new();
    if let Some(body) = pull.body.as_deref() {
        sources.push(body);
    }
    for comment in &comment_rows {
        sources.push(&comment.body);
    }
    for review in &review_rows {
        if let Some(body) = review.body.as_deref() {
            sources.push(body);
        }
    }
    for comment in &inline_rows {
        sources.push(&comment.body);
    }
    let references = References::build(&view.owner, &view.repository, &sources).await?;

    let comment_ids: Vec<u64> = comment_rows.iter().map(|comment| comment.id).collect();
    let comment_chips = crate::reactions::chips("pull_request_comment", &comment_ids, view.user.as_ref()).await?;
    let pull_chips = crate::reactions::chips("pull_request", &[pull.id], view.user.as_ref()).await?;
    let inline_comments: Vec<InlineCommentView> = inline_rows
        .iter()
        .map(|comment| InlineCommentView {
            id: comment.id,
            path: comment.path.clone(),
            line: comment.line,
            author: Profile::from(comment.user.try_loaded().expect("inline comments load their user")),
            body_html: references.render(&comment.body),
            created_at: comment.created_at,
            can_delete: view
                .user
                .as_ref()
                .is_some_and(|user| comment.can_delete(user, view.can_write())),
            resolved: comment.is_resolved(),
            can_resolve: view
                .user
                .as_ref()
                .is_some_and(|user| comment.can_resolve(user, view.can_write(), pull.author_id)),
        })
        .collect();
    let comments: Vec<CommentView> = comment_rows
        .iter()
        .map(|comment| {
            let author = comment.user.try_loaded().expect("comments load their user");
            let can_delete = view
                .user
                .as_ref()
                .is_some_and(|user| comment.can_delete(user, view.can_write()));
            CommentView::new(
                comment.id,
                author,
                references.render(&comment.body),
                comment.created_at,
                can_delete,
                crate::reactions::chips_for(&comment_chips, comment.id),
            )
        })
        .collect();

    let reviews: Vec<ReviewView> = review_rows
        .iter()
        .map(|review| ReviewView {
            id: review.id,
            reviewer: Profile::from(review.user.try_loaded().expect("reviews load their user")),
            state: review.state,
            body_html: review.body.as_deref().map(|body| references.render(body)),
            submitted_at: review.updated_at,
            dismissed: !review.is_active(),
            dismissed_by: review
                .dismissed_by
                .try_loaded()
                .and_then(|user| user.as_ref())
                .map(Profile::from),
            dismissed_at: review.dismissed_at,
            can_dismiss: view
                .user
                .as_ref()
                .is_some_and(|user| review.can_dismiss(user, view.can_write())),
        })
        .collect();
    let changes_requested = reviews
        .iter()
        .any(|review| !review.dismissed && review.state == ReviewState::ChangesRequested);
    let (required_approvals, restricted_pushes) = protection_for(view.repository.id, &pull.target_branch).await?;
    let approvals = PullRequestReview::query()
        .filter(
            PullRequestReview::pull_request_id.eq(pull.id)
                & PullRequestReview::state.eq(ReviewState::Approved)
                & PullRequestReview::dismissed_at.is_null(),
        )
        .count()
        .await?;
    let restricted_merge = restricted_pushes && !view.can_administer();

    let summary = git_summary(&view, &pull.source_branch, &pull.target_branch).await?;
    let required_checks = crate::statuses::required_checks(&view.repository.id, &pull.target_branch).await?;
    let status = match (&summary.head_sha, pull.is_open()) {
        (Some(sha), true) => Some(crate::statuses::combined(&view.repository.id, sha).await?),
        _ => None,
    };
    let failing_checks = match &summary.head_sha {
        Some(sha) if !required_checks.is_empty() => {
            crate::statuses::failing_required_checks(&view.repository.id, &pull.target_branch, sha).await?
        }
        _ => Vec::new(),
    };
    // A merged or closed request has no merge state left to show.
    let mergeability = pull
        .is_open()
        .then(|| summary.mergeability.as_ref().map(MergeabilityView::from))
        .flatten();
    let can_merge = pull.is_open()
        && view
            .user
            .as_ref()
            .is_some_and(|user| pull.can_merge(user, view.can_write()))
        && mergeability.as_ref().is_some_and(|state| state.mergeable)
        && !changes_requested
        && approvals >= u64::from(required_approvals)
        && !restricted_merge
        && failing_checks.is_empty();
    let can_review = pull.is_open()
        && !view.repository.is_archived()
        && view.user.as_ref().is_some_and(|user| user.id != pull.author_id);
    let can_request_reviewers = pull.is_open()
        && view
            .user
            .as_ref()
            .is_some_and(|user| user.id == pull.author_id || view.can_write());
    let reviewers: Vec<ReviewerView> = PullRequestReviewer::query()
        .filter(PullRequestReviewer::pull_request_id.eq(pull.id))
        .with(PullRequestReviewer::user)
        .with(PullRequestReviewer::requested_by)
        .order_by(PullRequestReviewer::id)
        .get()
        .await?
        .iter()
        .map(|request| ReviewerView {
            user: Profile::from(request.user.try_loaded().expect("review requests load their user")),
            requested_by: Profile::from(
                request
                    .requested_by
                    .try_loaded()
                    .expect("review requests load who asked"),
            ),
            requested_at: request.created_at,
        })
        .collect();

    let mut timeline: Vec<TimelineEntry> = vec![TimelineEntry::new(
        "opened",
        pull.created_at,
        Some(pull.author.try_loaded().expect("pull requests load their author")),
        "opened this pull request",
    )];
    let timeline_commits = if summary.commits.is_empty() {
        merged_commits(&view, &pull).await?
    } else {
        summary.commits.clone()
    };
    for commit in &timeline_commits {
        let at = laravel::time::Timestamp::from_second(commit.author.time).unwrap_or(pull.created_at);
        timeline
            .push(TimelineEntry::new("commit", at, None, commit.title.clone()).with_reference(commit.short_id.clone()));
    }
    for comment in &comment_rows {
        timeline.push(
            TimelineEntry::new(
                "comment",
                comment.created_at,
                Some(comment.user.try_loaded().expect("comments load their user")),
                "commented",
            )
            .with_body(references.render(&comment.body)),
        );
    }
    for review in &review_rows {
        let reviewer = review.user.try_loaded().expect("reviews load their user");
        let summary = match review.state {
            ReviewState::Approved => "approved this pull request",
            ReviewState::ChangesRequested => "requested changes",
        };
        let mut entry = TimelineEntry::new("review", review.updated_at, Some(reviewer), summary);
        if let Some(body) = review.body.as_deref() {
            entry = entry.with_body(references.render(body));
        }
        timeline.push(entry);
        if let Some(dismissed_at) = review.dismissed_at
            && let Some(dismissed_by) = review.dismissed_by.try_loaded().and_then(|user| user.as_ref())
        {
            timeline.push(TimelineEntry::new(
                "review_dismissed",
                dismissed_at,
                Some(dismissed_by),
                "dismissed a review",
            ));
        }
    }
    if let Some(merged_at) = pull.merged_at
        && let Some(merged_by) = pull.merged_by.try_loaded().and_then(|user| user.as_ref())
    {
        timeline.push(TimelineEntry::new(
            "merged",
            merged_at,
            Some(merged_by),
            format!("merged this pull request into {}", pull.target_branch),
        ));
    }
    let timeline = sorted(timeline);

    let pull_view = PullRequestView {
        id: pull.id,
        number: pull.number,
        title: pull.title.clone(),
        state: pull.state,
        body_html: pull.body.as_deref().map(|body| references.render(body)),
        author: Profile::from(pull.author.try_loaded().expect("pull requests load their author")),
        source_branch: pull.source_branch.clone(),
        target_branch: pull.target_branch.clone(),
        merge_commit: pull.merge_commit.clone(),
        merged_at: pull.merged_at,
        merged_by: pull
            .merged_by
            .try_loaded()
            .and_then(|user| user.as_ref())
            .map(Profile::from),
        created_at: pull.created_at,
        reactions: crate::reactions::chips_for(&pull_chips, pull.id),
    };

    Ok(inertia::render(
        "Repositories/PullRequestShow",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            pull_request => pull_view,
            comments,
            reviews,
            inline_comments,
            timeline,
            reviewers,
            can_request_reviewers,
            can_review,
            changes_requested,
            required_approvals,
            approvals,
            required_checks,
            failing_checks,
            commit_status => status,
            restricted_merge,
            commits => summary.commits,
            changes => summary.changes,
            mergeability,
            branch_missing => summary.branch_missing,
            can_edit => view.user.as_ref().is_some_and(|user| pull.can_edit(user, view.can_write())) && pull.state != PullRequestState::Merged,
            can_merge,
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn edit(
    auth: Auth<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let pull = find_pull_request(&view.repository, number).await?;
    ensure_can_edit(&view, &pull)?;

    Ok(inertia::render(
        "Repositories/PullRequestEdit",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            pull_request => PullRequestFields::from(&pull),
        },
    ))
}

#[derive(Serialize)]
pub struct PullRequestFields {
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
}

impl From<&PullRequest> for PullRequestFields {
    fn from(pull: &PullRequest) -> Self {
        Self {
            number: pull.number,
            title: pull.title.clone(),
            body: pull.body.clone(),
        }
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<UpdatePullRequest>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let mut pull = find_pull_request(&view.repository, number).await?;
    ensure_can_edit(&view, &pull)?;

    update!(pull {
        title: form.title.clone(),
        body: form.body.clone(),
    })
    .await?;

    Ok(redirect!(
        show,
        view.owner.username(),
        &view.repository.name,
        pull.number
    ))
}

pub async fn update_state(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<UpdatePullRequestState>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let mut pull = find_pull_request(&view.repository, number).await?;
    ensure_can_edit(&view, &pull)?;
    if pull.state == PullRequestState::Merged {
        invalid!(state => "A merged pull request can't be reopened.");
    }
    if form.state == PullRequestState::Merged {
        invalid!(state => "Use the merge button to merge a pull request.");
    }

    update!(pull { state: form.state }).await?;
    if form.state == PullRequestState::Closed {
        let mut recipients = notifications::owners(&view.owner).await?;
        if let Some(author) = User::first_where(User::id.eq(pull.author_id)).await? {
            recipients.push(author);
        }
        notifications::send(
            &view.repository,
            view.signed_in(),
            recipients,
            NotificationKind::PullRequestClosed,
            &pull.title,
            &notifications::path(&view.owner, &view.repository, "pulls", pull.number),
        )
        .await?;
        webhooks::dispatch(
            &view.repository,
            view.signed_in(),
            "pull_request_closed",
            serde_json::json!({
                "pull_request": {
                    "number": pull.number,
                    "title": pull.title,
                    "url": notifications::path(&view.owner, &view.repository, "pulls", pull.number),
                },
            }),
        )
        .await?;
    }

    Ok(Redirect::back().with(
        "status",
        match form.state {
            PullRequestState::Open => "Pull request reopened.",
            _ => "Pull request closed.",
        },
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if !view.can_administer() {
        laravel::abort!(403);
    }
    let pull = find_pull_request(&view.repository, number).await?;
    pull.delete().await?;

    Ok(redirect!(index, view.owner.username(), &view.repository.name))
}

pub async fn merge(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<MergePullRequest>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_open(&view)?;
    let mut pull = find_pull_request(&view.repository, number).await?;
    if !pull.is_open() {
        invalid!(merge => "This pull request is not open.");
    }
    if !pull.can_edit(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    let Some(strategy) = MergeStrategy::parse(&form.strategy) else {
        invalid!(strategy => "Pick a merge, squash or rebase merge.");
    };
    let changes_requested = PullRequestReview::query()
        .filter(
            PullRequestReview::pull_request_id.eq(pull.id)
                & PullRequestReview::state.eq(ReviewState::ChangesRequested)
                & PullRequestReview::dismissed_at.is_null(),
        )
        .exists()
        .await?;
    if changes_requested {
        invalid!(merge => "Changes were requested; address them or dismiss the review before merging.");
    }
    let (required_approvals, restricted_pushes) = protection_for(view.repository.id, &pull.target_branch).await?;
    if restricted_pushes && !view.can_administer() {
        invalid!(merge => format!(
            "`{}` only accepts merges from administrators.",
            pull.target_branch
        ));
    }
    if required_approvals > 0 {
        let approvals = PullRequestReview::query()
            .filter(
                PullRequestReview::pull_request_id.eq(pull.id)
                    & PullRequestReview::state.eq(ReviewState::Approved)
                    & PullRequestReview::dismissed_at.is_null(),
            )
            .count()
            .await?;
        if approvals < u64::from(required_approvals) {
            invalid!(merge => format!(
                "`{}` requires {required_approvals} approving review(s); this pull request has {approvals}.",
                pull.target_branch
            ));
        }
    }
    let required_checks = crate::statuses::required_checks(&view.repository.id, &pull.target_branch).await?;
    if !required_checks.is_empty()
        && let Some(sha) = source_head_sha(&view, &pull.source_branch).await?
    {
        let failing = crate::statuses::failing_required_checks(&view.repository.id, &pull.target_branch, &sha).await?;
        if !failing.is_empty() {
            invalid!(merge => format!(
                "Required status checks have not passed: {}.",
                failing.join(", ")
            ));
        }
    }

    let actor = merge::signature(&view.signed_in().name, &view.signed_in().email);
    let message = merge_message(&pull, strategy);
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let source = pull.source_branch.clone();
    let target = pull.target_branch.clone();
    let result = blocking(move || {
        let root = storage::root();
        let _lock = storage::RepositoryLock::acquire(&root, owner_id, repository_id, Duration::from_secs(10))?;
        let repo = engine::open(&root, owner_id, repository_id)?;

        merge::merge(&repo, &source, &target, strategy, &actor, &message)
    })
    .await;

    let outcome = match result {
        Ok(outcome) => outcome,
        Err(GitError::Conflict(paths)) => {
            invalid!(merge => format!("Cannot merge with conflicts in {}.", paths.join(", ")));
        }
        Err(error) => return Err(error.into()),
    };

    let now: Timestamp = laravel::now().into();
    update!(pull {
        state: PullRequestState::Merged,
        merged_at: Some(now),
        merged_by_id: Some(view.signed_in().id),
        merge_commit: Some(outcome.commit.to_string()),
    })
    .await?;
    let mut recipients = notifications::owners(&view.owner).await?;
    if let Some(author) = User::first_where(User::id.eq(pull.author_id)).await? {
        recipients.push(author);
    }
    notifications::send(
        &view.repository,
        view.signed_in(),
        recipients,
        NotificationKind::PullRequestMerged,
        &pull.title,
        &notifications::path(&view.owner, &view.repository, "pulls", pull.number),
    )
    .await?;
    webhooks::dispatch(
        &view.repository,
        view.signed_in(),
        "pull_request_merged",
        serde_json::json!({
            "pull_request": {
                "number": pull.number,
                "title": pull.title,
                "url": notifications::path(&view.owner, &view.repository, "pulls", pull.number),
            },
            "merge_commit": outcome.commit.to_string(),
        }),
    )
    .await?;

    Ok(
        redirect!(show, view.owner.username(), &view.repository.name, pull.number).with(
            "status",
            if outcome.fast_forward {
                "Pull request merged (fast-forward)."
            } else if strategy == MergeStrategy::Squash {
                "Pull request squash-merged."
            } else if strategy == MergeStrategy::Rebase {
                "Pull request rebased and merged."
            } else {
                "Pull request merged."
            },
        ),
    )
}

/// The full id of a branch head, when the branch exists.
async fn source_head_sha(view: &Access, branch: &str) -> laravel::Result<Option<String>> {
    let root = storage::root();
    let owner_id = view.repository.owner_id;
    let repository_id = view.repository.id;
    let branch = branch.to_owned();

    Ok(blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;

        Ok(engine::resolve_commit(&repo, &format!("refs/heads/{branch}"))?.map(|id| id.to_string()))
    })
    .await?)
}

/// Branch protection covering `branch`: the highest required approval count and whether
/// pushes and merges into it are admin-only.
async fn protection_for(repository_id: u64, branch: &str) -> laravel::Result<(u32, bool)> {
    let protections = BranchProtection::query()
        .filter(BranchProtection::repository_id.eq(repository_id))
        .get()
        .await?;
    let mut required_approvals = 0;
    let mut restricted = false;
    for protection in protections.iter().filter(|rule| rule.applies(branch)) {
        required_approvals = required_approvals.max(protection.required_approvals);
        restricted |= protection.restrict_pushes;
    }

    Ok((required_approvals, restricted))
}

/// Archived repositories are read-only.
fn ensure_open(view: &Access) -> laravel::Result<()> {
    if view.repository.is_archived() {
        laravel::abort!(403);
    }

    Ok(())
}

fn ensure_can_edit(view: &Access, pull: &PullRequest) -> laravel::Result<()> {
    if !pull.can_edit(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }

    Ok(())
}

async fn find_pull_request(repository: &Repository, number: i64) -> laravel::Result<PullRequest> {
    let Some(pull) =
        PullRequest::first_where(PullRequest::repository_id.eq(repository.id) & PullRequest::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(pull)
}

fn validated_branch(branch: &str, field: &str) -> laravel::Result<String> {
    let branch = branch.trim();
    let full = format!("refs/heads/{branch}");
    if branch.is_empty() || gix::validate::reference::name(full.as_bytes().as_bstr()).is_err() {
        if field == "source_branch" {
            invalid!(source_branch => "That isn't a valid branch name.");
        }
        invalid!(target_branch => "That isn't a valid branch name.");
    }

    Ok(branch.to_owned())
}

async fn ensure_branches_exist(view: &Access, source: &str, target: &str) -> laravel::Result<()> {
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let source = source.to_owned();
    let target = target.to_owned();
    let (has_source, has_target) = blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, owner_id, repository_id)?;
        let exists = |branch: &str| -> Result<bool, GitError> {
            Ok(engine::resolve_commit(&repo, &format!("refs/heads/{branch}"))?.is_some())
        };

        Ok((exists(&source)?, exists(&target)?))
    })
    .await?;

    if !has_source {
        invalid!(source_branch => "Pick a branch that exists in this repository.");
    }
    if !has_target {
        invalid!(target_branch => "Pick a branch that exists in this repository.");
    }

    Ok(())
}

async fn branch_names(view: &Access) -> laravel::Result<Vec<String>> {
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let mut names = blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, owner_id, repository_id)?;
        let names: Vec<String> = engine::branches(&repo)?
            .into_iter()
            .filter_map(|reference| reference.name.strip_prefix("refs/heads/").map(str::to_owned))
            .collect();

        Ok(names)
    })
    .await?;
    names.sort();

    Ok(names)
}

pub(super) struct GitSummary {
    pub(super) changes: Vec<FileChange>,
    pub(super) commits: Vec<CommitInfo>,
    pub(super) mergeability: Option<Mergeability>,
    pub(super) branch_missing: bool,
    /// Full id of the source branch head, when both branches exist.
    pub(super) head_sha: Option<String>,
}

/// The commits a merged pull request added, read back from its merge commit: everything reachable
/// from the second parent that the first parent doesn't already have. Squash and rebase merges
/// have no second parent and yield nothing here.
async fn merged_commits(view: &Access, pull: &PullRequest) -> laravel::Result<Vec<CommitInfo>> {
    let Some(merge_commit) = pull.merge_commit.clone() else {
        return Ok(Vec::new());
    };
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);

    blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, owner_id, repository_id)?;
        let merge_id: gix::hash::ObjectId = merge_commit
            .parse()
            .map_err(|_| GitError::invalid("the recorded merge commit is not an object id"))?;
        let commit = repo.find_commit(merge_id)?;
        let parents: Vec<gix::hash::ObjectId> = commit.parent_ids().map(|parent| parent.detach()).collect();
        match parents.as_slice() {
            [first, second, ..] => merge::commits_between(&repo, *second, *first),
            _ => Ok(Vec::new()),
        }
    })
    .await
    .map_err(Into::into)
}

pub(super) async fn git_summary(view: &Access, source: &str, target: &str) -> laravel::Result<GitSummary> {
    let owner_id = view.repository.owner_id;
    let repository_id = view.repository.id;
    let source = source.to_owned();
    let target = target.to_owned();

    Ok(blocking(move || {
        let root = storage::root();
        summarise(&root, owner_id, repository_id, &source, &target)
    })
    .await?)
}

fn summarise(
    root: &Path,
    owner_id: u64,
    repository_id: u64,
    source: &str,
    target: &str,
) -> Result<GitSummary, GitError> {
    let repo = engine::open(root, owner_id, repository_id)?;
    let source_head = engine::resolve_commit(&repo, &format!("refs/heads/{source}"))?;
    let target_head = engine::resolve_commit(&repo, &format!("refs/heads/{target}"))?;
    let (Some(source_head), Some(target_head)) = (source_head, target_head) else {
        return Ok(GitSummary {
            changes: Vec::new(),
            commits: Vec::new(),
            mergeability: None,
            branch_missing: true,
            head_sha: None,
        });
    };

    let mergeability = merge::mergeability(&repo, source, target)?;
    if mergeability == Mergeability::UpToDate {
        return Ok(GitSummary {
            changes: Vec::new(),
            commits: Vec::new(),
            mergeability: Some(mergeability),
            branch_missing: false,
            head_sha: Some(source_head.to_string()),
        });
    }

    let base = repo
        .merge_base(target_head, source_head)?
        .map(|id| id.detach())
        .unwrap_or(target_head);
    let changes = browse::diff_commits(&repo, Some(base), source_head)?;
    let commits = merge::commits_between(&repo, source_head, target_head)?;

    Ok(GitSummary {
        changes,
        commits,
        mergeability: Some(mergeability),
        branch_missing: false,
        head_sha: Some(source_head.to_string()),
    })
}

fn merge_message(pull: &PullRequest, strategy: MergeStrategy) -> String {
    match strategy {
        MergeStrategy::Squash | MergeStrategy::Rebase => format!("{} (#{})", pull.title, pull.number),
        MergeStrategy::Merge => {
            let mut message = format!("Merge pull request #{}: {}", pull.number, pull.title);
            if let Some(body) = pull.body.as_deref().map(str::trim).filter(|body| !body.is_empty()) {
                message.push_str("\n\n");
                message.push_str(body);
            }

            message
        }
    }
}
