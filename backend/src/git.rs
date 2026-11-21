use crate::AppState;
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use common::{
    ConflictFile, ConflictResolution, FileStatus, GitStatusResponse, HistoryEntry, HistoryResponse,
    ResolveConflictRequest, ResolveConflictResponse, SyncRequest, SyncResponse, WikiPage,
};
use git2::{Repository, Status, StatusOptions};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct GitState {
    pub repo_path: PathBuf,
    pub write_lock: Arc<Mutex<()>>,
}

impl GitState {
    pub fn new(repo_path: PathBuf) -> Self {
        ensure_git_exclude_webwiki(&repo_path);
        Self {
            repo_path,
            write_lock: Arc::new(Mutex::new(())),
        }
    }
}

pub fn is_internal_git_path(path: &str) -> bool {
    let p = std::path::Path::new(path);
    p.starts_with(".webwiki") || p.starts_with(".git")
}

pub fn ensure_git_exclude_webwiki(repo_path: &std::path::Path) {
    let git_dir = repo_path.join(".git");
    if git_dir.is_dir() {
        let info_dir = git_dir.join("info");
        let _ = std::fs::create_dir_all(&info_dir);
        let exclude_path = info_dir.join("exclude");
        let content = std::fs::read_to_string(&exclude_path).unwrap_or_default();
        if !content
            .lines()
            .any(|l| l.trim() == ".webwiki" || l.trim() == ".webwiki/")
        {
            use std::io::Write;
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&exclude_path)
            {
                if !content.is_empty() && !content.ends_with('\n') {
                    let _ = writeln!(file);
                }
                let _ = writeln!(file, ".webwiki/");
            }
        }
    }
}

pub fn git_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/status", get(get_status))
        .route("/pull", post(pull_changes))
        .route("/sync", post(sync_changes))
        .route("/resolve", post(resolve_conflicts))
        .route("/history/{*path}", get(get_history))
}

/// Sanitize git error messages so credentials or tokens in URLs/env are never exposed to clients.
pub fn sanitize_git_error(raw: &str) -> String {
    let mut sanitized = raw.to_string();
    if let Ok(token) = std::env::var("GIT_TOKEN") {
        let trimmed = token.trim();
        if !trimmed.is_empty() {
            sanitized = sanitized.replace(trimmed, "[REDACTED]");
        }
    }
    if let Ok(re) = regex::Regex::new(r"(https?://)([^/@\s]+@)") {
        sanitized = re.replace_all(&sanitized, "${1}***@").into_owned();
    }
    sanitized
}

fn build_remote_callbacks() -> git2::RemoteCallbacks<'static> {
    let mut callbacks = git2::RemoteCallbacks::new();
    let env_token = std::env::var("GIT_TOKEN").ok();
    let env_username = std::env::var("GIT_USERNAME").ok();
    let mut auth_attempts = 0usize;

    callbacks.credentials(move |_url, username_from_url, _allowed_types| {
        auth_attempts += 1;
        if auth_attempts > 1 {
            return Err(git2::Error::from_str(
                "Authentication failed (invalid GIT_TOKEN or credentials)",
            ));
        }

        let username = env_username
            .as_deref()
            .or(username_from_url)
            .unwrap_or("git");

        if let Some(token) = &env_token {
            git2::Cred::userpass_plaintext(username, token.trim())
        } else {
            Err(git2::Error::from_str(
                "No GIT_TOKEN provided in environment",
            ))
        }
    });

    callbacks
}

fn resolve_signature<'a>(
    author_name: Option<&str>,
    author_email: Option<&str>,
) -> Result<git2::Signature<'a>, String> {
    let env_name = std::env::var("GIT_AUTHOR_NAME").ok();
    let env_email = std::env::var("GIT_AUTHOR_EMAIL").ok();

    let name = author_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| env_name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .unwrap_or("Wiki User");

    let email = author_email
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            env_email
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("wiki@local");

    git2::Signature::now(name, email).map_err(|e| format!("Failed to create signature: {}", e))
}

