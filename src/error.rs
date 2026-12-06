use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Erro no banco de dados: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Erro ao renderizar template: {0}")]
    Template(#[from] askama::Error),

    #[error("Credenciais inválidas")]
    InvalidCredentials,

    #[error("Não autorizado")]
    Unauthorized,

    #[error("Recurso não encontrado")]
    NotFound,

    #[error("Dados inválidos: {0}")]
    BadRequest(String),

    #[error("Erro interno: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Database(err) => {
                tracing::error!("Erro de banco de dados: {:?}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno no servidor".to_string())
            }
            AppError::Template(err) => {
                tracing::error!("Erro de template Askama: {:?}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro ao renderizar página".to_string())
            }
            AppError::InvalidCredentials => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Internal(msg) => {
                tracing::error!("Erro interno: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno no servidor".to_string())
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}