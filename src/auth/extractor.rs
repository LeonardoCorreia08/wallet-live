use crate::{AppState, auth::jwt::verify_token, error::AppError};
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::SignedCookieJar;

pub const AUTH_COOKIE_NAME: &str = "wallet_auth_token";

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i32,
    pub username: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let wants_html = parts
            .headers
            .get(header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.contains("text/html"))
            .unwrap_or(false);

        let reject = || {
            if wants_html {
                Redirect::to("/login").into_response()
            } else {
                AppError::Unauthorized.into_response()
            }
        };

        let jar: SignedCookieJar = SignedCookieJar::from_request_parts(parts, state)
            .await
            .map_err(|_| reject())?;

        let token = jar
            .get(AUTH_COOKIE_NAME)
            .map(|c| c.value().to_string())
            .ok_or_else(reject)?;

        let claims = verify_token(&token, &state.config.jwt_secret).map_err(|_| reject())?;

        Ok(AuthUser {
            user_id: claims.user_id,
            username: claims.username,
        })
    }
}