fn stage_all_and_commit(
    repo: &Repository,
    author_name: Option<&str>,
    author_email: Option<&str>,
    message: Option<&str>,
) -> Result<bool, String> {
    let mut opts = StatusOptions::new();
    opts.include_untracked(true).recurse_untracked_dirs(true);

    let statuses = repo
        .statuses(Some(&mut opts))
        .map_err(|e| format!("Failed to read git status: {}", e))?;

    let mut changed_paths = Vec::new();
    for entry in statuses.iter() {
        let path = entry.path().unwrap_or("").to_string();
        if path.is_empty() || is_internal_git_path(&path) {
            continue;
        }
        changed_paths.push((path, entry.status()));
    }

    if changed_paths.is_empty() {
        return Ok(false);
    }

    let mut index = repo
        .index()
        .map_err(|e| format!("Failed to get index: {}", e))?;

    for (path, status) in changed_paths {
        let p = std::path::Path::new(&path);
        if status.contains(Status::WT_DELETED) || status.contains(Status::INDEX_DELETED) {
            // If a file was deleted on disk, remove it from the index; ignore if untracked.
            let _ = index.remove_path(p);
        } else {
            index
                .add_path(p)
                .map_err(|e| format!("Failed to stage '{}': {}", path, e))?;
        }
    }

    index
        .write()
        .map_err(|e| format!("Failed to write index: {}", e))?;
    let tree_id = index
        .write_tree()
        .map_err(|e| format!("Failed to write tree: {}", e))?;
    let tree = repo
        .find_tree(tree_id)
        .map_err(|e| format!("Failed to find tree: {}", e))?;

    let signature = resolve_signature(author_name, author_email)?;
    let commit_msg = message
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Auto-sync wiki changes");

    let parent_commit = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent_commit.iter().collect();

    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        commit_msg,
        &tree,
        &parents,
    )
    .map_err(|e| format!("Failed to commit: {}", e))?;

    Ok(true)
}

fn compute_conflict_diff(path: &str, local: &[u8], remote: &[u8]) -> String {
    let p = std::path::Path::new(path);
    match git2::Patch::from_buffers(local, Some(p), remote, Some(p), None) {
        Ok(mut patch) => match patch.to_buf() {
            Ok(buf) => String::from_utf8_lossy(&buf).into_owned(),
            Err(_) => String::new(),
        },
        Err(_) => String::new(),
    }
}

fn read_index_entry_bytes(repo: &Repository, entry: Option<git2::IndexEntry>) -> Vec<u8> {
    match entry {
        Some(e) => repo
            .find_blob(e.id)
            .map(|b| b.content().to_vec())
            .unwrap_or_default(),
        None => Vec::new(),
    }
}

