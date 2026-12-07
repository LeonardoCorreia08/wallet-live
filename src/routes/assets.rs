use crate::{
    AppState,
    auth::extractor::AuthUser,
    error::AppError,
    models::asset::{Asset, AssetForm, PortfolioSummary},
};
use askama::Template;
use axum::{
    Form, Json,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    username: String,
    assets: Vec<Asset>,
    summary: PortfolioSummary,
    error: Option<String>,
}

async fn fetch_user_assets(state: &AppState, user_id: i32) -> Result<Vec<Asset>, AppError> {
    let assets = sqlx::query_as::<_, Asset>(
        "SELECT id, user_id, ticker, name, category, quantity, average_price
         FROM assets
         WHERE user_id = $1
         ORDER BY ticker ASC",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(assets)
}

pub async fn dashboard(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Html<String>, AppError> {
    let assets = fetch_user_assets(&state, user.user_id).await?;
    let summary = PortfolioSummary::from_assets(&assets);

    let html = DashboardTemplate {
        username: user.username,
        assets,
        summary,
        error: None,
    }
    .render()?;

    Ok(Html(html))
}

pub async fn create_asset_form(
    State(state): State<AppState>,
    user: AuthUser,
    Form(form): Form<AssetForm>,
) -> Result<Response, AppError> {
    if let Err(msg) = form.validate() {
        let assets = fetch_user_assets(&state, user.user_id).await?;
        let summary = PortfolioSummary::from_assets(&assets);
        let html = DashboardTemplate {
            username: user.username,
            assets,
            summary,
            error: Some(msg),
        }
        .render()?;
        return Ok(Html(html).into_response());
    }

    sqlx::query(
        "INSERT INTO assets (user_id, ticker, name, category, quantity, average_price)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(user.user_id)
    .bind(form.ticker.trim().to_uppercase())
    .bind(form.name.trim())
    .bind(form.category.trim())
    .bind(form.quantity)
    .bind(form.average_price)
    .execute(&state.pool)
    .await?;

    Ok(Redirect::to("/dashboard").into_response())
}

pub async fn update_asset_form(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i32>,
    Form(form): Form<AssetForm>,
) -> Result<Response, AppError> {
    if let Err(msg) = form.validate() {
        let assets = fetch_user_assets(&state, user.user_id).await?;
        let summary = PortfolioSummary::from_assets(&assets);
        let html = DashboardTemplate {
            username: user.username,
            assets,
            summary,
            error: Some(msg),
        }
        .render()?;
        return Ok(Html(html).into_response());
    }

    sqlx::query(
        "UPDATE assets
         SET ticker = $1, name = $2, category = $3, quantity = $4, average_price = $5, updated_at = NOW()
         WHERE id = $6 AND user_id = $7",
    )
    .bind(form.ticker.trim().to_uppercase())
    .bind(form.name.trim())
    .bind(form.category.trim())
    .bind(form.quantity)
    .bind(form.average_price)
    .bind(id)
    .bind(user.user_id)
    .execute(&state.pool)
    .await?;

    Ok(Redirect::to("/dashboard").into_response())
}

pub async fn delete_asset_form(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i32>,
) -> Result<Redirect, AppError> {
    sqlx::query("DELETE FROM assets WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.user_id)
        .execute(&state.pool)
        .await?;

    Ok(Redirect::to("/dashboard"))
}

// --- API JSON ---

pub async fn api_list_assets(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<Asset>>, AppError> {
    let assets = fetch_user_assets(&state, user.user_id).await?;
    Ok(Json(assets))
}

pub async fn api_create_asset(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<AssetForm>,
) -> Result<(StatusCode, Json<Asset>), AppError> {
    payload.validate().map_err(AppError::BadRequest)?;

    let asset = sqlx::query_as::<_, Asset>(
        "INSERT INTO assets (user_id, ticker, name, category, quantity, average_price)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, user_id, ticker, name, category, quantity, average_price",
    )
    .bind(user.user_id)
    .bind(payload.ticker.trim().to_uppercase())
    .bind(payload.name.trim())
    .bind(payload.category.trim())
    .bind(payload.quantity)
    .bind(payload.average_price)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(asset)))
}

pub async fn api_update_asset(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i32>,
    Json(payload): Json<AssetForm>,
) -> Result<Json<Asset>, AppError> {
    payload.validate().map_err(AppError::BadRequest)?;

    let asset = sqlx::query_as::<_, Asset>(
        "UPDATE assets
         SET ticker = $1, name = $2, category = $3, quantity = $4, average_price = $5, updated_at = NOW()
         WHERE id = $6 AND user_id = $7
         RETURNING id, user_id, ticker, name, category, quantity, average_price",
    )
    .bind(payload.ticker.trim().to_uppercase())
    .bind(payload.name.trim())
    .bind(payload.category.trim())
    .bind(payload.quantity)
    .bind(payload.average_price)
    .bind(id)
    .bind(user.user_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(asset))
}

pub async fn api_delete_asset(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    let res = sqlx::query("DELETE FROM assets WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.user_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}