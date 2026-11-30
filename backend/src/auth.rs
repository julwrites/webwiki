use crate::AppState;
use axum::Json;
use axum::{
    extract::{Path, Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use common::User;
use serde::Deserialize;
use std::sync::Arc;
use subtle::ConstantTimeEq;
use tower_sessions::Session;

pub const USER_SESSION_KEY: &str = "user";

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub stay_signed_in: Option<bool>,
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    session: Session,
    Json(payload): Json<LoginRequest>,
) -> Result<StatusCode, StatusCode> {
    let expected_username = std::env::var("WIKI_USERNAME").map_err(|_| {
        eprintln!("WIKI_USERNAME environment variable is not set!");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let expected_password = std::env::var("WIKI_PASSWORD").map_err(|_| {
        eprintln!("WIKI_PASSWORD environment variable is not set!");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let username_match: bool = payload
        .username
        .as_bytes()
        .ct_eq(expected_username.as_bytes())
        .into();
    let password_match: bool = payload
        .password
        .as_bytes()
        .ct_eq(expected_password.as_bytes())
        .into();

    if username_match && password_match {
        // For single user mode, we grant 'rw' to all configured volumes
        let mut permissions = std::collections::HashMap::new();

        for volume_name in state.volumes.keys() {
            permissions.insert(volume_name.clone(), "rw".to_string());
        }

        let user = User {
            username: payload.username,
            permissions,
        };

        let stay_signed_in = payload.stay_signed_in.unwrap_or(false);

        session
            .insert(USER_SESSION_KEY, user)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        session
            .insert("stay_signed_in", stay_signed_in)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if stay_signed_in {
            session.set_expiry(Some(tower_sessions::Expiry::OnInactivity(
                time::Duration::days(90),
            )));
        } else {
            session.set_expiry(Some(tower_sessions::Expiry::OnSessionEnd));
        }

        Ok(StatusCode::OK)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

pub async fn require_auth(
    session: Session,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if std::env::var("DEV_BYPASS_AUTH").unwrap_or_default() == "true" {
        return Ok(next.run(req).await);
    }

    let user: Option<User> = session
        .get(USER_SESSION_KEY)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if user.is_some() {
        if let Ok(Some(true)) = session.get::<bool>("stay_signed_in").await {
            session.set_expiry(Some(tower_sessions::Expiry::OnInactivity(
                time::Duration::days(90),
            )));
        }
        Ok(next.run(req).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

pub async fn require_write_access(
    Path(params): Path<std::collections::HashMap<String, String>>,
    session: Session,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if std::env::var("DEV_BYPASS_AUTH").unwrap_or_default() == "true" {
        return Ok(next.run(req).await);
    }

    let volume = params.get("volume").ok_or(StatusCode::BAD_REQUEST)?;

    let user: User = session
        .get(USER_SESSION_KEY)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if let Some(perm) = user.permissions.get(volume) {
        if perm.contains('w') {
            return Ok(next.run(req).await);
        }
    }

    Err(StatusCode::FORBIDDEN)
}
