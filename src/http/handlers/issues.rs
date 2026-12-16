use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::git::{blocking, storage, templates};
use crate::http::handlers::access::Access;
use crate::http::handlers::comments::CommentView;
use crate::http::handlers::profiles::Profile;
use crate::http::handlers::timeline::{TimelineEntry, sorted};
use crate::models::{Issue, IssueComment, IssueState, Label, Milestone, NotificationKind, Repository, User};
use crate::notifications;
use crate::reactions::ReactionChip;
use crate::support::references::References;
use crate::webhooks;

const PER_PAGE: usize = 25;

#[laravel::query]
#[derive(Serialize)]
pub struct IssueFilters {
    pub state: Option<IssueState>,
    pub label: Option<u64>,
    pub assignee: Option<u64>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
pub struct LabelChip {
    pub id: u64,
    pub name: String,
    pub color: String,
}

impl From<&Label> for LabelChip {
    fn from(label: &Label) -> Self {
        Self {
            id: label.id,
            name: label.name.clone(),
            color: label.color.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct MilestoneChip {
    pub id: u64,
    pub title: String,
    pub closed: bool,
}

impl From<&Milestone> for MilestoneChip {
    fn from(milestone: &Milestone) -> Self {
        Self {
            id: milestone.id,
            title: milestone.title.clone(),
            closed: milestone.is_closed(),
        }
    }
}

#[derive(Serialize)]
pub struct UserChip {
    pub id: u64,
    pub username: String,
    pub name: String,
}

impl From<&User> for UserChip {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            username: user.username.clone(),
            name: user.name.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct IssueRow {
    pub number: i64,
    pub title: String,
    pub state: IssueState,
    pub author: Profile,
    pub labels: Vec<LabelChip>,
    pub comment_count: u64,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct IssueView {
    pub id: u64,
    pub number: i64,
    pub title: String,
    pub state: IssueState,
    pub body_html: Option<String>,
    pub author: Profile,
    pub labels: Vec<LabelChip>,
    pub assignees: Vec<Profile>,
    pub milestone: Option<MilestoneChip>,
    pub created_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    pub reactions: Vec<ReactionChip>,
}

pub async fn index(
    auth: Auth<User>,
    Params((username, name)): Params<(String, String)>,
    Query(filters): Query<IssueFilters>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let repository = &view.repository;
    let state = filters.state.unwrap_or(IssueState::Open);

    let mut condition = Issue::repository_id.eq(repository.id) & Issue::state.eq(state);
    if let Some(label) = filters.label {
        condition &= Issue::labels.exists_where(Label::id.eq(label));
    }
    if let Some(assignee) = filters.assignee {
        condition &= Issue::assignees.exists_where(User::id.eq(assignee));
    }

    let offset = (filters.page as u64 - 1) * PER_PAGE as u64;
    let issues = Issue::query()
        .filter(condition)
        .with(Issue::author)
        .with(Issue::labels)
        .with_count(Issue::comments)
        .order_by(Issue::number.desc())
        .limit(PER_PAGE as u64 + 1)
        .offset(offset)
        .get()
        .await?;
    let has_more = issues.len() > PER_PAGE;

    let rows: Vec<IssueRow> = issues
        .into_iter()
        .take(PER_PAGE)
        .map(|issue| IssueRow {
            number: issue.number,
            title: issue.title,
            state: issue.state,
            author: Profile::from(issue.author.try_loaded().expect("issues load their author")),
            labels: issue.labels.iter().map(LabelChip::from).collect(),
            comment_count: issue.comments.count(),
            updated_at: issue.updated_at,
        })
        .collect();

    let open_count = Issue::query()
        .filter(Issue::repository_id.eq(repository.id) & Issue::state.eq(IssueState::Open))
        .count()
        .await?;
    let closed_count = Issue::query()
        .filter(Issue::repository_id.eq(repository.id) & Issue::state.eq(IssueState::Closed))
        .count()
        .await?;

    let labels = labels_for(repository).await?;
    let assignees: Vec<UserChip> = view.assignable_users().await?.iter().map(UserChip::from).collect();

    Ok(inertia::render(
        "Repositories/Issues",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            filters,
            issues => rows,
            has_more,
            open_count,
            closed_count,
            labels,
            assignees,
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn create(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }

    let labels = labels_for(&view.repository).await?;
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let branch = view.repository.default_branch.clone();
    let templates =
        blocking(move || templates::issue_templates(&storage::root(), owner_id, repository_id, &branch)).await?;

    Ok(inertia::render(
        "Repositories/IssueCreate",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            labels,
            templates,
            can_admin => view.can_administer(),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewIssue {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
    #[serde(default)]
    pub label_ids: Vec<u64>,
    #[serde(default)]
    pub assignee_ids: Vec<u64>,
    pub milestone_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateIssue {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
    #[serde(default)]
    pub label_ids: Vec<u64>,
    #[serde(default)]
    pub assignee_ids: Vec<u64>,
    pub milestone_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateIssueState {
    pub state: IssueState,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<NewIssue>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_open(&view)?;
    let repository = &view.repository;
    let labels = selected_labels(repository.id, &form.label_ids).await?;
    let assignees = selected_assignees(&view, &form.assignee_ids).await?;
    check_milestone(repository.id, form.milestone_id).await?;

    let number = Issue::next_number(repository.id).await?;
    let mut issue = create!(Issue {
        repository: repository,
        number: number,
        title: &form.title,
        body: form.body.clone(),
        state: IssueState::Open,
        author: view.signed_in(),
        closed_at: None,
    })
    .await?;
    if form.milestone_id.is_some() {
        update!(issue {
            milestone_id: form.milestone_id
        })
        .await?;
    }
    replace_labels(&issue, &labels).await?;
    replace_assignees(&issue, &assignees).await?;
    notifications::send(
        repository,
        view.signed_in(),
        notifications::owners(&view.owner).await?,
        NotificationKind::IssueOpened,
        &issue.title,
        &notifications::path(&view.owner, repository, "issues", issue.number),
    )
    .await?;
    notifications::send_mentions(
        repository,
        view.signed_in(),
        form.body.as_deref().unwrap_or_default(),
        &issue.title,
        &notifications::path(&view.owner, repository, "issues", issue.number),
    )
    .await?;
    webhooks::dispatch(
        repository,
        view.signed_in(),
        "issue_opened",
        serde_json::json!({
            "issue": {
                "number": issue.number,
                "title": issue.title,
                "url": notifications::path(&view.owner, repository, "issues", issue.number),
            },
        }),
    )
    .await?;

    Ok(redirect!(show, view.owner.username(), &repository.name, issue.number))
}

pub async fn show(
    auth: Auth<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let issue = find_issue(&view.repository, number).await?;

    let issue = Issue::query()
        .filter(Issue::id.eq(issue.id))
        .with(Issue::author)
        .with(Issue::milestone)
        .with(Issue::labels)
        .with(Issue::assignees)
        .with(Issue::comments.with(IssueComment::user))
        .first()
        .await?
        .expect("the issue was just found");

    let can_write = view.can_write();
    let signed_in = view.user.as_ref();

    let mut sources: Vec<&str> = Vec::new();
    if let Some(body) = issue.body.as_deref() {
        sources.push(body);
    }
    for comment in issue.comments.iter() {
        sources.push(&comment.body);
    }
    let references = References::build(&view.owner, &view.repository, &sources).await?;

    let mut timeline = vec![TimelineEntry::new(
        "opened",
        issue.created_at,
        Some(issue.author.try_loaded().expect("issues load their author")),
        "opened this issue",
    )];
    for comment in issue.comments.iter() {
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
    if let Some(closed_at) = issue.closed_at {
        timeline.push(TimelineEntry::new("closed", closed_at, None, "closed this issue"));
    }
    let timeline = sorted(timeline);

    let comment_ids: Vec<u64> = issue.comments.iter().map(|comment| comment.id).collect();
    let comment_chips = crate::reactions::chips("issue_comment", &comment_ids, signed_in).await?;
    let issue_chips = crate::reactions::chips("issue", &[issue.id], signed_in).await?;
    let comments: Vec<CommentView> = issue
        .comments
        .iter()
        .map(|comment| {
            let author = comment.user.try_loaded().expect("comments load their user");
            let can_delete = signed_in.is_some_and(|user| comment.can_delete(user, can_write));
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

    let issue_view = IssueView {
        id: issue.id,
        number: issue.number,
        title: issue.title.clone(),
        state: issue.state,
        body_html: issue.body.as_deref().map(|body| references.render(body)),
        author: Profile::from(issue.author.try_loaded().expect("issues load their author")),
        labels: issue.labels.iter().map(LabelChip::from).collect(),
        assignees: issue.assignees.iter().map(Profile::from).collect(),
        milestone: issue
            .milestone
            .try_loaded()
            .and_then(|milestone| milestone.as_ref())
            .map(MilestoneChip::from),
        created_at: issue.created_at,
        closed_at: issue.closed_at,
        reactions: crate::reactions::chips_for(&issue_chips, issue.id),
    };

    Ok(inertia::render(
        "Repositories/IssueShow",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            issue => issue_view,
            comments,
            timeline,
            can_edit => signed_in.is_some_and(|user| issue.can_edit(user, can_write)),
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn edit(
    auth: Auth<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_open(&view)?;
    let issue = find_issue(&view.repository, number).await?;
    ensure_can_edit(&view, &issue)?;

    let issue = Issue::query()
        .filter(Issue::id.eq(issue.id))
        .with(Issue::milestone)
        .with(Issue::labels)
        .with(Issue::assignees)
        .first()
        .await?
        .expect("the issue was just found");

    let labels = labels_for(&view.repository).await?;
    let milestones = milestones_for(&view.repository).await?;
    let assignees: Vec<UserChip> = view.assignable_users().await?.iter().map(UserChip::from).collect();

    Ok(inertia::render(
        "Repositories/IssueEdit",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            issue => issue_fields(&issue),
            labels,
            milestones,
            assignees,
            can_admin => view.can_administer(),
        },
    ))
}

#[derive(Serialize)]
pub struct IssueFields {
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub label_ids: Vec<u64>,
    pub assignee_ids: Vec<u64>,
    pub milestone_id: Option<u64>,
}

fn issue_fields(issue: &Issue) -> IssueFields {
    IssueFields {
        number: issue.number,
        title: issue.title.clone(),
        body: issue.body.clone(),
        label_ids: issue.labels.iter().map(|label| label.id).collect(),
        assignee_ids: issue.assignees.iter().map(|user| user.id).collect(),
        milestone_id: issue.milestone_id,
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<UpdateIssue>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_open(&view)?;
    let mut issue = find_issue(&view.repository, number).await?;
    ensure_can_edit(&view, &issue)?;

    let labels = selected_labels(view.repository.id, &form.label_ids).await?;
    let assignees = selected_assignees(&view, &form.assignee_ids).await?;
    check_milestone(view.repository.id, form.milestone_id).await?;

    update!(issue {
        title: form.title.clone(),
        body: form.body.clone(),
        milestone_id: form.milestone_id,
    })
    .await?;
    replace_labels(&issue, &labels).await?;
    replace_assignees(&issue, &assignees).await?;

    Ok(redirect!(
        show,
        view.owner.username(),
        &view.repository.name,
        issue.number
    ))
}

pub async fn update_state(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<UpdateIssueState>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_open(&view)?;
    let mut issue = find_issue(&view.repository, number).await?;
    ensure_can_edit(&view, &issue)?;

    let closed_at: Option<Timestamp> = match form.state {
        IssueState::Closed => Some(laravel::now().into()),
        IssueState::Open => None,
    };
    update!(issue {
        state: form.state,
        closed_at: closed_at,
    })
    .await?;
    if form.state == IssueState::Closed {
        let mut recipients = notifications::owners(&view.owner).await?;
        if let Some(author) = User::first_where(User::id.eq(issue.author_id)).await? {
            recipients.push(author);
        }
        notifications::send(
            &view.repository,
            view.signed_in(),
            recipients,
            NotificationKind::IssueClosed,
            &issue.title,
            &notifications::path(&view.owner, &view.repository, "issues", issue.number),
        )
        .await?;
        webhooks::dispatch(
            &view.repository,
            view.signed_in(),
            "issue_closed",
            serde_json::json!({
                "issue": {
                    "number": issue.number,
                    "title": issue.title,
                    "url": notifications::path(&view.owner, &view.repository, "issues", issue.number),
                },
            }),
        )
        .await?;
    }

    Ok(Redirect::back().with(
        "status",
        match form.state {
            IssueState::Closed => "Issue closed.",
            IssueState::Open => "Issue reopened.",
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
    let issue = find_issue(&view.repository, number).await?;
    issue.delete().await?;

    Ok(redirect!(index, view.owner.username(), &view.repository.name))
}

/// Archived repositories are read-only.
fn ensure_open(view: &Access) -> laravel::Result<()> {
    if view.repository.is_archived() {
        laravel::abort!(403);
    }

    Ok(())
}

fn ensure_can_edit(view: &Access, issue: &Issue) -> laravel::Result<()> {
    if !issue.can_edit(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }

    Ok(())
}

async fn find_issue(repository: &Repository, number: i64) -> laravel::Result<Issue> {
    let Some(issue) = Issue::first_where(Issue::repository_id.eq(repository.id) & Issue::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(issue)
}

async fn labels_for(repository: &Repository) -> laravel::Result<Vec<LabelChip>> {
    let labels = Label::query()
        .filter(Label::repository_id.eq(repository.id))
        .order_by(Label::name)
        .get()
        .await?;

    Ok(labels.iter().map(LabelChip::from).collect())
}

async fn milestones_for(repository: &Repository) -> laravel::Result<Vec<MilestoneChip>> {
    let milestones = Milestone::query()
        .filter(Milestone::repository_id.eq(repository.id))
        .order_by(Milestone::title)
        .get()
        .await?;

    Ok(milestones.iter().map(MilestoneChip::from).collect())
}

/// Every selected label must belong to this repository.
async fn selected_labels(repository_id: u64, ids: &[u64]) -> laravel::Result<Vec<Label>> {
    let ids = dedupe(ids);
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let labels = Label::query()
        .filter(Label::repository_id.eq(repository_id) & Label::id.is_in(ids.clone()))
        .get()
        .await?;
    if labels.len() != ids.len() {
        invalid!(label_ids => "One of the selected labels doesn't belong to this repository.");
    }

    Ok(labels)
}

/// Only the owner and collaborators can be assigned.
async fn selected_assignees(view: &Access, ids: &[u64]) -> laravel::Result<Vec<User>> {
    let ids = dedupe(ids);
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let selected: Vec<User> = view
        .assignable_users()
        .await?
        .into_iter()
        .filter(|user| ids.contains(&user.id))
        .collect();
    if selected.len() != ids.len() {
        invalid!(
            assignee_ids => "Only the repository owner and collaborators can be assigned."
        );
    }

    Ok(selected)
}

async fn check_milestone(repository_id: u64, id: Option<u64>) -> laravel::Result<()> {
    let Some(id) = id else {
        return Ok(());
    };
    if Milestone::first_where(Milestone::id.eq(id) & Milestone::repository_id.eq(repository_id))
        .await?
        .is_none()
    {
        invalid!(milestone_id => "That milestone doesn't belong to this repository.");
    }

    Ok(())
}

fn dedupe(ids: &[u64]) -> Vec<u64> {
    let mut unique = ids.to_vec();
    unique.sort_unstable();
    unique.dedup();
    unique
}

async fn replace_labels(issue: &Issue, labels: &[Label]) -> laravel::Result<()> {
    let ids: Vec<u64> = labels.iter().map(|label| label.id).collect();
    issue.labels().sync(ids).await?;

    Ok(())
}

async fn replace_assignees(issue: &Issue, assignees: &[User]) -> laravel::Result<()> {
    let ids: Vec<u64> = assignees.iter().map(|user| user.id).collect();
    issue.assignees().sync(ids).await?;

    Ok(())
}