fn fetch_and_merge(
    repo: &Repository,
    author_name: Option<&str>,
    author_email: Option<&str>,
) -> Result<Result<(), Vec<ConflictFile>>, String> {
    let mut remote = match repo.find_remote("origin") {
        Ok(r) => r,
        Err(_) => return Ok(Ok(())), // Local-only repository without origin remote
    };

    let mut fetch_options = git2::FetchOptions::new();
    fetch_options.remote_callbacks(build_remote_callbacks());

    remote
        .fetch(&[] as &[&str], Some(&mut fetch_options), None)
        .map_err(|e| sanitize_git_error(&format!("Git fetch failed: {}", e)))?;

    let head = match repo.head() {
        Ok(h) => h,
        Err(e) if e.code() == git2::ErrorCode::UnbornBranch => return Ok(Ok(())),
        Err(e) => return Err(format!("Failed to get HEAD: {}", e)),
    };

    let head_name = head.name().ok_or_else(|| "HEAD has no name".to_string())?;

    let upstream_name_buf = match repo.branch_upstream_name(head_name) {
        Ok(name) => name,
        Err(_) => return Ok(Ok(())), // No upstream tracking branch configured
    };

    let upstream_name = upstream_name_buf
        .as_str()
        .ok_or_else(|| "Upstream name not valid UTF-8".to_string())?;

    let upstream_ref = match repo.find_reference(upstream_name) {
        Ok(r) => r,
        Err(_) => return Ok(Ok(())),
    };

    let fetch_commit = repo
        .reference_to_annotated_commit(&upstream_ref)
        .map_err(|e| format!("Failed to get annotated commit for upstream: {}", e))?;

    let analysis = repo
        .merge_analysis(&[&fetch_commit])
        .map_err(|e| format!("Merge analysis failed: {}", e))?;

    if analysis.0.is_up_to_date() {
        return Ok(Ok(()));
    } else if analysis.0.is_fast_forward() {
        let mut reference = repo
            .head()
            .and_then(|r| r.resolve())
            .map_err(|e| format!("Failed to find/resolve HEAD: {}", e))?;
        let name = reference.name().unwrap_or("HEAD").to_string();
        let msg = format!(
            "Fast-Forward: Setting {} to id: {}",
            name,
            fetch_commit.id()
        );
        reference
            .set_target(fetch_commit.id(), &msg)
            .map_err(|e| format!("Failed to set HEAD target: {}", e))?;
        repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))
            .map_err(|e| format!("Failed to checkout HEAD: {}", e))?;
    } else if analysis.0.is_normal() {
        let head_commit = repo
            .head()
            .and_then(|h| h.peel_to_commit())
            .map_err(|e| format!("Failed to get HEAD commit: {}", e))?;

        repo.merge(&[&fetch_commit], None, None)
            .map_err(|e| format!("Merge failed: {}", e))?;

        let mut index = repo
            .index()
            .map_err(|e| format!("Failed to get index: {}", e))?;

        if index.has_conflicts() {
            let mut conflicts = Vec::new();
            if let Ok(conflict_iter) = index.conflicts() {
                for conflict in conflict_iter.flatten() {
                    let path_bytes = conflict
                        .our
                        .as_ref()
                        .or(conflict.their.as_ref())
                        .or(conflict.ancestor.as_ref())
                        .map(|e| e.path.clone())
                        .unwrap_or_default();
                    let path = String::from_utf8_lossy(&path_bytes).into_owned();
                    let local_bytes = read_index_entry_bytes(repo, conflict.our);
                    let remote_bytes = read_index_entry_bytes(repo, conflict.their);
                    let diff = compute_conflict_diff(&path, &local_bytes, &remote_bytes);

                    conflicts.push(ConflictFile {
                        path,
                        local_content: String::from_utf8_lossy(&local_bytes).into_owned(),
                        remote_content: String::from_utf8_lossy(&remote_bytes).into_owned(),
                        diff,
                    });
                }
            }

            // Restore repository out of MERGING state so normal operations aren't wedged
            let _ = repo.cleanup_state();
            let _ = repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()));

            return Ok(Err(conflicts));
        }

        let signature = resolve_signature(author_name, author_email)?;
        let tree_id = index
            .write_tree()
            .map_err(|e| format!("Failed to write tree: {}", e))?;
        let tree = repo
            .find_tree(tree_id)
            .map_err(|e| format!("Failed to find tree: {}", e))?;

        let fetch_commit_obj = repo
            .find_commit(fetch_commit.id())
            .map_err(|e| format!("Failed to find fetch commit: {}", e))?;
        let parents = vec![&head_commit, &fetch_commit_obj];

        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "Merge remote-tracking branch 'origin/HEAD'",
            &tree,
            &parents,
        )
        .map_err(|e| format!("Failed to create merge commit: {}", e))?;

        repo.cleanup_state()
            .map_err(|e| format!("Failed to cleanup state: {}", e))?;
    } else {
        return Err("Merge analysis returned unsupported result".to_string());
    }

    Ok(Ok(()))
}

