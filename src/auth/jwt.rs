use crate::error::AppError;
use jwt_simple::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserClaims {
    pub user_id: i32,
    pub username: String,
}

pub fn create_token(user_id: i32, username: &str, secret: &str) -> Result<String, AppError> {
    let key = HS256Key::from_bytes(secret.as_bytes());
    let custom = UserClaims {
        user_id,
        username: username.to_string(),
    };
    let claims = Claims::with_custom_claims(custom, Duration::from_hours(24));

    key.authenticate(claims)
        .map_err(|e| AppError::Internal(format!("Falha ao gerar JWT: {e}")))
}

pub fn verify_token(token: &str, secret: &str) -> Result<UserClaims, AppError> {
    let key = HS256Key::from_bytes(secret.as_bytes());
    let verified = key
        .verify_token::<UserClaims>(token, None)
        .map_err(|_| AppError::Unauthorized)?;

    Ok(verified.custom)
}