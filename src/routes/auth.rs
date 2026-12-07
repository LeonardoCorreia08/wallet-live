use crate::{
    AppState,
    auth::{extractor::AUTH_COOKIE_NAME, jwt::create_token},
    error::AppError,
    models::user::{AuthForm, User},
};
use askama::Template;
use axum::{
    Form,
    extract::State,
    response::{Html, IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Cookie, SameSite, SignedCookieJar};
use password_auth::{generate_hash, verify_password};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "register.html")]
struct RegisterTemplate {
    error: Option<String>,
}

pub async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginTemplate { error: None }.render()?;
    Ok(Html(html))
}

pub async fn register_page() -> Result<Html<String>, AppError> {
    let html = RegisterTemplate { error: None }.render()?;
    Ok(Html(html))
}

pub async fn login_submit(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Form(form): Form<AuthForm>,
) -> Result<Response, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash FROM users WHERE username = $1",
    )
    .bind(form.username.trim())
    .fetch_optional(&state.pool)
    .await?;

    let Some(user) = user else {
        let html = LoginTemplate {
            error: Some("Usuário ou senha inválidos.".to_string()),
        }
        .render()?;
        return Ok(Html(html).into_response());
    };

    if verify_password(form.password, &user.password_hash).is_err() {
        let html = LoginTemplate {
            error: Some("Usuário ou senha inválidos.".to_string()),
        }
        .render()?;
        return Ok(Html(html).into_response());
    }

    let token = create_token(user.id, &user.username, &state.config.jwt_secret)?;
    let mut cookie = Cookie::new(AUTH_COOKIE_NAME, token);
    cookie.set_path("/");
    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Lax);

    Ok((jar.add(cookie), Redirect::to("/dashboard")).into_response())
}

pub async fn register_submit(
    State(state): State<AppState>,
    Form(form): Form<AuthForm>,
) -> Result<Response, AppError> {
    let username = form.username.trim();
    if username.len() < 3 || form.password.len() < 6 {
        let html = RegisterTemplate {
            error: Some(
                "Usuário precisa de no mínimo 3 caracteres e senha no mínimo 6.".to_string(),
            ),
        }
        .render()?;
        return Ok(Html(html).into_response());
    }

    let password_hash = generate_hash(form.password);
    let inserted = sqlx::query("INSERT INTO users (username, password_hash) VALUES ($1, $2)")
        .bind(username)
        .bind(password_hash)
        .execute(&state.pool)
        .await;

    match inserted {
        Ok(_) => Ok(Redirect::to("/login").into_response()),
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            let html = RegisterTemplate {
                error: Some("Este nome de usuário já está em uso.".to_string()),
            }
            .render()?;
            Ok(Html(html).into_response())
        }
        Err(err) => Err(AppError::Database(err)),
    }
}

pub async fn logout(jar: SignedCookieJar) -> impl IntoResponse {
    let mut cookie = Cookie::from(AUTH_COOKIE_NAME);
    cookie.set_path("/");
    (jar.remove(cookie), Redirect::to("/login"))
}