fn push_head(repo: &Repository) -> Result<(), String> {
    let mut remote = match repo.find_remote("origin") {
        Ok(r) => r,
        Err(_) => return Ok(()),
    };

    let head = match repo.head() {
        Ok(h) => h,
        Err(e) if e.code() == git2::ErrorCode::UnbornBranch => return Ok(()),
        Err(e) => return Err(format!("Failed to get HEAD: {}", e)),
    };

    let branch_name = head.shorthand().ok_or("Failed to get branch name")?;
    let refspec = format!("refs/heads/{}:refs/heads/{}", branch_name, branch_name);

    let mut push_options = git2::PushOptions::new();
    push_options.remote_callbacks(build_remote_callbacks());

    remote
        .push(&[&refspec], Some(&mut push_options))
        .map_err(|e| sanitize_git_error(&format!("Git push failed: {}", e)))?;

    Ok(())
}

pub async fn sync_repo(
    git_state: &GitState,
    req: SyncRequest,
    do_push: bool,
) -> (StatusCode, Json<SyncResponse>) {
    let _lock = git_state.write_lock.lock().await;
    let repo_path = git_state.repo_path.clone();

    let result = tokio::task::spawn_blocking(
        move || -> Result<(StatusCode, Json<SyncResponse>), String> {
            let repo = Repository::open(&repo_path)
                .map_err(|e| format!("Failed to open repository: {}", e))?;

        let committed = stage_all_and_commit(
            &repo,
            req.author_name.as_deref(),
            req.author_email.as_deref(),
            req.message.as_deref(),
        )?;

        match fetch_and_merge(&repo, req.author_name.as_deref(), req.author_email.as_deref())? {
            Ok(()) => {}
            Err(conflicts) => {
                return Ok((
                    StatusCode::CONFLICT,
                    Json(SyncResponse {
                        synced: false,
                        message: "Merge conflict detected. Choose local or remote changes to resolve."
                            .to_string(),
                        conflicts,
                    }),
                ));
            }
        }

        if do_push {
            let (ahead, _) = calculate_commits_ahead_behind(&repo).unwrap_or((1, 0));
            if committed || ahead > 0 {
                push_head(&repo)?;
            }
        }

        Ok((
            StatusCode::OK,
            Json(SyncResponse {
                synced: true,
                message: if do_push {
                    "Synced with remote".to_string()
                } else {
                    "Pulled latest from remote".to_string()
                },
                conflicts: Vec::new(),
            }),
        ))
    })
    .await;

    match result {
        Ok(Ok(resp)) => resp,
        Ok(Err(err)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(SyncResponse {
                synced: false,
                message: sanitize_git_error(&err),
                conflicts: Vec::new(),
            }),
        ),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(SyncResponse {
                synced: false,
                message: format!("Task join error: {}", err),
                conflicts: Vec::new(),
            }),
        ),
    }
}

async fn get_status(
    State(state): State<Arc<AppState>>,
    Path(volume): Path<String>,
) -> Result<Json<GitStatusResponse>, StatusCode> {
    let git_state = state.git_states.get(&volume).ok_or(StatusCode::NOT_FOUND)?;
    let _lock = git_state.write_lock.lock().await;
    let repo_path = git_state.repo_path.clone();

    let result = tokio::task::spawn_blocking(move || {
        let repo = Repository::open(&repo_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        let mut opts = StatusOptions::new();
        opts.include_untracked(true);

        let statuses = repo
            .statuses(Some(&mut opts))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let mut file_statuses = Vec::new();
        for entry in statuses.iter() {
            let path = entry.path().unwrap_or("").to_string();
            if is_internal_git_path(&path) {
                continue;
            }
            let status = entry.status();

            let status_str = if status.contains(Status::INDEX_NEW)
                || status.contains(Status::WT_NEW)
            {
                "New"
            } else if status.contains(Status::INDEX_MODIFIED)
                || status.contains(Status::WT_MODIFIED)
            {
                "Modified"
            } else if status.contains(Status::INDEX_DELETED) || status.contains(Status::WT_DELETED)
            {
                "Deleted"
            } else if status.contains(Status::INDEX_RENAMED) || status.contains(Status::WT_RENAMED)
            {
                "Renamed"
            } else {
                "Unknown"
            };

            file_statuses.push(FileStatus {
                path,
                status: status_str.to_string(),
            });
        }

        let (commits_ahead, commits_behind) = match calculate_commits_ahead_behind(&repo) {
            Ok(counts) => counts,
            Err(e)
                if e.code() == git2::ErrorCode::UnbornBranch
                    || e.code() == git2::ErrorCode::NotFound =>
            {
                (0, 0)
            }
            Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
        };

        Ok(Json(GitStatusResponse {
            files: file_statuses,
            commits_ahead,
            commits_behind,
        }))
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    result
}

fn calculate_commits_ahead_behind(repo: &Repository) -> Result<(usize, usize), git2::Error> {
    let head = repo.head()?;
    let head_oid = head
        .target()
        .ok_or_else(|| git2::Error::from_str("HEAD not a ref"))?;

    let head_name = head
        .name()
        .ok_or_else(|| git2::Error::from_str("HEAD has no name"))?;

    let upstream_name_buf = match repo.branch_upstream_name(head_name) {
        Ok(name) => name,
        Err(_) => return Ok((0, 0)),
    };

    let upstream_name = upstream_name_buf
        .as_str()
        .ok_or_else(|| git2::Error::from_str("Upstream name not valid UTF-8"))?;

    let upstream = repo.find_reference(upstream_name)?;

    let upstream_oid = upstream
        .target()
        .ok_or_else(|| git2::Error::from_str("Upstream not a ref"))?;

    repo.graph_ahead_behind(head_oid, upstream_oid)
}

async fn pull_changes(
    State(state): State<Arc<AppState>>,
    Path(volume): Path<String>,
) -> (StatusCode, Json<SyncResponse>) {
    let git_state = match state.git_states.get(&volume) {
        Some(g) => g,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(SyncResponse {
                    synced: false,
                    message: "Volume not found".to_string(),
                    conflicts: Vec::new(),
                }),
            )
        }
    };

    sync_repo(git_state, SyncRequest::default(), false).await
}

async fn sync_changes(
    State(state): State<Arc<AppState>>,
    Path(volume): Path<String>,
    body: Bytes,
) -> (StatusCode, Json<SyncResponse>) {
    let git_state = match state.git_states.get(&volume) {
        Some(g) => g,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(SyncResponse {
                    synced: false,
                    message: "Volume not found".to_string(),
                    conflicts: Vec::new(),
                }),
            )
        }
    };

    let req: SyncRequest = serde_json::from_slice(&body).unwrap_or_default();
    sync_repo(git_state, req, true).await
}

async fn resolve_conflicts(
    State(state): State<Arc<AppState>>,
    Path(volume): Path<String>,
    Json(payload): Json<ResolveConflictRequest>,
) -> Result<Json<ResolveConflictResponse>, (StatusCode, String)> {
    let git_state = state
        .git_states
        .get(&volume)
        .ok_or((StatusCode::NOT_FOUND, "Volume not found".to_string()))?;
    let _lock = git_state.write_lock.lock().await;
    let repo_path = git_state.repo_path.clone();

    let result = tokio::task::spawn_blocking(move || {
        let repo = Repository::open(&repo_path).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to open repository: {}", e),
            )
        })?;

        let mut remote = repo.find_remote("origin").map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to find remote 'origin': {}", e),
            )
        })?;

        let mut fetch_options = git2::FetchOptions::new();
        fetch_options.remote_callbacks(build_remote_callbacks());
        remote
            .fetch(&[] as &[&str], Some(&mut fetch_options), None)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    sanitize_git_error(&format!("Git fetch failed: {}", e)),
                )
            })?;

        let head = repo.head().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to get HEAD: {}", e),
            )
        })?;
        let head_name = head.name().ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "HEAD has no name".to_string(),
        ))?;
        let upstream_name_buf = repo.branch_upstream_name(head_name).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to get upstream branch: {}", e),
            )
        })?;
        let upstream_name = upstream_name_buf.as_str().ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "Upstream name not valid UTF-8".to_string(),
        ))?;
        let upstream_ref = repo.find_reference(upstream_name).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to find upstream ref: {}", e),
            )
        })?;
        let fetch_commit = repo
            .reference_to_annotated_commit(&upstream_ref)
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to annotate upstream commit: {}", e),
                )
            })?;

        let head_commit = head.peel_to_commit().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to peel HEAD commit: {}", e),
            )
        })?;

        repo.merge(&[&fetch_commit], None, None).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Merge failed: {}", e),
            )
        })?;

        let mut index = repo.index().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to get index: {}", e),
            )
        })?;

        let mut resolved_paths = Vec::new();
        if index.has_conflicts() {
            let conflicts: Vec<_> = index
                .conflicts()
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        format!("Failed to iterate conflicts: {}", e),
                    )
                })?
                .flatten()
                .collect();

            for conflict in conflicts {
                let path_bytes = conflict
                    .our
                    .as_ref()
                    .or(conflict.their.as_ref())
                    .or(conflict.ancestor.as_ref())
                    .map(|e| e.path.clone())
                    .unwrap_or_default();
                let path_str = String::from_utf8_lossy(&path_bytes).into_owned();

                let choice = payload
                    .resolutions
                    .get(&path_str)
                    .cloned()
                    .unwrap_or(ConflictResolution::Ours);

                let chosen_entry = match choice {
                    ConflictResolution::Ours => conflict.our,
                    ConflictResolution::Theirs => conflict.their,
                };

                let file_path = repo_path.join(&path_str);
                if let Some(entry) = chosen_entry {
                    let blob = repo.find_blob(entry.id).map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("Failed to read blob for '{}': {}", path_str, e),
                        )
                    })?;
                    if let Some(parent) = file_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    std::fs::write(&file_path, blob.content()).map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("Failed to write '{}': {}", path_str, e),
                        )
                    })?;
                    index
                        .add_path(std::path::Path::new(&path_str))
                        .map_err(|e| {
                            (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                format!("Failed to stage resolved '{}': {}", path_str, e),
                            )
                        })?;
                    resolved_paths.push(path_str);
                } else {
                    if file_path.exists() {
                        let _ = std::fs::remove_file(&file_path);
                    }
                    let _ = index.remove_all([&path_str].iter(), None);
                }
            }
        }

        index.write().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to write index: {}", e),
            )
        })?;
        let tree_id = index.write_tree().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to write tree: {}", e),
            )
        })?;
        let tree = repo.find_tree(tree_id).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to find tree: {}", e),
            )
        })?;

        let signature = resolve_signature(
            payload.author_name.as_deref(),
            payload.author_email.as_deref(),
        )
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

        let fetch_commit_obj = repo.find_commit(fetch_commit.id()).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to find fetch commit: {}", e),
            )
        })?;
        let parents = vec![&head_commit, &fetch_commit_obj];

        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "Merge remote-tracking branch 'origin/HEAD' (resolved conflicts)",
            &tree,
            &parents,
        )
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to create merge commit: {}", e),
            )
        })?;

        repo.cleanup_state().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to cleanup merge state: {}", e),
            )
        })?;

        push_head(&repo).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

        let mut resolved_files = Vec::new();
        for p in resolved_paths {
            let content = std::fs::read_to_string(repo_path.join(&p)).unwrap_or_default();
            resolved_files.push(WikiPage { path: p, content });
        }

        Ok(Json(ResolveConflictResponse {
            resolved_files,
            message: "Conflicts resolved and pushed".to_string(),
        }))
    })
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Task join error: {}", e),
        )
    })?;

    result
}

async fn get_history(
    State(state): State<Arc<AppState>>,
    Path((volume, path)): Path<(String, String)>,
) -> Result<Json<HistoryResponse>, (StatusCode, String)> {
    if !path.is_empty() && crate::is_forbidden_path(&path) {
        return Err((StatusCode::FORBIDDEN, "Invalid path".to_string()));
    }

    let git_state = state
        .git_states
        .get(&volume)
        .ok_or((StatusCode::NOT_FOUND, "Volume not found".to_string()))?;

    let repo_path = git_state.repo_path.clone();
    let target_path = path.trim_start_matches('/').to_string();

    let result = tokio::task::spawn_blocking(move || {
        let repo = Repository::open(&repo_path).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to open repository: {}", e),
            )
        })?;

        let mut revwalk = repo.revwalk().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to create revwalk: {}", e),
            )
        })?;

        revwalk.push_head().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to push HEAD to revwalk: {}", e),
            )
        })?;

        let mut entries = Vec::new();
        let target_path_obj = std::path::Path::new(&target_path);

        for oid in revwalk {
            let oid = oid.map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to iterate revwalk: {}", e),
                )
            })?;

            let commit = repo.find_commit(oid).map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to find commit: {}", e),
                )
            })?;

            let mut modifies_file = false;

            if target_path.is_empty() {
                modifies_file = true;
            } else {
                let tree = commit.tree().map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        format!("Failed to get commit tree: {}", e),
                    )
                })?;

                let parent_tree = if commit.parent_count() > 0 {
                    let parent = commit.parent(0).map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("Failed to get commit parent: {}", e),
                        )
                    })?;
                    Some(parent.tree().map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("Failed to get parent tree: {}", e),
                        )
                    })?)
                } else {
                    None
                };

                let mut diff_opts = git2::DiffOptions::new();
                diff_opts.pathspec(target_path_obj);

                let diff = repo
                    .diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), Some(&mut diff_opts))
                    .map_err(|e| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("Failed to compute diff: {}", e),
                        )
                    })?;

                if diff.deltas().len() > 0 {
                    modifies_file = true;
                }
            }

            if modifies_file {
                let author = commit.author();
                let author_name = author.name().unwrap_or("Unknown").to_string();
                let author_email = author.email().unwrap_or("").to_string();
                let message = commit.message().unwrap_or("").to_string();
                let timestamp = commit.time().seconds();

                entries.push(HistoryEntry {
                    commit_hash: oid.to_string(),
                    author_name,
                    author_email,
                    message,
                    timestamp,
                });
            }
        }

        Ok(Json(HistoryResponse { entries }))
    })
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Task join error: {}", e),
        )
    })?;

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_is_internal_git_path() {
        assert!(is_internal_git_path(".webwiki"));
        assert!(is_internal_git_path(".webwiki/sessions"));
        assert!(is_internal_git_path(".webwiki/sessions/abc.json"));
        assert!(is_internal_git_path(".git"));
        assert!(is_internal_git_path(".git/config"));

        // Legitimate user dotfiles must NOT be treated as internal git paths
        assert!(!is_internal_git_path(".gitignore"));
        assert!(!is_internal_git_path(".gitattributes"));
        assert!(!is_internal_git_path(".gitmodules"));
        assert!(!is_internal_git_path(".github/workflows/deploy.yml"));
        assert!(!is_internal_git_path("normal.md"));
        assert!(!is_internal_git_path("subfolder/note.md"));
    }

    #[test]
    fn test_ensure_git_exclude_webwiki() {
        let dir = tempdir().unwrap();
        let git_dir = dir.path().join(".git");
        let info_dir = git_dir.join("info");
        std::fs::create_dir_all(&info_dir).unwrap();
        let exclude_file = info_dir.join("exclude");

        // Write existing content without trailing newline
        std::fs::write(&exclude_file, "some-pattern").unwrap();

        ensure_git_exclude_webwiki(dir.path());

        let content = std::fs::read_to_string(&exclude_file).unwrap();
        assert!(content.contains("some-pattern\n"));
        assert!(content.contains(".webwiki/\n"));

        // Calling again should be idempotent
        ensure_git_exclude_webwiki(dir.path());
        let content_second = std::fs::read_to_string(&exclude_file).unwrap();
        assert_eq!(content, content_second);
    }

    #[test]
    fn test_sanitize_git_error_strips_credentials() {
        let msg = "failed to push to https://user:ghp_secret123@github.com/org/repo.git";
        let sanitized = sanitize_git_error(msg);
        assert!(!sanitized.contains("ghp_secret123"));
        assert!(sanitized.contains("https://***@github.com/org/repo.git"));
    }

    #[tokio::test]
    async fn test_sync_repo_local_commit_and_push_to_bare_remote() {
        let remote_dir = tempdir().unwrap();
        let remote_repo = Repository::init_bare(remote_dir.path()).unwrap();

        let local_dir = tempdir().unwrap();
        let local_repo = Repository::init(local_dir.path()).unwrap();
        local_repo
            .remote("origin", remote_dir.path().to_str().unwrap())
            .unwrap();

        // Initial commit on main/master
        std::fs::write(local_dir.path().join("README.md"), "# Wiki\n").unwrap();
        let git_state = GitState::new(local_dir.path().to_path_buf());
        let (status, resp) = sync_repo(
            &git_state,
            SyncRequest {
                author_name: Some("Tester".into()),
                author_email: Some("tester@example.com".into()),
                message: Some("Initial commit".into()),
            },
            true,
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert!(resp.0.synced);
        assert!(remote_repo.head().is_ok());
    }

    #[tokio::test]
    async fn test_sync_repo_detects_conflict_and_restores_clean_state() {
        let remote_dir = tempdir().unwrap();
        Repository::init_bare(remote_dir.path()).unwrap();

        // Clone / init repo A and push initial commit
        let dir_a = tempdir().unwrap();
        let repo_a = Repository::init(dir_a.path()).unwrap();
        repo_a
            .remote("origin", remote_dir.path().to_str().unwrap())
            .unwrap();
        std::fs::write(dir_a.path().join("note.md"), "line 1\n").unwrap();
        let state_a = GitState::new(dir_a.path().to_path_buf());
        let (status, _) = sync_repo(&state_a, SyncRequest::default(), true).await;
        assert_eq!(status, StatusCode::OK);

        // Clone into repo B
        let dir_b = tempdir().unwrap();
        let repo_b = Repository::clone(remote_dir.path().to_str().unwrap(), dir_b.path()).unwrap();
        let state_b = GitState::new(dir_b.path().to_path_buf());

        // Repo A edits note.md and pushes
        std::fs::write(dir_a.path().join("note.md"), "remote edit\n").unwrap();
        let (status_a, _) = sync_repo(&state_a, SyncRequest::default(), true).await;
        assert_eq!(status_a, StatusCode::OK);

        // Repo B edits same line in note.md and syncs -> should return 409 Conflict
        std::fs::write(dir_b.path().join("note.md"), "local edit\n").unwrap();
        let (status_b, resp_b) = sync_repo(&state_b, SyncRequest::default(), true).await;
        assert_eq!(status_b, StatusCode::CONFLICT);
        assert!(!resp_b.0.synced);
        assert_eq!(resp_b.0.conflicts.len(), 1);
        assert_eq!(resp_b.0.conflicts[0].path, "note.md");
        assert_eq!(resp_b.0.conflicts[0].local_content, "local edit\n");
        assert_eq!(resp_b.0.conflicts[0].remote_content, "remote edit\n");
        assert!(!resp_b.0.conflicts[0].diff.is_empty());

        // Repo B should not be stuck in MERGING state
        assert_eq!(repo_b.state(), git2::RepositoryState::Clean);
    }
}
